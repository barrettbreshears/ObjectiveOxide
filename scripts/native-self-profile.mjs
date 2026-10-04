import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');

export function replaceOnce(source, before, after) {
  assert.equal(source.split(before).length, 2, `Expected one anchor: ${before}`);
  return source.replace(before, after);
}

export function instrument(source, expandedArena = false) {
  source = replaceOnce(source, '#define DEFAULT_INSTRUCTION_LIMIT 50000000', '#define DEFAULT_INSTRUCTION_LIMIT 1000000000');
  source = replaceOnce(source, '#define DEFAULT_OUTPUT_LIMIT 65536', '#define DEFAULT_OUTPUT_LIMIT 8388608');
  source = replaceOnce(source, 'static void die(const char *message){',
    'static void profile(void){fprintf(stderr,"profile steps=%" PRIu64 " output=%" PRIu64 " depth=%u locals=%u stack=%u\\n",steps,output_bytes,depth,local_values,stack_values);}\nstatic void die(const char *message){profile();');
  source = replaceOnce(source, 'if(!owner)die("string arena exhausted");',
    'if(!owner){size_t live=0,free=0,largest=0;unsigned count=0;for(unsigned i=1;i;i=blocks[i].next){if(blocks[i].live){live+=blocks[i].size;count++;}else{free+=blocks[i].size;if(blocks[i].size>largest)largest=blocks[i].size;}}fprintf(stderr,"arena request=%zu live=%zu blocks=%u free=%zu largest=%zu\\n",n,live,count,free,largest);die("string arena exhausted");}');
  const entry = source.match(/\(void\)f\d+\(NULL,0\); return 0;/g);
  assert.equal(entry?.length, 1, 'Expected one main entry');
  source = replaceOnce(source, entry[0], entry[0].replace('return 0;', 'profile(); return 0;'));
  if (expandedArena) {
    source = replaceOnce(source, 'arena[16777216]', 'arena[67108864]');
  }
  return source;
}

function run(command, args, options = {}) {
  const result = spawnSync(command, args, {
    encoding: 'utf8', maxBuffer: 16 * 1024 * 1024, timeout: 240000, ...options,
  });
  if (result.error) throw result.error;
  assert.equal(result.signal, null, `${command} terminated: ${result.signal}`);
  return result;
}

export function main() {
  const source = readFileSync(join(root, 'build/native-compiler.c'), 'utf8');
  const artifact = readFileSync(join(root, 'build/bytecode/ooxc.oox.ooxbc'));
  const input = join(root, 'compiler/ooxc.oox');
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-self-profile-'));
  const report = {
    containsDiagnosticVariants: true,
    sourceSha256: createHash('sha256').update(readFileSync(input)).digest('hex'),
    nativeCSha256: createHash('sha256').update(source).digest('hex'),
    artifactSha256: createHash('sha256').update(artifact).digest('hex'),
    artifactBytes: artifact.length,
    profiles: [],
  };
  try {
    for (const name of ['production-default', 'compiler-contract', 'compute-output-only', 'expanded-arena']) {
      const c = join(scratch, `${name}.c`);
      const binary = join(scratch, name);
      const diagnostic = name === 'compute-output-only' || name === 'expanded-arena';
      writeFileSync(c, diagnostic ? instrument(source, name === 'expanded-arena') : source);
      const compilation = run('cc', ['-std=c11', '-O2', c, '-o', binary]);
      assert.equal(compilation.status, 0, compilation.stderr);
      const result = run(binary, [
        ...(name === 'compiler-contract' ? ['--resource-profile', 'compiler'] : []),
        '--config', 'compiler.input', 'compiler/ooxc.oox',
        '--config', 'compiler.mode', 'bytecode',
        '--source', 'compiler/ooxc.oox', input,
      ], { cwd: scratch, env: {}, encoding: null });
      const diagnostics = result.stderr.toString();
      const exact = result.stdout.equals(Buffer.concat([artifact, Buffer.from('\n')]));
      report.profiles.push({ name,
        instructionCeiling: diagnostic ? 1000000000 : name === 'compiler-contract' ? 80000000 : 50000000,
        outputCeilingBytes: diagnostic ? 8388608 : name === 'compiler-contract' ? 2097152 : 65536,
        arenaBytes: name === 'expanded-arena' ? 67108864 : 16777216,
        deadlineSeconds: 180,
        exitCode: result.status, outputBytes: result.stdout.length,
        exactArtifactWithTransportNewline: exact, diagnostics });
      if (result.status === 0) assert.ok(exact, `${name}: self artifact differs`);
      if (name === 'compiler-contract') assert.equal(result.status, 0, diagnostics);
      process.stderr.write(`${name}: exit=${result.status} output=${result.stdout.length} exact=${exact}\n${diagnostics}`);
    }
    process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
