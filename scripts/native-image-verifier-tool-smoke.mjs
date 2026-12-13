import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { chmodSync, cpSync, existsSync, linkSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { parseBootstrapProgram } from './native-bootstrap-program.mjs';

assert.equal(process.argv.length, 3, 'usage: native-image-verifier-tool-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-verifier-tool-'));
const tool = join(scratch, 'tool with spaces');
const env = { PATH: '/nonexistent', ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
const digest = bytes => createHash('sha256').update(bytes).digest('hex');
function copyImage(destination) {
  cpSync(image, destination, { recursive: true });
  for (const path of ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime']) {
    chmodSync(path ? join(destination, path) : destination, 0o700);
  }
}
let cases = 0;
let sourceVmParity = false;
let bootstrapInputParity = false;
let bootstrapStageParity = false;
let bootstrapProgramParity = false;
let bootstrapChildParity = false;
const expectedBootstrapCommands = [
  {
    "binary": "seed-compiler",
    "configs": {
      "compiler.input": "compiler/ooxc.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "compiler/ooxc.oox",
        "origin": "source",
        "key": "compiler/ooxc.oox"
      }
    ],
    "output": "compilerArtifact",
    "build": ""
  },
  {
    "binary": "seed-compiler",
    "configs": {
      "compiler.input": "runtime/native-driver.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "runtime/native-driver.oox",
        "origin": "source",
        "key": "runtime/native-driver.oox"
      },
      {
        "name": "runtime/native-c.oox",
        "origin": "source",
        "key": "runtime/native-c.oox"
      },
      {
        "name": "runtime/json-string-codec.oox",
        "origin": "source",
        "key": "runtime/json-string-codec.oox"
      }
    ],
    "output": "driverArtifact",
    "build": ""
  },
  {
    "binary": "seed-driver",
    "configs": {
      "native.input": "compiler.ooxbc"
    },
    "sources": [
      {
        "name": "compiler.ooxbc",
        "origin": "output",
        "key": "compilerArtifact"
      }
    ],
    "output": "regeneratedCompilerC",
    "build": "regenerated-compiler"
  },
  {
    "binary": "seed-driver",
    "configs": {
      "native.input": "driver.ooxbc"
    },
    "sources": [
      {
        "name": "driver.ooxbc",
        "origin": "output",
        "key": "driverArtifact"
      }
    ],
    "output": "regeneratedDriverC",
    "build": "regenerated-driver"
  },
  {
    "binary": "regenerated-compiler",
    "configs": {
      "compiler.input": "compiler/ooxc.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "compiler/ooxc.oox",
        "origin": "source",
        "key": "compiler/ooxc.oox"
      }
    ],
    "output": "compilerAgainArtifact",
    "build": ""
  },
  {
    "binary": "regenerated-compiler",
    "configs": {
      "compiler.input": "runtime/native-driver.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "runtime/native-driver.oox",
        "origin": "source",
        "key": "runtime/native-driver.oox"
      },
      {
        "name": "runtime/native-c.oox",
        "origin": "source",
        "key": "runtime/native-c.oox"
      },
      {
        "name": "runtime/json-string-codec.oox",
        "origin": "source",
        "key": "runtime/json-string-codec.oox"
      }
    ],
    "output": "driverAgainArtifact",
    "build": ""
  },
  {
    "binary": "regenerated-driver",
    "configs": {
      "native.input": "compiler-again.ooxbc"
    },
    "sources": [
      {
        "name": "compiler-again.ooxbc",
        "origin": "output",
        "key": "compilerArtifact"
      }
    ],
    "output": "compilerAgainC",
    "build": ""
  },
  {
    "binary": "regenerated-driver",
    "configs": {
      "native.input": "driver-again.ooxbc"
    },
    "sources": [
      {
        "name": "driver-again.ooxbc",
        "origin": "output",
        "key": "driverArtifact"
      }
    ],
    "output": "driverAgainC",
    "build": ""
  },
  {
    "binary": "regenerated-compiler",
    "configs": {
      "compiler.input": "examples/nested-import-main.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "examples/nested-import-main.oox",
        "origin": "source",
        "key": "examples/nested-import-main.oox"
      },
      {
        "name": "examples/nested/library.oox",
        "origin": "source",
        "key": "examples/nested/library.oox"
      }
    ],
    "output": "nestedArtifact",
    "build": ""
  },
  {
    "binary": "regenerated-driver",
    "configs": {
      "native.input": "nested.ooxbc"
    },
    "sources": [
      {
        "name": "nested.ooxbc",
        "origin": "output",
        "key": "nestedArtifact"
      }
    ],
    "output": "nestedC",
    "build": "nested-import"
  },
  {
    "binary": "nested-import",
    "configs": {},
    "sources": [],
    "output": "nestedExecution",
    "build": ""
  },
  {
    "binary": "regenerated-compiler",
    "configs": {
      "compiler.input": "oox-native.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "oox-native.oox",
        "origin": "source",
        "key": "oox-native.oox"
      },
      {
        "name": "compiler/ooxc.oox",
        "origin": "source",
        "key": "compiler/ooxc.oox"
      },
      {
        "name": "runtime/native-c.oox",
        "origin": "source",
        "key": "runtime/native-c.oox"
      },
      {
        "name": "runtime/json-string-codec.oox",
        "origin": "source",
        "key": "runtime/json-string-codec.oox"
      }
    ],
    "output": "entryArtifact",
    "build": ""
  },
  {
    "binary": "regenerated-driver",
    "configs": {
      "native.input": "entry.ooxbc"
    },
    "sources": [
      {
        "name": "entry.ooxbc",
        "origin": "output",
        "key": "entryArtifact"
      }
    ],
    "output": "entryC",
    "build": "entry-first-generation"
  },
  {
    "binary": "entry-first-generation",
    "configs": {
      "compiler.input": "oox-native.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "oox-native.oox",
        "origin": "source",
        "key": "oox-native.oox"
      },
      {
        "name": "compiler/ooxc.oox",
        "origin": "source",
        "key": "compiler/ooxc.oox"
      },
      {
        "name": "runtime/native-c.oox",
        "origin": "source",
        "key": "runtime/native-c.oox"
      },
      {
        "name": "runtime/json-string-codec.oox",
        "origin": "source",
        "key": "runtime/json-string-codec.oox"
      }
    ],
    "output": "entryAgainArtifact",
    "build": ""
  },
  {
    "binary": "entry-first-generation",
    "configs": {
      "native.input": "entry-again.ooxbc",
      "compiler.mode": "lower"
    },
    "sources": [
      {
        "name": "entry-again.ooxbc",
        "origin": "output",
        "key": "entryArtifact"
      }
    ],
    "output": "entryAgainC",
    "build": "entry-second-generation"
  },
  {
    "binary": "entry-second-generation",
    "configs": {
      "compiler.input": "oox-native.oox",
      "compiler.mode": "bytecode"
    },
    "sources": [
      {
        "name": "oox-native.oox",
        "origin": "source",
        "key": "oox-native.oox"
      },
      {
        "name": "compiler/ooxc.oox",
        "origin": "source",
        "key": "compiler/ooxc.oox"
      },
      {
        "name": "runtime/native-c.oox",
        "origin": "source",
        "key": "runtime/native-c.oox"
      },
      {
        "name": "runtime/json-string-codec.oox",
        "origin": "source",
        "key": "runtime/json-string-codec.oox"
      }
    ],
    "output": "entryFinalArtifact",
    "build": ""
  },
  {
    "binary": "entry-second-generation",
    "configs": {
      "native.input": "entry-final.ooxbc",
      "compiler.mode": "lower"
    },
    "sources": [
      {
        "name": "entry-final.ooxbc",
        "origin": "output",
        "key": "entryArtifact"
      }
    ],
    "output": "entryFinalC",
    "build": ""
  },
  {
    "binary": "entry-second-generation",
    "configs": {
      "compiler.input": "examples/nested-import-main.oox",
      "compiler.mode": "compile"
    },
    "sources": [
      {
        "name": "examples/nested-import-main.oox",
        "origin": "source",
        "key": "examples/nested-import-main.oox"
      },
      {
        "name": "examples/nested/library.oox",
        "origin": "source",
        "key": "examples/nested/library.oox"
      }
    ],
    "output": "entryNestedC",
    "build": "entry-nested-import"
  },
  {
    "binary": "entry-nested-import",
    "configs": {},
    "sources": [],
    "output": "entryNestedExecution",
    "build": ""
  },
  {
    "binary": "entry-second-generation",
    "configs": {
      "compiler.mode": "unsupported"
    },
    "sources": [
      {
        "name": "oox-native.oox",
        "origin": "source",
        "key": "oox-native.oox"
      }
    ],
    "output": "unsupportedExecution",
    "build": ""
  }
];
function invoke(command, args) {
  // GCC needs its assembler/linker on PATH; verifier invocations do not.
  const commandEnv = command === '/usr/bin/cc' ? { ...env, PATH: '/usr/bin:/bin' } : env;
  const result = spawnSync(command, args, { cwd: scratch, env: commandEnv, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
  assert.ifError(result.error); assert.equal(result.signal, null);
  return result;
}
function successful(command, args) {
  const result = invoke(command, args);
  assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
  return result.stdout.toString();
}
function repin(candidate) {
  const path = join(candidate, 'manifest.json');
  const manifest = JSON.parse(readFileSync(path));
  for (const record of manifest.files) {
    const bytes = readFileSync(join(candidate, record.path));
    record.bytes = bytes.length; record.sha256 = digest(bytes);
  }
  writeFileSync(path, JSON.stringify(manifest));
  return digest(readFileSync(path));
}
try {
  const builder = fileURLToPath(new URL('./build-native-image-verifier.sh', import.meta.url));
  assert.match(successful('/bin/sh', [builder, image, tool]), /native image verifier built:/);
  const retained = digest(readFileSync(join(tool, 'program')));
  const duplicate = invoke('/bin/sh', [builder, image, tool]);
  assert.notEqual(duplicate.status, 0); assert.match(duplicate.stderr.toString(), /destination must not already exist/);
  assert.equal(digest(readFileSync(join(tool, 'program'))), retained); cases++;
  const driver = fileURLToPath(new URL('../runtime/native-image-tool-driver.oox', import.meta.url));
  const sources = ['native-image-manifest', 'native-bootstrap-evidence', 'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec']
    .flatMap(name => ['--source', `${name}.oox`, fileURLToPath(new URL(`../runtime/${name}.oox`, import.meta.url))]);
  const cPath = join(scratch, 'verifier.c');
  writeFileSync(cPath, successful(join(image, 'bin/oox'), ['compile', driver, '--resource-profile', 'compiler', ...sources]));
  // The production adapter clears ASAN_OPTIONS; keep symbolizer setup test-only.
  const sanitizerOptions = join(scratch, 'sanitizer-options.c');
  writeFileSync(sanitizerOptions, 'const char *__asan_default_options(void) { return "symbolize=0"; }\n');
  for (const sanitized of [false, true]) {
    if (sanitized) successful('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
      cPath, sanitizerOptions, '-o', join(tool, 'program'), ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
    const relocated = join(scratch, sanitized ? 'relocated sanitized' : 'relocated optimized');
    cpSync(tool, relocated, { recursive: true });
    const command = join(relocated, 'oox-image-verify');
    function seedImageArgs(candidate, expected, omitted = '') {
      const manifest = join(candidate, 'manifest.json');
      const inventory = JSON.parse(readFileSync(manifest)).files;
      return ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-bootstrap-seed-image',
        '--config', 'expected', expected, '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
        '--source', 'manifest.json', manifest,
        ...inventory.filter(row => row.path !== omitted).flatMap(({ path }) =>
          [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, join(candidate, path)])];
    }
    const seedDigest = digest(readFileSync(join(image, 'manifest.json')));
    assert.equal(successful(join(relocated, 'program'), seedImageArgs(image, seedDigest)), 'native bootstrap seed image verified\n'); cases++;
    for (const options of [seedImageArgs(image, '0'.repeat(64)), seedImageArgs(image, seedDigest, 'share/compiler.ooxbc')]) {
      const rejected = invoke(join(relocated, 'program'), options);
      assert.equal(rejected.status, 1); assert.equal(rejected.stdout.length, 0); cases++;
    }
    const invalidSeed = join(scratch, `invalid seed image ${cases}`); copyImage(invalidSeed);
    const invalidReport = join(invalidSeed, 'share/bootstrap-verification.json');
    const report = JSON.parse(readFileSync(invalidReport)); report.untrustedExtraField = true;
    writeFileSync(invalidReport, JSON.stringify(report));
    const invalidSeedDigest = repin(invalidSeed);
    const rejectedSeed = invoke(join(relocated, 'program'), seedImageArgs(invalidSeed, invalidSeedDigest));
    assert.equal(rejectedSeed.status, 1); assert.equal(rejectedSeed.stdout.length, 0); cases++;
    rmSync(invalidSeed, { recursive: true });
    const stageRows = JSON.parse(readFileSync(join(image, 'share/bootstrap-verification.json'))).resources;
    const stageKeys = ['build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
      'build/native-compiler.c', 'build/native-driver.c', 'build/bytecode/ooxc.oox.ooxbc',
      'build/bytecode/runtime__native-driver.oox.ooxbc', 'build/native-compiler.c', 'build/native-driver.c',
      'build/bytecode/examples__nested-import-main.oox.ooxbc', null, null, 'build/bytecode/oox-native.oox.ooxbc',
      null, 'build/bytecode/oox-native.oox.ooxbc', 'capture/12', 'build/bytecode/oox-native.oox.ooxbc',
      'capture/12', 'capture/9', null, null];
    const cPrefix = '#define _POSIX_C_SOURCE 200809L\n#define _DEFAULT_SOURCE 1\n';
    const stageFiles = new Map([...new Set(stageKeys.filter(Boolean))].map((key, index) => {
      const path = join(scratch, `stage reference ${index}`); writeFileSync(path, `${key}\nexact\u0000unicode \u2603`);
      return [key, path];
    }));
    const actualPath = join(scratch, 'stage actual');
    const programArgs = ['--resource-profile', 'compiler', '--config', 'operation', 'emit-bootstrap-program',
      '--source', 'actual', stageFiles.values().next().value];
    const emittedProgram = successful(join(relocated, 'program'), programArgs);
    const executableProgram = parseBootstrapProgram(Buffer.from(emittedProgram));
    assert.deepEqual(executableProgram.stages, expectedBootstrapCommands.map((command, index) => ({
      stage: stageRows[index].stage, generation: stageRows[index].generation, profile: stageRows[index].resourceProfile, ...command,
    }))); cases++;
    assert.equal(successful(join(relocated, 'program'), programArgs), emittedProgram); cases++;
    for (const count of ['20', ...Array.from({ length: 20 }, (_, index) => String(index)), '21', '', '-1', '020', '2e1', '20 ']) {
      const result = invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-bootstrap-completion',
        '--config', 'stage.count', count, '--source', 'actual', stageFiles.values().next().value]);
      if (count === '20') {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), 'native bootstrap program complete\n');
      } else {
        assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /incomplete bootstrap program/);
      }
      cases++;
    }
    function stageInvoke(index, { operation = 'inspect-bootstrap-stage', actual, missing, ...overrides } = {}) {
      const row = stageRows[index];
      const expected = index === 9 || index === 12 ? cPrefix + 'int main(void) { return 0; }\n' :
        index === 10 || index === 18 ? 'nested import\n' : index === 19 ? 'compiler-error\nunsupported native compiler mode\n' :
          readFileSync(stageFiles.get(stageKeys[index]), 'utf8') + (row.stage.startsWith('compile:') ? '\n' : '');
      writeFileSync(actualPath, actual ?? expected);
      return invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', operation,
        ...Object.entries({ 'stage.index': String(index), 'stage.name': row.stage, 'stage.generation': row.generation,
          'stage.profile': row.resourceProfile, ...overrides }).flatMap(([key, value]) => ['--config', key, value]),
        ...(missing === 'actual' ? [] : ['--source', 'actual', actualPath]),
        ...[...stageFiles].filter(([key]) => key !== missing).flatMap(([key, path]) => ['--source', key, path])]);
    }
    function stageResult(result, expected) {
      if (expected instanceof RegExp) {
        assert.equal(result.status, 1); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), expected);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), expected);
      }
      cases++;
    }
    const childRecord = { elapsedNanoseconds: 1, userMicroseconds: 0, systemMicroseconds: 0,
      peakResidentBytes: 1024, exitCode: 0, signal: 0, timedOut: false };
    const childText = record => `native-resource ${JSON.stringify(record)}\n`;
    const childReportPath = join(scratch, 'child report');
    function childInvoke({ text = childText(childRecord), status = '0', signal = '', missing = false, ...metadata } = {}) {
      writeFileSync(childReportPath, text);
      const row = stageRows[0];
      return invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-bootstrap-child',
        ...Object.entries({ 'stage.index': '0', 'stage.name': row.stage, 'stage.generation': row.generation,
          'stage.profile': row.resourceProfile, 'child.status': status, 'child.signal': signal, ...metadata })
          .flatMap(([key, value]) => ['--config', key, value]),
        '--source', missing ? 'unrelated' : 'child.report', childReportPath]);
    }
    stageResult(childInvoke(), `${JSON.stringify(childRecord)}\n`);
    stageResult(childInvoke({ missing: true }), /bootstrap child report not granted/);
    stageResult(childInvoke({ 'stage.name': 'wrong' }), /bootstrap stage order mismatch/);
    for (const status of ['', '7', '-1', '00', '0 ', '1e0'])
      stageResult(childInvoke({ status }), /bootstrap probe status failed/);
    for (const signal of ['SIGTERM', 'SIGKILL', '0', 'null'])
      stageResult(childInvoke({ signal }), /bootstrap probe signal failed/);
    for (const text of ['', childText(childRecord).slice(0, -1), childText(childRecord) + '\n',
      'diagnostic\n' + childText(childRecord), childText(childRecord) + childText(childRecord)])
      stageResult(childInvoke({ text }), /invalid bootstrap child report framing/);
    for (const text of ['native-resource invalid\n', 'native-resource {}\n', childText({ ...childRecord, extra: 1 }),
      childText(childRecord).replace('"exitCode":0', '"exitCode":0,"exitCode":0'),
      childText(childRecord).replace('"signal":0', '"signal":0,"\\u0073ignal":0'),
      'native-resource ' + ' '.repeat(16385) + '{}\n'])
      stageResult(childInvoke({ text }), /invalid bootstrap child report JSON|invalid bootstrap child report schema/);
    for (const field of ['elapsedNanoseconds', 'userMicroseconds', 'systemMicroseconds', 'peakResidentBytes', 'exitCode', 'signal']) {
      for (const value of [-1, 1.5, '0', null, true, {}, [], Number.MAX_SAFE_INTEGER + 1])
        stageResult(childInvoke({ text: childText({ ...childRecord, [field]: value }) }),
          /invalid bootstrap child resource number|exceeds transport precision/);
      const missing = { ...childRecord }; delete missing[field];
      stageResult(childInvoke({ text: childText(missing) }), /invalid bootstrap child report schema/);
    }
    for (const [field, value, error] of [['peakResidentBytes', 0, /invalid bootstrap child resident bytes/],
      ['exitCode', 7, /bootstrap child exit failed/], ['signal', 9, /bootstrap child signal failed/],
      ...[true, 'false', null, 0, {}].map(value => ['timedOut', value, /bootstrap child timeout failed/])])
      stageResult(childInvoke({ text: childText({ ...childRecord, [field]: value }) }), error);
    for (const raw of ['-0', '1e0', '1.0', '9223372036854775808'])
      stageResult(childInvoke({ text: childText(childRecord).replace('"elapsedNanoseconds":1', `"elapsedNanoseconds":${raw}`) }),
        /invalid bootstrap child resource number/);
    const maximumRecord = { ...childRecord, elapsedNanoseconds: Number.MAX_SAFE_INTEGER };
    stageResult(childInvoke({ text: childText(maximumRecord) }), `${JSON.stringify(maximumRecord)}\n`);
    stageResult(childInvoke({ text: Buffer.from([0xff]) }), /UTF-8|UTF8|utf-8|utf8/);
    for (let index = 0; index < 20; index++) {
      stageResult(stageInvoke(index, { operation: 'plan-bootstrap-stage' }), 'native bootstrap stage planned\n');
      stageResult(stageInvoke(index), `native bootstrap stage accepted${index === 9 || index === 12 ? ` capture/${index}` : ''}\n`);
      stageResult(stageInvoke(index, { 'stage.name': 'wrong' }), /bootstrap stage order mismatch/);
      stageResult(stageInvoke(index, { 'stage.generation': index < 4 ? 'regenerated' : 'seed' }), /bootstrap stage generation mismatch/);
      stageResult(stageInvoke(index, { 'stage.profile': stageRows[index].resourceProfile === 'compiler' ? 'default' : 'compiler' }), /bootstrap stage profile mismatch/);
      stageResult(stageInvoke(index, { actual: 'changed' }), /invalid bootstrap stage C output|bootstrap stage output differs/);
      stageResult(stageInvoke(index, { missing: 'actual' }), /bootstrap stage output not granted/);
      if (stageKeys[index]) stageResult(stageInvoke(index, { missing: stageKeys[index] }), /bootstrap stage reference not granted/);
    }
    for (const value of ['', '-1', '01', '20', '9223372036854775808', '1e1', ' 0'])
      stageResult(stageInvoke(0, { 'stage.index': value }), /invalid bootstrap stage index/);
    const originalOutput = readFileSync(stageFiles.get(stageKeys[0]), 'utf8') + '\n';
    for (const value of [originalOutput.slice(0, -1), originalOutput + '\n', originalOutput.replace(/\n/g, '\r\n'),
      originalOutput.replace('\u0000', ''), originalOutput.replace('\u2603', '?')])
      stageResult(stageInvoke(0, { actual: value }), /bootstrap stage output differs: 0/);
    stageResult(stageInvoke(0, { actual: Buffer.from([0xff]) }), /UTF-8|UTF8|utf-8|utf8/);
    const regeneration = (missing, changed = false) => {
      const again = join(scratch, 'tool again'); writeFileSync(again, changed ? 'changed' : cPrefix);
      const seed = join(scratch, 'tool seed'); writeFileSync(seed, cPrefix);
      return invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-bootstrap-tool-regeneration',
        ...(missing === 'seed' ? [] : ['--source', 'tool/seed.c', seed]),
        ...(missing === 'again' ? [] : ['--source', 'tool/again.c', again])]);
    };
    stageResult(regeneration(), 'native bootstrap tool regenerated\n');
    stageResult(regeneration(null, true), /bootstrap tool regeneration differs/);
    stageResult(regeneration('seed'), /bootstrap tool reference not granted/);
    stageResult(regeneration('again'), /bootstrap tool output not granted/);
    const toolNames = ['native-image-tool-driver', 'native-image-manifest', 'native-bootstrap-evidence',
      'native-image-integrity', 'artifact-digest', 'source-path', 'json-syntax-parser', 'json-string-codec'];
    const toolSnapshots = toolNames.map((name, index) => {
      const path = join(scratch, `tool source ${sanitized} ${index}`);
      const bytes = readFileSync(fileURLToPath(new URL(`../runtime/${name}.oox`, import.meta.url)));
      writeFileSync(path, bytes);
      return { logical: `tool/${name}.oox`, path, bytes, sha256: digest(bytes) };
    });
    function inspectSources({ missingAsset, missingDigest, wrongDigest, extra = false } = {}) {
      const args = ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-tool-sources'];
      for (const source of toolSnapshots) {
        if (source.logical !== missingDigest) args.push('--config', source.logical, source.logical === toolSnapshots[0].logical && wrongDigest ? wrongDigest : source.sha256);
        if (source.logical !== missingAsset) args.push('--asset', source.logical, source.path);
      }
      if (extra) args.push('--asset', 'tool/unexpected.oox', toolSnapshots[0].path);
      return invoke(join(relocated, 'program'), args);
    }
    function sourceResult(result, diagnostic) {
      if (diagnostic) {
        assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), 'native image tool sources verified\n');
      }
      cases++;
    }
    sourceResult(inspectSources());
    for (const source of toolSnapshots) {
      writeFileSync(source.path, 'changed source');
      sourceResult(inspectSources(), /image tool source differs: tool\/.*: artifact digest mismatch/);
      writeFileSync(source.path, source.bytes);
      sourceResult(inspectSources({ missingAsset: source.logical }), /artifact snapshot not granted/);
    }
    for (const wrongDigest of ['bad', toolSnapshots[0].sha256.toUpperCase(), '0'.repeat(64)]) {
      sourceResult(inspectSources({ wrongDigest }), /invalid artifact digest|artifact digest mismatch/);
    }
    sourceResult(inspectSources({ missingDigest: toolSnapshots[0].logical }), /unknown config key/);
    const source = toolSnapshots[0], priorSource = source.path + '.prior';
    renameSync(source.path, priorSource); symlinkSync(priorSource, source.path);
    sourceResult(inspectSources(), /source grant open failed/);
    rmSync(source.path); mkdirSync(source.path);
    sourceResult(inspectSources(), /source grant requires regular file/);
    rmSync(source.path, { recursive: true }); renameSync(priorSource, source.path);
    sourceResult(inspectSources({ extra: true }));
    const bootstrapPaths = ['oox-native.oox', 'compiler/ooxc.oox', 'runtime/native-driver.oox',
      'runtime/native-c.oox', 'runtime/json-string-codec.oox', 'examples/nested-import-main.oox',
      'examples/nested/library.oox', 'runtime/native-bootstrap-process-driver.oox', 'build/native-compiler.c',
      'build/native-driver.c', 'build/bytecode/ooxc.oox.ooxbc', 'build/bytecode/runtime__native-driver.oox.ooxbc',
      'build/bytecode/examples__nested-import-main.oox.ooxbc', 'build/bytecode/oox-native.oox.ooxbc'];
    const bootstrapSnapshots = bootstrapPaths.map((name, index) => {
      const bytes = readFileSync(fileURLToPath(new URL('../' + name, import.meta.url)));
      const path = join(scratch, `bootstrap input ${sanitized} ${index}`); writeFileSync(path, bytes);
      return { logical: `bootstrap/${name}`, path, bytes, sha256: digest(bytes) };
    });
    function inspectBootstrap({ missingAsset, missingDigest, wrongDigest, extra = false } = {}) {
      const args = ['--resource-profile', 'compiler', '--config', 'operation', 'inspect-bootstrap-inputs'];
      for (const source of bootstrapSnapshots) {
        if (source.logical !== missingDigest) args.push('--config', source.logical, source.logical === bootstrapSnapshots[0].logical && wrongDigest ? wrongDigest : source.sha256);
        if (source.logical !== missingAsset) args.push('--asset', source.logical, source.path);
      }
      if (extra) args.push('--asset', 'bootstrap/unexpected.oox', bootstrapSnapshots[0].path);
      return invoke(join(relocated, 'program'), args);
    }
    function bootstrapResult(result, diagnostic) {
      if (diagnostic) {
        assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), 'native bootstrap inputs verified\n');
      }
      cases++;
    }
    bootstrapResult(inspectBootstrap());
    for (const source of bootstrapSnapshots) {
      writeFileSync(source.path, 'changed bootstrap input');
      bootstrapResult(inspectBootstrap(), /bootstrap input differs: bootstrap\/.*: artifact digest mismatch/);
      writeFileSync(source.path, source.bytes);
      bootstrapResult(inspectBootstrap({ missingAsset: source.logical }), /artifact snapshot not granted/);
      bootstrapResult(inspectBootstrap({ missingDigest: source.logical }), /unknown config key/);
    }
    for (const wrongDigest of ['bad', bootstrapSnapshots[0].sha256.toUpperCase(), '0'.repeat(64)]) {
      bootstrapResult(inspectBootstrap({ wrongDigest }), /invalid artifact digest|artifact digest mismatch/);
    }
    const bootstrapSource = bootstrapSnapshots[0], bootstrapPrior = bootstrapSource.path + '.prior';
    renameSync(bootstrapSource.path, bootstrapPrior); symlinkSync(bootstrapPrior, bootstrapSource.path);
    bootstrapResult(inspectBootstrap(), /source grant open failed/);
    rmSync(bootstrapSource.path); mkdirSync(bootstrapSource.path);
    bootstrapResult(inspectBootstrap(), /source grant requires regular file/);
    rmSync(bootstrapSource.path, { recursive: true }); renameSync(bootstrapPrior, bootstrapSource.path);
    bootstrapResult(inspectBootstrap({ extra: true }));
    const ownedImage = join(scratch, `owned image ${sanitized}`);
    copyImage(ownedImage);
    const owned = statSync(ownedImage, { bigint: true });
    const receipt = `${owned.dev}:${owned.ino}`;
    const directoryArgs = () => ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime'].flatMap(path =>
      ['--directory-read', path ? `image/${path}` : 'image', path ? join(ownedImage, path) : ownedImage]);
    const inspect = expected => invoke(join(relocated, 'program'), ['--resource-profile', 'compiler',
      '--config', 'operation', 'inspect-directories', '--config', 'directory.identity', expected, ...directoryArgs()]);
    const accepted = inspect(receipt);
    assert.equal(accepted.status, 0, accepted.stderr.toString());
    assert.equal(accepted.stdout.toString(), 'native image directories verified\n'); cases++;
    for (const expected of ['bad', `${owned.dev}:${owned.ino + 1n}`]) {
      const rejected = inspect(expected); assert.equal(rejected.status, 1); assert.equal(rejected.stdout.length, 0);
      assert.match(rejected.stderr.toString(), /native directory identity differs/); cases++;
    }
    for (const path of ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime']) {
      const directory = path ? join(ownedImage, path) : ownedImage;
      chmodSync(directory, 0o755);
      const rejected = inspect(receipt); assert.equal(rejected.status, 1); assert.equal(rejected.stdout.length, 0);
      assert.match(rejected.stderr.toString(), /invalid image directory permissions/); cases++;
      chmodSync(directory, 0o700);
    }
    for (const [path, symlink] of [['share', false], ['src/runtime', true]]) {
      const directory = join(ownedImage, path), prior = ownedImage + '-child';
      renameSync(directory, prior);
      if (symlink) symlinkSync(prior, directory);
      const rejected = inspect(receipt); assert.equal(rejected.status, 1); assert.equal(rejected.stdout.length, 0);
      assert.match(rejected.stderr.toString(), /directory snapshot open failed/); cases++;
      if (symlink) rmSync(directory);
      renameSync(prior, directory);
    }
    const verifyOwned = expected => invoke(join(relocated, 'program'), ['--resource-profile', 'compiler',
      '--config', 'operation', 'verify-owned', '--config', 'directory.identity', expected,
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      '--config', 'manifest', 'manifest.json', '--config', 'expected', digest(readFileSync(join(ownedImage, 'manifest.json'))),
      ...directoryArgs(), '--source', 'manifest.json', join(ownedImage, 'manifest.json'),
      ...['bin/oox', 'bin/oox-native', 'share/native-entry.c', 'share/compiler.ooxbc', 'share/bootstrap-verification.json',
        'src/oox-native.oox', 'src/compiler/ooxc.oox', 'src/runtime/native-c.oox', 'src/runtime/json-string-codec.oox']
        .flatMap(path => [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, join(ownedImage, path)])]);
    const ownedVerified = verifyOwned(receipt); assert.equal(ownedVerified.status, 0, ownedVerified.stderr.toString());
    assert.equal(ownedVerified.stdout.toString(), 'native image snapshots verified\n'); cases++;
    const wrongOwned = verifyOwned(`${owned.dev}:${owned.ino + 1n}`);
    assert.equal(wrongOwned.status, 1); assert.equal(wrongOwned.stdout.length, 0);
    assert.match(wrongOwned.stderr.toString(), /native directory identity differs/); cases++;
    const movedOwned = ownedImage + '-prior';
    // A recreated tree with identical bytes and modes still has a foreign identity.
    renameSync(ownedImage, movedOwned); copyImage(ownedImage);
    const replaced = inspect(receipt); assert.equal(replaced.status, 1); assert.equal(replaced.stdout.length, 0);
    assert.match(replaced.stderr.toString(), /native directory identity differs/); cases++;
    const replacedVerified = verifyOwned(receipt); assert.equal(replacedVerified.status, 1); assert.equal(replacedVerified.stdout.length, 0);
    assert.match(replacedVerified.stderr.toString(), /native directory identity differs/); cases++;
    rmSync(movedOwned, { recursive: true }); rmSync(ownedImage, { recursive: true });
    function check(edit, diagnostic, expectedOverride) {
      const candidate = join(scratch, `candidate ${cases}`);
      copyImage(candidate);
      let expected = digest(readFileSync(join(candidate, 'manifest.json')));
      if (edit) expected = edit(candidate, expected) ?? expected;
      const result = invoke(command, [candidate, expectedOverride ?? expected]);
      if (diagnostic) {
        assert.notEqual(result.status, 0); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
        assert.equal(result.stdout.toString(), 'native image snapshots verified\n');
      }
      for (const path of ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime']) {
        const directory = path ? join(candidate, path) : candidate;
        if (existsSync(directory) && lstatSync(directory).isDirectory()) chmodSync(directory, 0o700);
      }
      rmSync(candidate, { recursive: true, force: true }); cases++;
    }
    check(null, null);
    check(null, /image manifest digest mismatch/, '0'.repeat(64));
    check(null, /invalid image manifest digest/, 'bad');
    check(candidate => { writeFileSync(join(candidate, 'src/oox-native.oox'), 'tampered'); }, /artifact digest mismatch|image file size mismatch/);
    check(candidate => { writeFileSync(join(candidate, 'manifest.json'), '{'); return digest(Buffer.from('{')); }, /invalid image manifest JSON/);
    check(candidate => {
      const path = join(candidate, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); report.exactNativeRegeneration = false;
      writeFileSync(path, JSON.stringify(report)); return repin(candidate);
    }, /unverified bootstrap evidence claim/);
    check(candidate => {
      const path = join(candidate, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); report.resources[0].signal = 9;
      writeFileSync(path, JSON.stringify(report)); return repin(candidate);
    }, /bootstrap stage failed/);
    for (const path of ['bin/oox', 'bin/oox-native']) for (const mode of [0o600, 0o700, 0o777, 0o4755]) {
      check(candidate => { chmodSync(join(candidate, path), mode); }, /invalid image snapshot permissions/);
    }
    for (const path of ['share/compiler.ooxbc', 'src/oox-native.oox', 'manifest.json']) for (const mode of [0o644, 0o666, 0o755]) {
        check(candidate => { chmodSync(join(candidate, path), mode); }, /invalid image snapshot permissions/);
    }
    for (const path of ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime']) for (const mode of [0o500, 0o755, 0o777, 0o1700]) {
      check(candidate => { chmodSync(path ? join(candidate, path) : candidate, mode); }, /invalid image directory permissions/);
    }
    check(candidate => { rmSync(join(candidate, 'src/oox-native.oox')); }, /non-regular or symlink file/);
    check(candidate => {
      rmSync(join(candidate, 'src/oox-native.oox')); symlinkSync(join(image, 'src/oox-native.oox'), join(candidate, 'src/oox-native.oox'));
    }, /non-regular or symlink file/);
    check(candidate => {
      rmSync(join(candidate, 'src/runtime'), { recursive: true }); symlinkSync(join(image, 'src/runtime'), join(candidate, 'src/runtime'));
    }, /directory snapshot open failed/);
    const alias = join(scratch, `alias-${cases}`); symlinkSync(image, alias);
    const aliased = invoke(command, [alias, digest(readFileSync(join(image, 'manifest.json')))]);
    assert.notEqual(aliased.status, 0); assert.match(aliased.stderr.toString(), /directory snapshot open failed/); cases++;
    const trailingAlias = invoke(command, [alias + '/', digest(readFileSync(join(image, 'manifest.json')))]);
    assert.notEqual(trailingAlias.status, 0); assert.match(trailingAlias.stderr.toString(), /directory snapshot open failed/); cases++;
    const marker = join(scratch, `executed-${cases}`);
    check(candidate => {
      for (const file of ['bin/oox', 'bin/oox-native']) writeFileSync(join(candidate, file), `#!/bin/sh\n/usr/bin/touch '${marker}'\nexit 99\n`);
      return repin(candidate);
    }, null);
    assert.equal(existsSync(marker), false, 'verification must never execute candidate entrypoints');
    function emit(edit, diagnostic) {
      const candidate = join(scratch, `emit candidate ${cases}`);
      copyImage(candidate);
      if (edit) edit(candidate);
      const result = invoke(command, ['--emit-manifest', candidate]);
      if (diagnostic) {
        assert.notEqual(result.status, 0); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0, result.stderr.toString());
      }
      rmSync(candidate, { recursive: true, force: true }); cases++;
      return result.stdout.toString();
    }
    const emitted = emit(null);
    assert.deepEqual(JSON.parse(emitted), JSON.parse(readFileSync(join(image, 'manifest.json'))));
    assert.equal(emit(null), emitted, 'manifest output must be deterministic');
    assert.equal(emit(candidate => { rmSync(join(candidate, 'manifest.json')); }), emitted);
    assert.equal(emit(candidate => { writeFileSync(join(candidate, 'manifest.json'), 'ignored existing manifest'); }), emitted);
    const inventory = JSON.parse(emitted).files;
    function preflight(edit, diagnostic) {
      const input = join(scratch, `preflight input ${cases}`);
      copyImage(input);
      if (edit) edit(input);
      const grants = inventory.flatMap(row => [row.path === 'share/bootstrap-verification.json' ? '--source' : '--asset', row.path, join(input, row.path)]);
      // Fresh exports preflight only immutable payloads, with no write or
      // directory grants. They must not require installed-image modes.
      const result = invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'emit-manifest',
        '--config', 'platform', process.platform, '--config', 'architecture', process.arch, ...grants]);
      if (diagnostic) {
        assert.equal(result.status, 1); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), emitted);
      }
      rmSync(input, { recursive: true, force: true }); cases++;
    }
    preflight(null);
    preflight(input => { chmodSync(join(input, 'bin/oox-native'), 0o600); });
    for (const [edit, diagnostic] of [
      [report => { report.exactNativeRegeneration = false; }, /unverified bootstrap evidence claim/],
      [report => { report.resources[0].signal = 9; }, /bootstrap stage failed/],
      [report => { report.resources[0].generation = 'regenerated'; }, /bootstrap stage generation mismatch/],
      [report => { report.resources[0].stage = 'invented'; }, /bootstrap stage order mismatch/],
      [report => { report.resources.push(report.resources[0]); }, /invalid bootstrap stage inventory/],
      [report => { report.extraClaim = true; }, /invalid bootstrap evidence schema/],
    ]) preflight(input => {
      const path = join(input, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); edit(report);
      writeFileSync(path, JSON.stringify(report));
    }, diagnostic);
    preflight(input => { writeFileSync(join(input, 'src/oox-native.oox'), 'tampered'); }, /bootstrap evidence payload mismatch/);
    function prepare(edit, diagnostic) {
      const input = join(scratch, `preparation input ${cases}`), output = join(scratch, `preparation output ${cases}`);
      copyImage(input);
      if (edit) edit(input);
      const grants = inventory.flatMap(row => [row.path === 'share/bootstrap-verification.json' ? '--source' : '--asset', row.path, join(input, row.path)]);
      const result = invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'prepare-image',
        '--config', 'platform', process.platform, '--config', 'architecture', process.arch, '--directory-new', 'image', output, ...grants]);
      if (diagnostic) {
        assert.notEqual(result.status, 0); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic); assert.equal(existsSync(output), false);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        const identity = statSync(output, { bigint: true });
        assert.equal(result.stdout.toString(), `native image directory identity: ${identity.dev}:${identity.ino}\nnative image directories prepared\n`);
        for (const path of ['', 'bin', 'share', 'src', 'src/compiler', 'src/runtime']) {
          assert.equal(statSync(join(output, path)).mode & 0o7777, 0o700);
        }
        assert.deepEqual(readdirSync(output).sort(), ['bin', 'share', 'src']);
        assert.deepEqual(readdirSync(join(output, 'src')).sort(), ['compiler', 'runtime']);
        for (const path of ['bin', 'share', 'src/compiler', 'src/runtime']) assert.deepEqual(readdirSync(join(output, path)), []);
      }
      rmSync(input, { recursive: true, force: true }); rmSync(output, { recursive: true, force: true }); cases++;
    }
    prepare(null);
    prepare(input => { writeFileSync(join(input, 'src/oox-native.oox'), 'tampered'); }, /bootstrap evidence payload mismatch/);
    prepare(input => { const path = join(input, 'share/bootstrap-verification.json'); const report = JSON.parse(readFileSync(path));
      report.exactNativeRegeneration = false; writeFileSync(path, JSON.stringify(report)); }, /unverified bootstrap evidence claim/);
    function assemble(edit, diagnostic, omitted, binary = join(relocated, 'program'), committed = 0, ordinary = false) {
      const input = join(scratch, `assembly input ${cases}`), output = join(scratch, `assembly output ${cases}`);
      copyImage(input); mkdirSync(output, { mode: 0o700 });
      for (const path of ['bin', 'share', 'src', 'src/compiler', 'src/runtime']) mkdirSync(join(output, path), { mode: 0o700 });
      if (edit) edit(input);
      const grants = inventory.flatMap(row => [row.path === 'share/bootstrap-verification.json' ? '--source' : '--asset', row.path, join(input, row.path)]);
      const outputs = [...inventory.map(row => row.path), 'manifest.json'].filter(path => path !== omitted)
        .flatMap(path => [!ordinary && (path === 'bin/oox' || path === 'bin/oox-native') ? '--output-executable' : '--output', path, join(output, path)]);
      const result = invoke(binary, ['--resource-profile', 'compiler', '--config', 'operation', 'publish-image',
        '--config', 'platform', process.platform, '--config', 'architecture', process.arch, ...grants, ...outputs]);
      if (diagnostic) {
        assert.notEqual(result.status, 0); assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), diagnostic);
        assert.equal(existsSync(join(output, 'manifest.json')), false, 'failed assembly must not publish its completion manifest');
        for (const [index, row] of inventory.entries()) {
          assert.equal(existsSync(join(output, row.path)), index < committed, `unexpected partial payload: ${row.path}`);
          if (index < committed) {
            assert.deepEqual(readFileSync(join(output, row.path)), readFileSync(join(input, row.path)));
            assert.equal(statSync(join(output, row.path)).mode & 0o7777, row.path.startsWith('bin/') ? 0o755 : 0o600);
          }
        }
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), 'native image payloads and manifest published\n');
        for (const row of inventory) {
          assert.deepEqual(readFileSync(join(output, row.path)), readFileSync(join(input, row.path)));
          assert.equal(statSync(join(output, row.path)).mode & 0o7777, row.path.startsWith('bin/') ? 0o755 : 0o600);
        }
        assert.equal(readFileSync(join(output, 'manifest.json'), 'utf8'), emitted);
        assert.equal(statSync(join(output, 'manifest.json')).mode & 0o7777, 0o600);
        const intendedDigest = digest(Buffer.from(emitted));
        assert.equal(successful(command, [output, intendedDigest]), 'native image snapshots verified\n');
        writeFileSync(join(output, 'bin/oox-native'), 'changed after publication');
        repin(output);
        const changed = invoke(command, [output, intendedDigest]);
        assert.notEqual(changed.status, 0); assert.equal(changed.stdout.length, 0);
        assert.match(changed.stderr.toString(), /image manifest digest mismatch/); cases++;
      }
      for (const path of ['', 'bin', 'share', 'src/compiler', 'src/runtime'])
        assert.deepEqual(readdirSync(join(output, path)).filter(name => name.startsWith('.oox-publish-')), []);
      rmSync(input, { recursive: true, force: true }); rmSync(output, { recursive: true, force: true }); cases++;
    }
    assemble(null);
    assemble(null, /image payload publication not committed: bin\/oox/, null, undefined, 0, true);
    assemble(null, /image payload publication not committed: bin\/oox/, 'bin/oox');
    assemble(null, /image payload publication not committed: bin\/oox-native/, 'bin/oox-native', undefined, 1);
    assemble(input => {
      const path = join(input, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); report.exactNativeRegeneration = false; writeFileSync(path, JSON.stringify(report));
    }, /unverified bootstrap evidence claim/);
    assemble(input => { writeFileSync(join(input, 'src/oox-native.oox'), 'tampered'); }, /bootstrap evidence payload mismatch/);
    assemble(input => { writeFileSync(join(input, 'bin/oox'), ''); }, /invalid image file size/);
    assemble(null, /image payload publication not committed: share\/compiler.ooxbc/, 'share/compiler.ooxbc', undefined, 3);
    assemble(null, /image manifest publication not committed/, 'manifest.json', undefined, 9);
    for (const [boundary, replacement, diagnostic, committed] of [
      ['fchmod(pub_fd,0755)', '(errno=EPERM,-1)', /image payload publication not committed: bin\/oox/, 0],
      ['renameat(output->fd,pub_name,output->fd,output->name)', '(++test_publications==4?(errno=EIO,-1):renameat(output->fd,pub_name,output->fd,output->name))', /image payload publication not committed: share\/compiler.ooxbc/, 3],
      ['fsync(output->fd)', '(++test_publications==4?(errno=EIO,-1):fsync(output->fd))', /image payload committed without directory sync acknowledgement: share\/compiler.ooxbc/, 4],
      ['renameat(output->fd,pub_name,output->fd,output->name)', '(++test_publications==10?(errno=EIO,-1):renameat(output->fd,pub_name,output->fd,output->name))', /image manifest publication not committed/, 9],
    ]) {
      let c = readFileSync(cPath, 'utf8'); assert.equal(c.split(boundary).length, 2);
      assert.equal(c.split('static V file_publish_bytes(V key,V body,int executable){').length, 2);
      c = c.replace('static V file_publish_bytes(V key,V body,int executable){', 'static int test_publications=0;\nstatic V file_publish_bytes(V key,V body,int executable){').replace(boundary, replacement);
      const source = join(scratch, `assembly-fault-${cases}.c`), binary = join(scratch, `assembly-fault-${cases}`); writeFileSync(source, c);
      successful('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
        source, ...(sanitized ? [sanitizerOptions] : []), '-o', binary, ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
      assemble(null, diagnostic, null, binary, committed);
    }
    function publish(edit, diagnostic, publicationCommand = command, committed = false) {
      const candidate = join(scratch, `publish candidate ${cases}`);
      copyImage(candidate);
      const path = join(candidate, 'manifest.json');
      if (edit) edit(candidate);
      const before = existsSync(path) ? readFileSync(path) : null;
      const result = invoke(publicationCommand, ['--publish-manifest', candidate]);
      if (diagnostic) {
        assert.notEqual(result.status, 0); assert.equal(result.stdout.length, 0);
        assert.match(result.stderr.toString(), diagnostic);
        if (committed) assert.equal(readFileSync(path, 'utf8'), emitted);
        else if (before) assert.deepEqual(readFileSync(path), before, 'failed publication must preserve destination');
        else assert.equal(existsSync(path), false);
      } else {
        assert.equal(result.status, 0, result.stderr.toString()); assert.equal(result.stderr.length, 0);
        assert.equal(result.stdout.toString(), 'native image manifest published\n');
        assert.equal(readFileSync(path, 'utf8'), emitted);
        assert.equal(statSync(path).mode & 0o777, 0o600);
        assert.equal(successful(publicationCommand, ['--publish-manifest', candidate]), 'native image manifest published\n');
        assert.equal(readFileSync(path, 'utf8'), emitted, 'repeated publication must preserve exact generated bytes');
        assert.equal(successful(command, [candidate, digest(readFileSync(path))]), 'native image snapshots verified\n');
      }
      assert.deepEqual(readdirSync(candidate).filter(name => name.startsWith('.oox-publish-')), []);
      rmSync(candidate, { recursive: true, force: true }); cases++;
    }
    publish(null);
    publish(candidate => { rmSync(join(candidate, 'manifest.json')); });
    publish(candidate => { writeFileSync(join(candidate, 'manifest.json'), 'old malformed metadata'); });
    const oldAlias = join(scratch, `old manifest alias ${cases}`);
    const oldManifest = readFileSync(join(image, 'manifest.json'));
    publish(candidate => {
      writeFileSync(join(candidate, 'manifest.json'), 'retained hard-link metadata');
      linkSync(join(candidate, 'manifest.json'), oldAlias);
    });
    assert.equal(readFileSync(oldAlias, 'utf8'), 'retained hard-link metadata'); rmSync(oldAlias);
    publish(candidate => {
      const path = join(candidate, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); report.exactNativeRegeneration = false;
      writeFileSync(path, JSON.stringify(report));
    }, /unverified bootstrap evidence claim/);
    publish(candidate => { writeFileSync(join(candidate, 'src/oox-native.oox'), 'tampered'); }, /bootstrap evidence payload mismatch/);
    publish(candidate => {
      rmSync(join(candidate, 'manifest.json')); symlinkSync(join(image, 'manifest.json'), join(candidate, 'manifest.json'));
    }, /output requires regular file or absent destination/);
    assert.deepEqual(readFileSync(join(image, 'manifest.json')), oldManifest);
    for (const [boundary, replacement, diagnostic, committed] of [
      ['write(pub_fd,body.bytes+offset,body.length-offset)', '(errno=ENOSPC,-1)', /publication not committed/, false],
      ['fsync(pub_fd)', '(errno=EIO,-1)', /publication not committed/, false],
      ['renameat(output->fd,pub_name,output->fd,output->name)', '(errno=EIO,-1)', /publication not committed/, false],
      ['fsync(output->fd)', '(errno=EIO,-1)', /committed without directory sync acknowledgement/, true],
    ]) {
      const c = readFileSync(cPath, 'utf8');
      assert.equal(c.split(boundary).length, 2, 'unique publication fault boundary');
      const injected = join(scratch, `publication fault ${cases}.c`);
      writeFileSync(injected, c.replace(boundary, replacement));
      const faultTool = join(scratch, `publication fault tool ${cases}`); cpSync(relocated, faultTool, { recursive: true });
      successful('/usr/bin/cc', ['-std=c11', ...(sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
        injected, ...(sanitized ? [sanitizerOptions] : []), '-o', join(faultTool, 'program'), ...(process.platform === 'darwin' ? [] : ['-lcrypto'])]);
      publish(candidate => { writeFileSync(join(candidate, 'manifest.json'), 'previous manifest'); },
        diagnostic, join(faultTool, 'oox-image-verify'), committed);
      rmSync(faultTool, { recursive: true, force: true });
    }
    const engine = fileURLToPath(new URL('../bootstrap/engine/target/release/objective-oxide', import.meta.url));
    if (!sanitized && existsSync(engine)) {
      const parityImage = join(scratch, 'source vm parity'); copyImage(parityImage);
      cpSync(fileURLToPath(new URL('../compiler', import.meta.url)), join(parityImage, 'compiler'), { recursive: true });
      const harness = join(scratch, 'manifest-parity.ooxh');
      mkdirSync(join(parityImage, 'tool'));
      for (const source of toolSnapshots) writeFileSync(join(parityImage, source.logical), source.bytes);
      writeFileSync(harness, 'name "native tool source parity"\nset operation "inspect-tool-sources"\n' +
        toolSnapshots.map(source => `set ${source.logical} "${source.sha256}"\n`).join(''));
      for (const mode of ['run', 'vm-bootstrap']) {
        const invokeParity = () => spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        const result = invokeParity();
        assert.ifError(result.error); assert.equal(result.signal, null); assert.equal(result.status, 0, result.stderr.toString());
        assert.equal(result.stdout.toString(), 'native image tool sources verified\n'); cases++;
        const path = join(parityImage, toolSnapshots[0].logical);
        writeFileSync(path, 'changed source');
        const rejected = invokeParity();
        assert.ifError(rejected.error); assert.equal(rejected.signal, null); assert.equal(rejected.status, 1);
        assert.equal(rejected.stdout.length, 0); assert.match(rejected.stderr.toString(), /image tool source differs: tool\/native-image-tool-driver.oox: artifact digest mismatch/); cases++;
        writeFileSync(path, toolSnapshots[0].bytes);
      }
      for (const source of bootstrapSnapshots) {
        const path = join(parityImage, source.logical);
        mkdirSync(join(path, '..'), { recursive: true }); writeFileSync(path, source.bytes);
      }
      writeFileSync(harness, 'name "native bootstrap input parity"\nset operation "inspect-bootstrap-inputs"\n' +
        bootstrapSnapshots.map(source => `set ${source.logical} "${source.sha256}"\n`).join(''));
      for (const mode of ['run', 'vm-bootstrap']) {
        const invokeParity = () => spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        const result = invokeParity();
        assert.ifError(result.error); assert.equal(result.signal, null); assert.equal(result.status, 0, result.stderr.toString());
        assert.equal(result.stdout.toString(), 'native bootstrap inputs verified\n'); cases++;
        const path = join(parityImage, bootstrapSnapshots[0].logical);
        writeFileSync(path, 'changed input');
        const rejected = invokeParity();
        assert.ifError(rejected.error); assert.equal(rejected.signal, null); assert.equal(rejected.status, 1);
        assert.equal(rejected.stdout.length, 0); assert.match(rejected.stderr.toString(), /bootstrap input differs: bootstrap\/oox-native.oox: artifact digest mismatch/); cases++;
        writeFileSync(path, bootstrapSnapshots[0].bytes);
      }
      bootstrapInputParity = true;
      for (const [logical, path] of stageFiles) {
        mkdirSync(join(parityImage, logical, '..'), { recursive: true });
        writeFileSync(join(parityImage, logical), readFileSync(path));
      }
      for (const index of [0, 9, 14, 18, 19]) {
        stageInvoke(index);
        const row = stageRows[index];
        writeFileSync(harness, 'name "native stage acceptance parity"\nset operation "inspect-bootstrap-stage"\n' +
          Object.entries({ 'stage.index': String(index), 'stage.name': row.stage, 'stage.generation': row.generation,
            'stage.profile': row.resourceProfile }).map(([key, value]) => `set ${key} "${value}"\n`).join(''));
        for (const mode of ['run', 'vm-bootstrap']) {
          const invokeParity = () => spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
          writeFileSync(join(parityImage, 'actual'), readFileSync(actualPath));
          const accepted = invokeParity();
          assert.ifError(accepted.error); assert.equal(accepted.signal, null); assert.equal(accepted.status, 0, accepted.stderr.toString());
          assert.equal(accepted.stdout.toString(), `native bootstrap stage accepted${index === 9 ? ' capture/9' : ''}\n`); cases++;
          writeFileSync(join(parityImage, 'actual'), 'changed');
          const rejected = invokeParity();
          assert.ifError(rejected.error); assert.equal(rejected.signal, null); assert.equal(rejected.status, 1);
          assert.equal(rejected.stdout.length, 0); assert.match(rejected.stderr.toString(), /invalid bootstrap stage C output|bootstrap stage output differs/); cases++;
        }
      }
      bootstrapStageParity = true;
      for (const timedOut of [false, true]) for (const mode of ['run', 'vm-bootstrap']) {
        const row = stageRows[0];
        writeFileSync(join(parityImage, 'child.report'), childText({ ...childRecord, timedOut }));
        writeFileSync(harness, 'name "native child result parity"\nset operation "inspect-bootstrap-child"\n' +
          Object.entries({ 'stage.index': '0', 'stage.name': row.stage, 'stage.generation': row.generation,
            'stage.profile': row.resourceProfile, 'child.status': '0', 'child.signal': '' })
            .map(([key, value]) => `set ${key} "${value}"\n`).join(''));
        const result = spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        assert.ifError(result.error); assert.equal(result.signal, null);
        assert.equal(result.status, timedOut ? 1 : 0, result.stderr.toString());
        if (timedOut) { assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /bootstrap child timeout failed/); }
        else assert.equal(result.stdout.toString(), `${JSON.stringify(childRecord)}\n`);
        cases++;
      }
      bootstrapChildParity = true;
      writeFileSync(harness, 'name "native bootstrap program parity"\nset operation "emit-bootstrap-program"\n');
      for (const mode of ['run', 'vm-bootstrap']) {
        const result = spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        assert.ifError(result.error); assert.equal(result.signal, null); assert.equal(result.status, 0, result.stderr.toString());
        assert.equal(result.stdout.toString(), emittedProgram); cases++;
      }
      bootstrapProgramParity = true;
      for (const count of ['20', '19']) for (const mode of ['run', 'vm-bootstrap']) {
        writeFileSync(harness, `name "native bootstrap completion parity"\nset operation "inspect-bootstrap-completion"\nset stage.count "${count}"\n`);
        const result = spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        assert.ifError(result.error); assert.equal(result.signal, null);
        assert.equal(result.status, count === '20' ? 0 : 1, result.stderr.toString());
        if (count === '20') assert.equal(result.stdout.toString(), 'native bootstrap program complete\n');
        else { assert.equal(result.stdout.length, 0); assert.match(result.stderr.toString(), /incomplete bootstrap program/); }
        cases++;
      }
      writeFileSync(harness, `name "native manifest parity"\nset operation "emit-manifest"\nset platform "${process.platform}"\nset architecture "${process.arch}"\n`);
      for (const mode of ['run', 'vm-bootstrap']) {
        const result = spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        assert.ifError(result.error); assert.equal(result.signal, null); assert.equal(result.status, 0, result.stderr.toString());
        assert.match(result.stderr.toString(), /^(?:active harness: native manifest parity\n)?$/);
        assert.deepEqual(JSON.parse(result.stdout.toString()), JSON.parse(emitted)); cases++;
      }
      for (const operation of ['publish-manifest', 'publish-image']) for (const mode of ['run', 'vm-bootstrap']) {
        writeFileSync(harness, `name "native manifest parity"\nset operation "${operation}"\nset platform "${process.platform}"\nset architecture "${process.arch}"\n`);
        writeFileSync(join(parityImage, 'manifest.json'), 'old malformed metadata');
        const result = spawnSync(engine, [mode, driver, '--harness', harness], { cwd: parityImage, env, timeout: 240000, maxBuffer: 8 * 1024 * 1024 });
        assert.ifError(result.error); assert.equal(result.signal, null); assert.notEqual(result.status, 0);
        assert.ok(result.stderr.toString().includes(`File.${operation === 'publish-image' ? 'publishExecutableBytes' : 'publishBytes'} requires native output grants`), result.stderr.toString());
        assert.equal(result.stdout.length, 0);
        assert.equal(readFileSync(join(parityImage, 'manifest.json'), 'utf8'), 'old malformed metadata'); cases++;
      }
      sourceVmParity = true; rmSync(parityImage, { recursive: true, force: true });
    }
    const roundTrip = join(scratch, `round trip ${cases}`);
    copyImage(roundTrip); writeFileSync(join(roundTrip, 'manifest.json'), emitted);
    assert.equal(successful(command, [roundTrip, digest(Buffer.from(emitted))]), 'native image snapshots verified\n'); cases++;
    rmSync(roundTrip, { recursive: true, force: true });
    emit(candidate => {
      const path = join(candidate, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); report.exactNativeRegeneration = false;
      writeFileSync(path, JSON.stringify(report));
    }, /unverified bootstrap evidence claim/);
    emit(candidate => {
      const path = join(candidate, 'share/bootstrap-verification.json');
      const report = JSON.parse(readFileSync(path)); report.resources[0].exitCode = 1;
      writeFileSync(path, JSON.stringify(report));
    }, /bootstrap stage failed/);
    emit(candidate => { writeFileSync(join(candidate, 'src/oox-native.oox'), 'tampered'); }, /bootstrap evidence payload mismatch/);
    emit(candidate => { writeFileSync(join(candidate, 'bin/oox'), Buffer.alloc(0)); }, /invalid image file size/);
    emit(candidate => { chmodSync(join(candidate, 'bin/oox-native'), 0o600); }, /invalid image snapshot permissions/);
    emit(candidate => { rmSync(join(candidate, 'share/bootstrap-verification.json')); }, /non-regular or symlink file/);
    const emittedMarker = join(scratch, `emitted-entrypoint-${cases}`);
    const changed = JSON.parse(emit(candidate => {
      for (const file of ['bin/oox', 'bin/oox-native']) writeFileSync(join(candidate, file), `#!/bin/sh\n/usr/bin/touch '${emittedMarker}'\nexit 99\n`);
    }));
    assert.equal(existsSync(emittedMarker), false, 'manifest emission must never execute candidate entrypoints');
    assert.notEqual(changed.files.find(row => row.path === 'bin/oox').sha256, JSON.parse(emitted).files.find(row => row.path === 'bin/oox').sha256);
    const rawReport = invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'emit-manifest',
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      '--asset', 'share/bootstrap-verification.json', join(image, 'share/bootstrap-verification.json')]);
    assert.notEqual(rawReport.status, 0); assert.equal(rawReport.stdout.length, 0);
    assert.match(rawReport.stderr.toString(), /bootstrap evidence text snapshot not granted/); cases++;
    const missingOutput = invoke(join(relocated, 'program'), ['--resource-profile', 'compiler', '--config', 'operation', 'publish-manifest',
      '--config', 'platform', process.platform, '--config', 'architecture', process.arch,
      ...JSON.parse(emitted).files.flatMap(row => [row.path === 'share/bootstrap-verification.json' ? '--source' : '--asset', row.path, join(image, row.path)])]);
    assert.notEqual(missingOutput.status, 0); assert.equal(missingOutput.stdout.length, 0);
    assert.match(missingOutput.stderr.toString(), /publication not committed/); cases++;
    const unsupported = invoke(join(relocated, 'program'), ['--config', 'operation', 'unsupported',
      '--asset', 'unused', join(image, 'share/bootstrap-verification.json')]);
    assert.notEqual(unsupported.status, 0); assert.equal(unsupported.stdout.length, 0);
    assert.match(unsupported.stderr.toString(), /unsupported native image operation/); cases++;
    const help = invoke(command, ['--help']); assert.equal(help.status, 0); assert.match(help.stdout.toString(), /trusted-manifest-sha256/); cases++;
    const missingDigest = invoke(command, [image]); assert.notEqual(missingDigest.status, 0); cases++;
    rmSync(join(relocated, 'program')); symlinkSync(join(tool, 'program'), join(relocated, 'program'));
    const missingVerifier = invoke(command, [image, digest(readFileSync(join(image, 'manifest.json')))]);
    assert.notEqual(missingVerifier.status, 0); assert.match(missingVerifier.stderr.toString(), /trusted native verifier executable is missing/); cases++;
  }
  console.log(JSON.stringify({ cases, normalAndSanitized: true, relocated: true, candidateEntrypointsExecuted: false,
    manifestGeneration: true, deterministicManifest: true, manifestRoundTrip: true, manifestPublication: true,
    publicationFaults: true, nativeImageAssembly: true, nativeExecutableRoles: true, hostChmodRequired: false, sourceVmParity, bootstrapInputParity, bootstrapStageParity, bootstrapProgramParity, bootstrapChildParity,
    rustOrNodeRequiredAtVerification: false, signaturesVerified: false, liveDirectoryRaceProtection: false }));
} finally { rmSync(scratch, { recursive: true, force: true }); }
