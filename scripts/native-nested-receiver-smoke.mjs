import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';
import { buildCurrentCompiler } from './native-current-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-nested-receiver-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]), manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-nested-receiver-'));
function run(command, args, env = {}) {
  const result = spawnSync(command,args,{cwd:scratch,env,timeout:170000,maxBuffer:2 * 1024 * 1024});
  assert.ifError(result.error); assert.equal(result.signal,null);
  assert.equal(result.status,0,result.stderr.toString()); assert.equal(result.stderr.length,0,result.stderr.toString());
  return result.stdout;
}
try {
  const current = buildCurrentCompiler({image,manifest,root,scratch,run});
  const compiler = current.binary;
  for (const body of ['println([[1 missing] name]);', '[[1 missing] name];']) {
    const invalid = join(scratch,'invalid.oox');
    writeFileSync(invalid,`fn main() { ${body} }\n`);
    const rejected = run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode',
      '--config','compiler.input','invalid.oox','--source','invalid.oox',invalid]).toString();
    assert.equal(rejected,'compiler-error\nunsupported nested message receiver\n');
  }
  const fixture = join(root,'fixtures/compiler-nested-receiver.oox');
  const artifact = join(scratch,'fixture.ooxbc');
  writeFileSync(artifact,run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode',
    '--config','compiler.input','fixture.oox','--source','fixture.oox',fixture]));
  assert.ok(readFileSync(artifact,'utf8').startsWith('oox-bytecode 1\n'));
  const c = join(scratch,'fixture.c');
  writeFileSync(c,run(join(image,manifest.commandEntrypoint),['lower',artifact,'--resource-profile','compiler']));
  const expected = 'receiver\nnested\nreceiver\nnested\nreceiver\nargument\nstatement ok\njson receiver\n{}\nreceiver\nnested\nreceiver\nnested\nreceiver\nreceiver\nstatement nested\n';
  for (const sanitized of [false,true]) {
    const binary = join(scratch,sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(),['-std=c11',...(sanitized ? ['-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []),c,'-o',binary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])]);
    assert.equal(run(binary,[],sanitized ? {ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'} : {}).toString(),expected);
  }
  console.log(JSON.stringify({nativeCurrentCompiler:true,normalAndSanitized:true,nestedReceiverChecks:7,rejections:2,
    receiverEvaluatedOnce:true,receiverBeforeArguments:true,selfBytecodeReproduced:true,productionAccepted:false}));
} finally {rmSync(scratch,{recursive:true,force:true});}
