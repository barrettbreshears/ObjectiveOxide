// One explicit fixture per package application. Do not infer grants from an
// application's bytecode: a newly requested capability must be reviewed.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';
import { imageSources, writeCompilerImage } from './native-compiler-image.mjs';
import { entryInventoryDigest } from './native-package-entry-results.mjs';
import { hashPackageBytes as hash, packageArtifactFromCli, verifyNativePackageReceipts } from './native-pipeline-package-artifacts.mjs';
import { compilerToolPrefix, systemCompiler } from './native-system-compiler.mjs';
import { parseUniqueJson } from './unique-json.mjs';

const root = fileURLToPath(new URL('..', import.meta.url));
const read = path => readCheckedFile(path, 8388608);
const config = (key, value) => ['--config', key, value];
const source = (name, path) => ['--source', name, path];
const compiler = ['--resource-profile', 'compiler'];
const noClock = ['--time-random', 'none', 'none'];
const loopback = ['--listen', '127.0.0.1:0', '1000'];
const hello = 'examples/hello.oox';
const grantHello = ctx => source(hello, join(ctx.project, hello));
const grantSetting = config('audit.fixture', 'true');
const grantAsset = () => source('media/http-text-asset-utf8.txt', join(root, 'media/http-text-asset-utf8.txt'));

function file(cwd, name, bytes) {
  const path = join(cwd, name);
  writeFileSync(path, bytes, { flag: 'wx', mode: 0o600 });
  return path;
}

function success(result) {
  assert.ifError(result.error);
  assert.equal(result.signal, null, 'application signalled');
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}

function match(label, bytes) {
  return { kind: 'fixture', fixtureLabel: label, outputSha256: hash(bytes) };
}

// Require the whole stdout stream, including empty lines and the CLI's LF.
export function verifyApplicationOutput(result, expected, label) {
  const bytes = success(result);
  assert.ok(bytes.equals(Buffer.from(expected)), 'unexpected application output: ' + label);
  return match(label, bytes);
}

function harness(entry, name, mode = 'bootstrap-vm') {
  const text = read(join(root, 'harnesses', name + '.ooxh')).toString();
  const block = text.split('check ' + mode + ' ../' + entry + '\n');
  assert.equal(block.length, 2, name);
  const lines = block[1].split(/^check /m)[0].trim().split('\n');
  return lines.map(line => {
    assert.match(line, /^expect-output ".*"$/, name);
    return JSON.parse(line.slice('expect-output '.length));
  });
}

export const applicationFixtures = new Map();
function register(entry, verify) {
  assert.ok(!applicationFixtures.has(entry), 'duplicate fixture for ' + entry);
  applicationFixtures.set(entry, verify);
}

function exact(entry, expected, grants, label = 'fixed output') {
  register(entry, ctx => {
    if (!grants) assert.doesNotMatch(ctx.artifact.toString(), /^capability /m, 'unexpected grants for ' + entry);
    return verifyApplicationOutput(ctx.run(grants ? grants(ctx) : []), expected, label);
  });
}

function fromHarness(entry, name, grants) {
  exact(entry, harness(entry, name).join('\n') + '\n', grants, name + '.ooxh');
}

exact(hello, 'Hello from Objective Oxide\n');
exact('examples/messaging.oox', 'clicked\n');
exact('examples/compile-shape.oox', 'clicked\n');
exact('examples/nested-import-main.oox', 'nested import\n');
exact('examples/results.oox', 'catalog-title\nmissing\n');
fromHarness('examples/api.oox', 'compiler-bootstrap-vm-api');
fromHarness('examples/vm-json.oox', 'compiler-bootstrap-vm-json');
fromHarness('examples/native-capabilities.oox', 'native-capabilities', ctx =>
  [...config('native.mode', 'native'), ...grantHello(ctx)]);
// The core harness lists nonempty lines. The scanner returns three strings
// with trailing newlines, each followed by println's own newline.
const scan = harness('examples/compiler-scan.oox', 'core', 'vm');
for (const after of [11, 10, 4]) scan.splice(after, 0, '');
exact('examples/compiler-scan.oox', scan.join('\n') + '\n', null, 'core.ooxh scanner');

for (const name of ['buffers', 'constructor-statements', 'cursors', 'functions', 'json',
  'numbers', 'objects', 'program-tables', 'storage', 'strings']) {
  fromHarness('examples/native-' + name + '.oox', 'native-' + name);
}
for (const name of [
  'auth-envelope', 'auth-json-number', 'auth-json-syntax', 'auth-signature', 'auth-text',
  'buffer-index', 'buffer-records', 'call-frames', 'configuration', 'debug-trace',
  'http-application', 'http-body-framing', 'http-form', 'http-header-fields', 'http-host',
  'http-legacy-url', 'http-media-type', 'http-request-form', 'http-request-framing',
  'http-response-framing', 'http-returned-response', 'http-router', 'job-list', 'job-summary',
  'json-object', 'json-parse', 'json-string-codec', 'json-syntax-parser', 'json-tree-parser',
  'local-budget', 'local-records', 'program-limits', 'return-values', 'session-claim-policy',
  'source-files', 'stack-budget', 'stack-trace', 'string-concat', 'string-order',
  'verified-csrf', 'verified-session-claims',
]) fromHarness('runtime/' + name + '-driver.oox', 'runtime-' + name);
fromHarness('runtime/scalar-time-random-driver.oox', 'scalar-time-random');
fromHarness('runtime/native-package-manifest-policy-driver.oox', 'runtime-native-package-manifest');
fromHarness('runtime/scalar-driver.oox', 'runtime-scalar-vm');
fromHarness('runtime/native-conformance.oox', 'compiler-native-c');
fromHarness('runtime/http-router-properties.oox', 'runtime-http-router-properties');

for (const name of ['compiler-bootstrap-borrowed-message-arguments', 'compiler-bootstrap-nested-argument-scan',
  'compiler-bootstrap-selector-member-chain', 'compiler-field-argument-type', 'compiler-function-local-shadow',
  'compiler-local-shadow', 'compiler-nested-receiver', 'compiler-self-selector-scope', 'crypto-sha256']) {
  fromHarness('fixtures/' + name + '.oox', name);
}
for (const name of ['bare-constructor', 'call-field-chain', 'member-read', 'member-write',
  'object-state', 'selector-boundary', 'self-rebinding']) {
  fromHarness('fixtures/runtime-' + name + '-program.oox', 'runtime-' + name);
}
fromHarness('fixtures/runtime-object-program.oox', 'runtime-scalar-vm');
exact('fixtures/runtime-json-parse-program.oox', [
  '-9223372036854775808', '2', 'hello', 'true', '[null,1.5]', '{"b":true,"changed":7,"s":"hello"}',
  '{"a":{"b":true,"s":"hello"},"min":-9223372036854775808,"v":[null,1.5],"z":2}', 'null', '[null]', '[true,3]', '',
].join('\n'));
exact('fixtures/runtime-configuration-program.oox', 'before\nafter\nafter\n\n', () => grantSetting);
exact('fixtures/runtime-source-files-program.oox', 'true\nfixture\nfalse\n', ctx =>
  source('src/input.oox', file(ctx.cwd, 'source', 'fixture')));
fromHarness('fixtures/time-random.oox', 'time-random', () => ['--time-random', 'system', 'system']);
register('fixtures/file-publication.oox', ctx => {
  const path = join(ctx.cwd, 'output');
  const result = verifyApplicationOutput(ctx.run(['--output', 'state/data', path]), '1\n', 'binary publication');
  assert.deepEqual(read(path), Buffer.from(Array.from({ length: 256 }, (_, i) => i)));
  return result;
});

for (const name of ['artifact-digest', 'file-state']) {
  fromHarness('runtime/' + name + '-driver.oox', 'runtime-' + name, grantAsset);
}
fromHarness('runtime/private-secrets-driver.oox', 'runtime-private-secrets', () => grantSetting);
for (const name of ['session-authority', 'webhook-signature']) {
  fromHarness('runtime/' + name + '-driver.oox', 'runtime-' + name, () => [...grantSetting, ...noClock]);
}
for (const name of ['http-handler-recovery', 'http-server', 'http-transport']) {
  fromHarness('runtime/' + name + '-driver.oox', 'runtime-' + name, () => loopback);
}
for (const entry of ['runtime/native-http-transport-driver.oox', 'runtime/native-server.oox']) {
  register(entry, async ctx => match('loopback HTTP response bytes', await ctx.runHttp()));
}

const helloArtifact = ctx => ctx.built.get(hello).bytecode;
for (const name of ['scalar-configured-vm', 'scalar-system-host']) {
  exact('runtime/' + name + '.oox', 'Hello from Objective Oxide\n\n', ctx => [
    ...config('scalar.input', 'input'), ...source('input', helloArtifact(ctx)),
    ...(name === 'scalar-system-host' ? noClock : []),
  ], 'scalar VM Hello World');
}
exact('runtime/scalar-system-time-random.oox', '', () => noClock, 'empty main, no clock or entropy access');

for (const name of ['import-lexer', 'linked-policy', 'return-scan']) {
  fromHarness('compiler-' + name + '-driver.oox', 'compiler-' + name, ctx => [...compiler, ...grantHello(ctx)]);
}
register('compiler-lexer-chunks-driver.oox', ctx => {
  const count = 16385;
  const path = file(ctx.cwd, 'input', 'a '.repeat(count));
  return verifyApplicationOutput(ctx.run([...compiler, ...config('lexer.mode', 'lex'), ...config('lexer.input', 'input'),
    ...source('input', path)]), 'ident a\n'.repeat(count), 'lexer crosses 16,384 tokens');
});
fromHarness('runtime/compact-source-cursor-driver.oox', 'runtime-compact-source-cursor', ctx =>
  [...compiler, ...config('cursor.source', 'src'), ...source('src', join(ctx.project, 'compiler/ooxc.oox'))]);

// Keep the full compiler probes separate from the smaller semantic fixtures.
// Never convert a crash, an unexpected refusal or partial output to a pass.
export function checkCompilerProbe(result, expected, label, limit) {
  if (result.status === 0) return verifyApplicationOutput(result, expected, label);
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 1);
  assert.equal(result.stdout.length, 0);
  const diagnostic = 'native-error: ' + limit + ' budget exceeded';
  assert.deepEqual(result.stderr, Buffer.from(diagnostic + '\n'));
  return { kind: 'resource-refusal', diagnostic, diagnosticSha256: hash(result.stderr) };
}

const fixture = name => read(join(root, 'scripts/fixtures/native-child-' + name));
// Lower the same pinned bytecode as a value-returning process. Only the
// harness supplies executable and publication grants, in a private directory.
function compiledChild(ctx, child, input, expected, label, limit, otherArtifact) {
  const moduleSha256 = hash(read(ctx.compilerArtifact));
  const backend = ctx.built.get('runtime/native-staged-backend.oox').executable;
  function lower(budget) {
    return ctx.invoke(backend, [...compiler, ...config('native.input', 'child'),
      ...config('native.expected_sha256', moduleSha256), ...config('native.value_limit', String(budget)),
      ...source('child', ctx.compilerArtifact)], ctx.cwd);
  }
  function build(budget) {
    const code = success(lower(budget));
    assert.ok(code.toString().startsWith('#define OOX_VALUE_MODULE "' + moduleSha256 + '"\n#define _POSIX_C_SOURCE'));
    const path = file(ctx.cwd, 'value-' + budget + '.c', code);
    const binary = join(ctx.cwd, 'value-' + budget);
    success(ctx.invoke(systemCompiler(), ['-std=c11', '-O0', ...compilerToolPrefix(), path, '-o', binary,
      ...(process.platform === 'linux' ? ['-lcrypto'] : [])], ctx.cwd));
    return { binary, cSha256: hash(code) };
  }
  const { binary, cSha256 } = build(limit);
  function execute(name, path, artifact) {
    const work = join(ctx.cwd, name);
    mkdirSync(work, { mode: 0o700 });
    return child(artifact, input, [...config('compiler.child.engine', 'native'),
      '--execute', 'child.compiler', path, '--process-directory', 'child.work', work,
      '--output', 'child.input', join(work, 'input.oox')]);
  }
  function refused(result, reason) {
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 1);
    assert.equal(result.stdout.length, 0);
    assert.deepEqual(result.stderr, Buffer.from('native-error: ' + reason + '\n'));
  }
  const result = verifyApplicationOutput(execute('compiled', binary, ctx.compilerArtifact), expected, label);
  refused(execute('mismatch', binary, otherArtifact), 'child artifact mismatch');
  for (const invalid of ['-1', '0', '01', 'invalid', '9223372036854775808']) {
    refused(lower(invalid), 'invalid native value budget');
  }
  const limited = build(1).binary;
  refused(execute('limited', limited, ctx.compilerArtifact), 'child failed');
  // The driver reports a generic failure. Replay its exact input to prove
  // that the child's instruction ceiling caused the refusal.
  const lexer = ctx.entry === 'runtime/compiler-lexer-driver.oox';
  const name = lexer ? 'lexer/input.oox' : 'compiler/ooxc.oox';
  refused(ctx.invoke(limited, [...compiler, ...config('compiler.input', name),
    ...config('compiler.mode', lexer ? 'lex-value' : 'bytecode-value'), ...source(name, 'input.oox')],
    join(ctx.cwd, 'limited')), 'instruction budget exceeded');
  return { ...result, moduleSha256, cSha256, instructionLimit: limit,
    refusedWrongArtifact: true, refusedExhaustedBudget: true };
}

const compilerProbes = new Map();
for (const [name, program, harnessName, limit] of [
  ['child', 'import', 'runtime-compiler-child', 0],
  ['lexer', 'lexer', 'runtime-compiler-lexer', 1000000],
  ['self', 'assembler', 'runtime-compiler-self-probe', 50000000],
]) {
  const entry = 'runtime/compiler-' + name + '-driver.oox';
  const allowInstructionRefusal = name === 'self';
  compilerProbes.set(entry, { limit, allowInstructionRefusal });
  const expected = harness(entry, harnessName).join('\n') + '\n';
  register(entry, ctx => {
    const key = name === 'lexer' ? 'compiler.lexer.artifact' : 'compiler.child.artifact';
    function child(artifact, input, grants = []) {
      const args = [...compiler, ...config(key, 'compiler'), ...source('compiler', artifact)];
      if (name === 'self') args.push(...config('compiler.child.source', 'src'), ...source('src', input));
      return ctx.run([...args, ...grants]);
    }

    // The self driver fixes the module path. Compile the small program in
    // a private project with the same logical name and only its own source.
    const directory = join(ctx.cwd, 'child');
    mkdirSync(join(directory, 'compiler'), { recursive: true, mode: 0o700 });
    const sourceBytes = fixture(program + '.oox');
    const input = file(directory, 'compiler/ooxc.oox', sourceBytes);
    const compiled = ctx.invoke(ctx.launcher, ['--project-root', directory, 'bytecode', input], ctx.cwd);
    const bytes = packageArtifactFromCli(compiled);
    const artifact = file(ctx.cwd, 'fixture.ooxbc', bytes);
    const assembly = name === 'self' ? fixture('assembler.txt') : null;
    const result = verifyApplicationOutput(child(artifact, assembly && file(ctx.cwd, 'assembly', assembly)),
      expected, 'bounded child ' + program);
    if (assembly) {
      // The assembler must actually depend on its input. Changing one pooled
      // constant must break the driver's byte-for-byte equality check.
      const changed = assembly.toString().replace('"compiler.input"', '"compiler.changed"');
      assert.notEqual(changed, assembly.toString());
      verifyApplicationOutput(child(artifact, file(ctx.cwd, 'changed', changed)), '\n\n\n\nfalse\n',
        'changed assembly');
      result.assemblySha256 = hash(assembly);
    }
    const compilerInput = join(ctx.project, 'compiler/ooxc.oox');
    const full = child(ctx.compilerArtifact, compilerInput);
    const fullCompiler = allowInstructionRefusal ? checkCompilerProbe(full, expected, harnessName, 'instruction')
      : verifyApplicationOutput(full, expected, harnessName);
    if (limit) {
      result.compiledChild = compiledChild(ctx, child, compilerInput, expected, harnessName, limit, artifact);
    }
    return { ...result, sourceSha256: hash(sourceBytes), childArtifactSha256: hash(bytes), fullCompiler };
  });
}

// A refusal can document a second probe only. It cannot replace a successful
// run or the positive evidence for any application.
export function checkApplicationEvidence(entry, verification, provider) {
  assert.equal(verification?.kind, 'fixture', 'missing positive fixture');
  assert.ok(verification.fixtureLabel, 'missing fixture label');
  assert.match(verification.outputSha256, /^[0-9a-f]{64}$/);
  if (provider) assert.equal(verification.providerGrantRefused, true, 'missing provider denial');
  if (!compilerProbes.has(entry)) return;
  const full = verification.fullCompiler;
  assert.ok(full, 'missing full compiler probe');
  const { limit, allowInstructionRefusal } = compilerProbes.get(entry);
  if (full.kind === 'fixture') {
    assert.equal(full.outputSha256, verification.outputSha256, 'full compiler output differs');
  } else {
    assert.equal(full.kind, 'resource-refusal');
    assert.ok(allowInstructionRefusal, 'full compiler must execute in the interpreter');
    assert.equal(full.diagnostic, 'native-error: instruction budget exceeded');
    assert.equal(full.diagnosticSha256, hash(full.diagnostic + '\n'));
  }
  if (limit) {
    const compiled = verification.compiledChild;
    assert.equal(compiled?.kind, 'fixture', 'missing compiled child output');
    assert.equal(compiled.outputSha256, verification.outputSha256, 'compiled child output differs');
    assert.equal(compiled.instructionLimit, limit);
    assert.match(compiled.moduleSha256, /^[0-9a-f]{64}$/);
    assert.match(compiled.cSha256, /^[0-9a-f]{64}$/);
    assert.equal(compiled.refusedWrongArtifact, true);
    assert.equal(compiled.refusedExhaustedBudget, true);
  }
}

// Keep child process grants restricted to executables built during this
// audit. The directory grant exposes one file, even when the audited package
// has hundreds of sources.
function helloProject(ctx) {
  const project = join(ctx.cwd, 'project');
  mkdirSync(join(project, 'examples'), { recursive: true, mode: 0o700 });
  file(project, hello, read(join(ctx.project, hello)));
  return ['--source-directory', 'project', project];
}

const bytecodeMode = [...compiler, ...config('compiler.mode', 'bytecode'), ...config('compiler.input', hello)];
const helloOutput = ctx => Buffer.concat([read(helloArtifact(ctx)), Buffer.from('\n')]);
const captureRoles = ['lexical', 'discovery', 'debug'];
function capture(ctx, run) {
  const receipt = success(run([...compiler, ...config('collector.entry', hello), ...helloProject(ctx),
    ...captureRoles.flatMap(role => ['--output', 'compiler.capture.' + role, join(ctx.cwd, role)])]));
  const first = hash('oox-compiler-source-graph 1\n');
  const graph = hash([first, hello, hash(read(join(ctx.project, hello))), ''].join('\n'));
  const expected = { kind: 'oox-compiler-capture', formatVersion: 1, entry: hello, sourceGraphSha256: graph };
  for (const role of captureRoles) {
    const bytes = read(join(ctx.cwd, role));
    assert.ok(bytes.length > 0, role);
    expected[role + 'Bytes'] = bytes.length;
    expected[role + 'Sha256'] = hash(bytes);
  }
  assert.deepEqual(jsonLine(receipt), expected);
  return receipt;
}

function jsonLine(bytes) {
  assert.equal(bytes.indexOf(10), bytes.length - 1, 'expected one JSON line');
  return parseUniqueJson(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
}

register('oox-compiler-capture.oox', ctx => match('source graph and three captured files', capture(ctx, ctx.run)));
register('oox-compiler-body.oox', ctx => {
  const receipt = capture(ctx, args => ctx.invoke(ctx.built.get('oox-compiler-capture.oox').executable, args, ctx.cwd));
  file(ctx.cwd, 'receipt', receipt);
  const result = ctx.run([...bytecodeMode, ...config('compiler.capture.expected_sha256', hash(receipt)),
    ...['receipt', ...captureRoles].flatMap(role => ['--artifact', 'compiler.capture.' + role, join(ctx.cwd, role)])]);
  return verifyApplicationOutput(result, helloOutput(ctx), 'bytecode from digest-bound capture');
});
register('oox-compiler-pipeline.oox', ctx => {
  const result = ctx.run([...bytecodeMode, ...helloProject(ctx),
    '--execute', 'compiler.pipeline.capture', ctx.built.get('oox-compiler-capture.oox').executable,
    '--execute', 'compiler.pipeline.body', ctx.built.get('oox-compiler-body.oox').executable,
    '--process-directory', 'compiler.lowering.work', ctx.cwd,
    '--output', 'compiler.pipeline.entry', join(ctx.cwd, 'compiler-entry.txt'),
    '--output', 'compiler.pipeline.receipt', join(ctx.cwd, 'compiler-capture.json')]);
  return verifyApplicationOutput(result, helloOutput(ctx), 'two child stage bytecode');
});
for (const entry of ['oox-native.oox', 'oox-staged-compiler.oox']) {
  register(entry, ctx => verifyApplicationOutput(ctx.run([...bytecodeMode,
    ...(entry === 'oox-native.oox' ? grantHello(ctx) : helloProject(ctx))]), helloOutput(ctx), 'Hello World bytecode'));
}
for (const entry of ['runtime/native-driver.oox', 'runtime/native-staged-backend.oox']) {
  register(entry, ctx => {
    const args = [...compiler, ...config('native.input', 'hello'), ...source('hello', helloArtifact(ctx))];
    if (entry.endsWith('staged-backend.oox')) args.push(...config('native.expected_sha256', hash(read(helloArtifact(ctx)))));
    return verifyApplicationOutput(ctx.run(args), read(ctx.built.get(hello).c), 'exact Hello World C');
  });
}
exact('runtime/native-compiler-backend.oox', 'native compiler backend contract\n', grantHello);
exact('runtime/native-compiler-pipeline.oox', 'native compiler pipeline contract\n', ctx =>
  [...grantSetting, ...grantHello(ctx)]);
exact('runtime/native-pipeline-build.oox', 'native pipeline build contract\n', ctx =>
  [...grantSetting, ...grantHello(ctx)]);

const manifest = 'name "audit"\nexample "examples/hello.oox"\n';
const manifestGrant = ctx => source('package.manifest', file(ctx.cwd, 'package.manifest', manifest));
const manifestArgs = ctx => [...compiler, ...config('package.input', 'package.manifest'), ...manifestGrant(ctx)];
register('runtime/native-package-manifest-driver.oox', ctx => {
  const result = success(ctx.run(manifestArgs(ctx)));
  assert.deepEqual(jsonLine(result), {
    kind: 'native-package-admission', formatVersion: 1, valid: true, error: '',
    graph: { name: 'audit', main: '', version: '', active_profile: '', serve_harness: '', assets: [], harnesses: [],
      models: {}, settings: {}, profiles: [], secrets: {}, sources: [hello], coreSources: [], entrySources: [hello],
      sourceRoles: { [hello]: 'example' }, typecheckSets: [], linkedSources: [] },
  });
  return match('manifest graph', result);
});
register('runtime/native-package-sources-driver.oox', ctx => {
  const result = success(ctx.run([...manifestArgs(ctx), ...config('package.operation', 'admit'), ...grantHello(ctx)]));
  const bytes = read(join(ctx.project, hello));
  const inventory = { kind: 'native-package-source-inventory', formatVersion: 1, manifestSha256: hash(manifest),
    paths: [hello], totalBytes: bytes.length, sourceCount: 1, sourceBytes: { [hello]: bytes.length },
    sourceSha256: { [hello]: hash(bytes) } };
  assert.deepEqual(jsonLine(result), { kind: 'native-package-source-admission', formatVersion: 1, valid: true,
    error: '', inventory, inventorySha256: entryInventoryDigest(inventory) });
  return match('source hashes and inventory', result);
});
register('runtime/native-package-compiler.oox', ctx => {
  const artifact = read(helloArtifact(ctx));
  const references = new Map([[hello, { bytes: artifact.length, sha256: hash(artifact) }]]);
  const result = ctx.run([...compiler, ...config('package.expected_sha256', hash(manifest)),
    ...manifestGrant(ctx), ...helloProject(ctx),
    '--execute', 'package.pipeline', ctx.built.get('oox-compiler-pipeline.oox').executable,
    '--execute-directory', 'compiler.lowering.work', ctx.cwd,
    ...config('package.capture', ctx.built.get('oox-compiler-capture.oox').executable),
    ...config('package.body', ctx.built.get('oox-compiler-body.oox').executable), ...config('package.work', ctx.cwd)]);
  verifyNativePackageReceipts(result, { sources: [hello] }, references, hash(manifest));
  return match('package artifact and completion receipts', result.stdout);
});

for (const name of ['native-bootstrap-evidence', 'native-image-integrity',
  'native-image-manifest', 'native-package-sources']) {
  const needsConfig = ['native-bootstrap-evidence', 'native-image-manifest'].includes(name);
  fromHarness('runtime/' + name + '-policy-driver.oox', 'runtime-' + name, ctx =>
    [...compiler, ...grantHello(ctx), ...(needsConfig ? grantSetting : [])]);
}

register('runtime/native-bootstrap-process-driver.oox', ctx => {
  const path = join(ctx.cwd, 'stage.stdout');
  const result = success(ctx.run([...compiler, ...config('operation', 'stage'), ...config('stage.index', '10'),
    ...config('stage.name', 'execute:nested-import'), ...config('stage.generation', 'regenerated'),
    ...config('stage.profile', 'default'), '--output', 'stage.stdout', path,
    '--execute', 'stage.child', ctx.built.get('examples/nested-import-main.oox').executable,
    '--process-directory', 'stage.work', ctx.cwd]));
  const receipt = jsonLine(result);
  for (const field of ['elapsedNanoseconds', 'userMicroseconds', 'systemMicroseconds', 'peakResidentBytes']) {
    assert.ok(Number.isSafeInteger(receipt[field]) && receipt[field] >= 0, field);
    delete receipt[field];
  }
  assert.deepEqual(receipt, { exitCode: 0, signal: 0, timedOut: false });
  const bytes = read(path);
  assert.deepEqual(bytes, Buffer.from('nested import\n'));
  return match('bootstrap stage 10 and child resource receipt', bytes);
});

const platform = [...config('platform', process.platform), ...config('architecture', process.arch)];
for (const name of ['native-bootstrap-evidence', 'native-image-integrity', 'native-image-tool']) {
  register('runtime/' + name + '-driver.oox', ctx => {
    const directory = join(ctx.cwd, 'image');
    const entry = ctx.built.get('oox-native.oox');
    const sources = new Map(imageSources.map(path => [path, read(join(ctx.project, path))]));
    const inventory = writeCompilerImage(directory, { binary: read(entry.executable), cSource: read(entry.c),
      artifact: read(entry.bytecode), sources, report: ctx.report });
    const path = join(directory, 'manifest.json');
    const args = [...compiler, ...platform, ...source('manifest.json', path), ...config('expected', hash(read(path))),
      ...inventory.files.flatMap(({ path }) =>
        [path === 'share/bootstrap-verification.json' ? '--source' : '--asset', path, join(directory, path)])];
    const inspect = name === 'native-image-tool';
    const expected = inspect ? 'native bootstrap seed image verified\n'
      : name === 'native-image-integrity' ? '\n' : 'native image snapshots verified\n';
    const operation = inspect ? config('operation', 'inspect-bootstrap-seed-image') : config('manifest', 'manifest.json');
    return verifyApplicationOutput(ctx.run([...args, ...operation]), expected, 'nine image snapshots');
  });
}
register('runtime/staged-image-tool-driver.oox', ctx => {
  const { bootstrapEvidence, receiptSha256, compilerInventorySha256 } = ctx.pipeline;
  return verifyApplicationOutput(ctx.run([...compiler, ...platform, ...config('operation', 'verify-evidence'),
    ...config('receipt', receiptSha256), ...config('inventory', compilerInventorySha256),
    ...source('manifest', file(ctx.cwd, 'evidence', bootstrapEvidence))]), '\n', 'pinned staged compiler evidence');
});
