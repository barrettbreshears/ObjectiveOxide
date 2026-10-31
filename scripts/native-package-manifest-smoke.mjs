import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { systemCompiler } from './native-system-compiler.mjs';

assert.equal(process.argv.length, 3, 'usage: native-package-manifest-smoke.mjs <trusted-native-image>');
const image = resolve(process.argv[2]);
const manifest = verifyCompilerImage(image);
const root = fileURLToPath(new URL('..', import.meta.url));
const scratch = mkdtempSync(join(tmpdir(), 'oxide-package-admission-'));
let cases = 0;
function run(command, args, env = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env, timeout: 170000, maxBuffer: 2 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}
const valid = `name "site"
version "1.0"
main "src/main.oox"
source "stdlib/core.oox"
compiler "compiler/build.oox"
source "examples/demo.oox"
application "src/main.oox"
harness "harnesses/core.ooxh"
serve_harness "harnesses/serve.ooxh"
asset "media/site.css"
asset "migrations/001.sql"
typecheck_set "linked/shared.oox" "linked/main.oox"
model "text" "ollama://example"
set "port" "3000"
secret "token" "SITE_TOKEN"
profile "local"
set "port" "4000"
secret "token" "LOCAL_TOKEN"
profile "production"
set "port" "5000"
active_profile "production"
`;
try {
  const driver = join(root, 'runtime/native-package-manifest-driver.oox');
  const c = run(join(image, manifest.commandEntrypoint), ['compile', driver, '--resource-profile', 'compiler',
    '--source', 'native-package-manifest.oox', join(root, 'runtime/native-package-manifest.oox'),
    '--source', 'json-syntax-parser.oox', join(root, 'runtime/json-syntax-parser.oox'),
    '--source', 'json-string-codec.oox', join(root, 'runtime/json-string-codec.oox'),
    '--source', 'source-path.oox', join(root, 'runtime/source-path.oox')]);
  const source = join(scratch, 'parser.c'); writeFileSync(source, c);
  const policySource = join(scratch, 'policy.c');
  writeFileSync(policySource, run(join(image, manifest.commandEntrypoint), ['compile',
    join(root, 'runtime/native-package-manifest-policy-driver.oox'), '--resource-profile', 'compiler',
    '--source', 'native-package-manifest.oox', join(root, 'runtime/native-package-manifest.oox'),
    '--source', 'source-path.oox', join(root, 'runtime/source-path.oox')]));
  const input = join(scratch, 'manifest'), again = join(scratch, 'again');
  for (const sanitized of [false, true]) {
    const diagnosticEnv = sanitized ? { ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' } : {};
    const binary = join(scratch, sanitized ? 'sanitized' : 'optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), source, '-o', binary]);
    const policy = join(scratch, sanitized ? 'policy-sanitized' : 'policy-optimized');
    run(systemCompiler(), ['-std=c11', ...(sanitized ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']),
      ...(process.platform === 'linux' ? ['-B/usr/bin/'] : []), policySource, '-o', policy]);
    assert.equal(run(policy, ['--resource-profile', 'compiler'], diagnosticEnv).toString(),
      'native package admission policy checks passed\n'); cases++;
    function parse(text, next = null) {
      writeFileSync(input, text);
      if (next !== null) writeFileSync(again, next);
      return run(binary, ['--resource-profile', 'compiler', '--config', 'package.input', 'package.input',
        '--source', 'package.input', input, ...(next === null ? [] : ['--source', 'package.again', again])],
      diagnosticEnv)
        .toString().trim().split('\n').map(line => JSON.parse(line));
    }
    const result = parse(valid)[0];
    assert.equal(result.valid, true, result.error);
    assert.equal(result.formatVersion, 1);
    assert.equal(result.kind, 'native-package-admission');
    const graph = result.graph;
    assert.equal(graph.main, 'src/main.oox');
    assert.deepEqual(graph.sources, ['stdlib/core.oox', 'compiler/build.oox', 'examples/demo.oox', 'src/main.oox']);
    assert.deepEqual(graph.sourceRoles, { 'stdlib/core.oox': 'library', 'compiler/build.oox': 'compiler', 'examples/demo.oox': 'example', 'src/main.oox': 'application' });
    assert.deepEqual(graph.coreSources, ['stdlib/core.oox', 'compiler/build.oox']);
    assert.deepEqual(graph.entrySources, ['examples/demo.oox', 'src/main.oox']);
    assert.deepEqual(graph.typecheckSets, [['linked/shared.oox', 'linked/main.oox']]);
    assert.deepEqual(graph.linkedSources, ['linked/shared.oox', 'linked/main.oox']);
    assert.deepEqual(graph.assets, ['media/site.css', 'migrations/001.sql']);
    assert.deepEqual(graph.harnesses, ['harnesses/core.ooxh']);
    assert.equal(graph.serve_harness, 'harnesses/serve.ooxh');
    assert.deepEqual(graph.settings, { port: '3000' });
    assert.deepEqual(graph.secrets, { token: 'SITE_TOKEN' });
    assert.deepEqual(graph.models, { text: 'ollama://example' });
    assert.equal(graph.active_profile, 'production');
    assert.deepEqual(graph.profiles, [
      { name: 'local', settings: { port: '4000' }, secrets: { token: 'LOCAL_TOKEN' } },
      { name: 'production', settings: { port: '5000' }, secrets: {} },
    ]); cases++;
    const repository = parse(readFileSync(join(root, 'oox.pkg'), 'utf8'))[0];
    assert.equal(repository.valid, true, repository.error);
    assert.equal(repository.graph.name, 'objective-oxide');
    assert.ok(repository.graph.sources.includes('compiler/ooxc.oox'));
    assert.ok(repository.graph.sources.length >= 173); cases++;
    for (const directive of ['name', 'version']) {
      const unsafe = ['', '.', '..', 'trailing.', ' leading', 'trailing ',
        ...Array.from('/\\:<>"|?*', ch => `a${ch}b`),
        ...Array.from({ length: 32 }, (_, cp) => `a${String.fromCodePoint(cp)}b`),
        ...Array.from({ length: 33 }, (_, index) => `a${String.fromCodePoint(127 + index)}b`),
        ...[0xa0, 0x1680, 0x2000, 0x202f, 0x205f, 0x3000].flatMap(cp =>
          [`${String.fromCodePoint(cp)}site`, `site${String.fromCodePoint(cp)}`]),
        'a\u2028b', 'a\u2029b'];
      for (const label of unsafe) {
        // A quote inside a bare token reaches label validation without escaping.
        const token = label.includes('"') ? label : `"${label}"`;
        const rejected = parse(`${directive} ${token}`)[0];
        assert.equal(rejected.valid, false, JSON.stringify({ directive, label }));
        assert.deepEqual(Object.keys(rejected).sort(), ['error', 'formatVersion', 'kind', 'valid']);
        cases++;
      }
      const duplicate = parse(`${directive} "safe"\n${directive} "safe"`)[0];
      assert.equal(duplicate.valid, false);
      assert.match(duplicate.error, /duplicate declaration: metadata/); cases++;
      for (const label of ['site', '.hidden', 'a..b', 'site name', '1.2.3+build.4', 'caf\u00e9', 'a\u00a0b']) {
        const accepted = parse(`${directive} "${label}"`)[0];
        assert.equal(accepted.valid, true, accepted.error);
        assert.equal(accepted.graph[directive], label);
        cases++;
      }
      const recovered = parse(`${directive} "../unsafe"`, `${directive} "safe"`);
      assert.equal(recovered[0].valid, false);
      assert.equal(recovered[1].valid, true);
      assert.equal(recovered[1].graph[directive], 'safe'); cases++;
    }
    for (const directive of ['source', 'library', 'compiler', 'application', 'example',
      'main', 'harness', 'serve_harness', 'asset', 'typecheck_set']) {
      const extension = ['harness', 'serve_harness'].includes(directive) ? '.ooxh' : '.oox';
      const prefix = directive === 'asset' ? 'media' : 'src';
      const declaration = path => `${directive === 'main' ? 'application "src/main.oox"\n' : ''}${directive} "${path}"`;
      for (const component of ['bad.', 'bad ', ' bad', 'a?b', 'a*b', 'a|b', 'a<b', 'a>b',
        'a\u0080b', 'a\u009fb', 'a\u2028b', 'a\u2029b', '\u00a0bad', 'bad\u3000']) {
        const path = `${prefix}/${component}/entry${extension}`;
        const results = parse(declaration(path), valid);
        assert.equal(results[0].valid, false, JSON.stringify({ directive, path }));
        assert.match(results[0].error, /unsafe package path component/);
        assert.deepEqual(Object.keys(results[0]).sort(), ['error', 'formatVersion', 'kind', 'valid']);
        assert.deepEqual(results[1], result); cases++;
      }
      const path = `${prefix}/.hidden/caf\u00e9 site${extension}`;
      const accepted = parse(directive === 'main' ? `application "${path}"\nmain "${path}"` : declaration(path))[0];
      assert.equal(accepted.valid, true, accepted.error);
      const graph = accepted.graph;
      const actual = directive === 'main' || directive === 'serve_harness' ? graph[directive]
        : directive === 'harness' ? graph.harnesses[0]
          : directive === 'asset' ? graph.assets[0]
            : directive === 'typecheck_set' ? graph.typecheckSets[0][0] : graph.sources[0];
      assert.equal(actual, path); cases++;
    }
    for (const path of ['media/site.', 'media/site ', 'media/ site', 'media/site?', 'media/site\u0080']) {
      const rejected = parse(`asset "${path}"`)[0];
      assert.equal(rejected.valid, false);
      assert.match(rejected.error, /unsafe package path component/); cases++;
    }
    for (const [text, error] of [
      ['source "a.oox"\nexample "a.oox"', /duplicate declaration: source/],
      ['source "a.txt"', /invalid path extension/],
      ['main "a.oox"', /main is not a declared source/],
      ['harness "a.ooxh"\nharness "a.ooxh"', /duplicate declaration: harness/],
      ['harness "a.oox"', /invalid path extension/],
      ['serve_harness "a.oox"', /invalid path extension/],
      ['asset "media/x"\nasset "media/x"', /duplicate declaration: asset/],
      ['asset "elsewhere/x"', /asset must be under media/],
      ['asset "media/../x"', /unsafe asset path/],
      ['asset "migrations/../x.sql"', /unsafe asset path/],
      ['asset "migrations//x.sql"', /unsafe asset path/],
      ['asset "migrations/x.txt"', /invalid path extension/],
      ['asset "migrations-other/x.sql"', /asset must be under media/],
      ['asset "migrations/x.sql"\nasset "migrations/x.sql"', /duplicate declaration: asset/],
      ['source "/a.oox"', /unsafe source path/],
      ['source "a//b.oox"', /unsafe source path/],
      ['source "../a.oox"', /unsafe source path/],
      ['source "a\\b.oox"', /unsafe source path/],
      ['source "a:\\b.oox"', /unsafe source path/],
      ['profile "local"\nprofile "local"', /duplicate declaration: profile/],
      ['active_profile "absent"', /unknown active profile/],
      ['model "a" "x"\nmodel "a" "y"', /duplicate declaration: model/],
      ['set "a" "x"\nset "a" "y"', /duplicate declaration: configuration/],
      ['secret "a" "X"\nsecret "a" "Y"', /duplicate declaration: configuration/],
      ['set "a" "x"\nsecret "a" "X"', /duplicate declaration: configuration/],
      ['profile "local"\nsecret "a" "X"\nset "a" "x"', /duplicate declaration: configuration/],
      ['typecheck_set "a.oox" "a.oox"', /duplicate linked source/],
      ['typecheck_set "a.txt"', /invalid path extension/],
      ['typecheck_set', /requires source paths/],
      ['name "a"\nname "b"', /duplicate declaration: metadata/],
      ['name "unterminated', /unterminated manifest quote/],
      ['name "a"trailing', /requires whitespace/],
      ['unknown "a"', /unknown manifest directive/],
      ['source "a.oox" extra', /invalid directive arity/],
      ['set "a"', /invalid configuration directive arity/],
      ['profile ""', /empty declaration key/],
      ['set "a\tbad" "x"', /control character/],
      ['name ' + 'x'.repeat(4097), /manifest token budget/],
      ['#' + 'x'.repeat(262144), /manifest character budget/],
      [Array.from({ length: 4097 }, (_, index) => `harness "h${index}.ooxh"`).join('\n'), /manifest directive budget/],
      [Array.from({ length: 33 }, (_, index) => `profile "p${index}"`).join('\n'), /profile budget/],
      [Array.from({ length: 65 }, (_, index) => `typecheck_set "s${index}.oox"`).join('\n'), /linked set budget/],
    ]) {
      const rejected = parse(text)[0];
      assert.equal(rejected.valid, false, text.slice(0, 120));
      assert.match(rejected.error, error);
      assert.deepEqual(Object.keys(rejected).sort(), ['error', 'formatVersion', 'kind', 'valid']); cases++;
    }
    const recovery = parse('source "a.txt"', valid);
    assert.equal(recovery[0].valid, false);
    assert.deepEqual(recovery[1], result); cases++;
    const retained = parse(valid, 'source "a.txt"');
    assert.deepEqual(retained[0], result);
    assert.equal(retained[1].valid, false); cases++;
    const emptySetting = parse('# comment\nset "empty" ""\nprofile "local"\n')[0];
    assert.equal(emptySetting.valid, true, emptySetting.error);
    assert.equal(emptySetting.graph.settings.empty, '');
    assert.equal(emptySetting.graph.active_profile, 'local'); cases++;
    const maximum = parse(Array.from({ length: 4096 }, (_, index) => `harness "h${index}.ooxh"`).join('\n'))[0];
    assert.equal(maximum.valid, true, maximum.error);
    assert.equal(maximum.graph.harnesses.length, 4096); cases++;
    const containerBoundary = parse([
      ...Array.from({ length: 32 }, (_, index) => `profile "p${index}"`),
      ...Array.from({ length: 64 }, (_, index) => `typecheck_set "s${index}.oox"`),
    ].join('\n'))[0];
    assert.equal(containerBoundary.valid, true, containerBoundary.error);
    assert.equal(containerBoundary.graph.profiles.length, 32);
    assert.equal(containerBoundary.graph.typecheckSets.length, 64); cases++;
    const collisions = parse('set "ab" "first"\nset "ba" "second"\nsource "src/a b.oox"\nsource "src/\u03b1.oox"\nsource "src/\u03b2.oox"')[0];
    assert.equal(collisions.valid, true, collisions.error);
    assert.deepEqual(collisions.graph.settings, { ab: 'first', ba: 'second' });
    assert.deepEqual(collisions.graph.sources, ['src/a b.oox', 'src/\u03b1.oox', 'src/\u03b2.oox']); cases++;
    for (const [grants, diagnostic] of [
      [[], /filesystem capability requires grants/],
      [['--source', 'unrelated', input], /source file not granted/],
    ]) {
      const missing = spawnSync(binary, ['--resource-profile', 'compiler', '--config', 'package.input', 'package.input', ...grants],
        { cwd: scratch, env: diagnosticEnv, timeout: 170000, maxBuffer: 2 * 1024 * 1024 });
      assert.ifError(missing.error); assert.equal(missing.status, 1); assert.equal(missing.stdout.length, 0);
      assert.match(missing.stderr.toString(), diagnostic); cases++;
    }
  }
  console.log(JSON.stringify({ cases, normalAndSanitized: true, nativeCompiler: true,
    manifestAdmissionOnly: true, linkedTypecheckExecuted: false, defaultRustHostRemoved: false, productionAccepted: false }));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
