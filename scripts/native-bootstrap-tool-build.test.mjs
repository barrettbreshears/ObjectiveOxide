import assert from 'node:assert/strict';
import fs, { chmodSync, linkSync, mkdirSync, mkdtempSync, realpathSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { spawnSync } from 'node:child_process';
import { buildBootstrapTool } from './native-bootstrap-tool-build.mjs';

function setup(t, change = () => {}) {
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-tool-build-unit-'));
  t.after(() => rmSync(scratch, { recursive: true, force: true }));
  let calls = 0, captured;
  const options = { compiler: '/trusted/image/bin/oox-native', input: 'tool.oox',
    sources: [{ logical: 'tool.oox', snapshot: join(scratch, 'tool with spaces.oox') }],
    reference: Buffer.from('C source\n'), scratch, platform: 'darwin', label: 'tool',
    run(command, args) {
      calls++; captured = { command, args };
      const source = args[args.indexOf('build.source') + 1];
      const work = args[args.indexOf('build.work') + 1], executable = join(work, 'program');
      writeFileSync(source, 'C source'); writeFileSync(executable, 'executable', { mode: 0o700 });
      return change({ source, executable, work }) ?? Buffer.from('native compiler build complete\n');
    } };
  return { options, calls: () => calls, captured: () => captured };
}

test('native tool setup calls only the trusted compiler with fixed build grants and exact C comparison', t => {
  const fixture = setup(t);
  const executable = buildBootstrapTool(fixture.options);
  assert.equal(fixture.calls(), 1);
  const { command, args } = fixture.captured();
  assert.equal(command, fixture.options.compiler);
  assert.ok(executable.endsWith('/program'));
  assert.deepEqual(args.slice(0, 11), ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'build',
    '--config', 'compiler.input', 'tool.oox', '--config', 'build.platform', 'darwin']);
  assert.ok(args.includes('--execute-directory')); assert.ok(args.includes('/usr/bin/cc'));
  assert.ok(!args.includes('-O2')); assert.ok(!args.includes('-std=c11'));
  assert.ok(args.includes(fixture.options.sources[0].snapshot));
});

test('Linux native tool setup grants the canonical compiler without constructing C flags', t => {
  const fixture = setup(t);
  fixture.options.platform = 'linux';
  buildBootstrapTool(fixture.options);
  const { args } = fixture.captured();
  assert.equal(args[args.indexOf('build.compiler') + 1], realpathSync('/usr/bin/cc'));
  assert.ok(!args.includes('-B/usr/bin/'));
  assert.ok(!args.includes('-O2'));
  assert.equal(fixture.calls(), 1);
});

for (const [name, change, diagnostic] of [
  ['old compiler acknowledgement', () => Buffer.from('compiler-error\nunsupported native compiler mode\n'), /must support native compiler build/],
  ['contaminated acknowledgement', () => Buffer.from('native compiler build complete\nextra'), /must support native compiler build/],
  ['changed C', ({ source }) => writeFileSync(source, 'X source'), /C differs/],
  ['wrong-size C', ({ source }) => writeFileSync(source, 'short'), /invalid native bootstrap tool C snapshot/],
  ['empty C', ({ source }) => writeFileSync(source, ''), /invalid native bootstrap tool C snapshot/],
  ['directory C', ({ source }) => { rmSync(source); mkdirSync(source); }, /invalid native bootstrap tool C snapshot/],
  ['symlink C', ({ source, work }) => { const target = join(work, 'other.c'); writeFileSync(target, 'C source'); rmSync(source); symlinkSync(target, source); }, /invalid native bootstrap tool C snapshot/],
  ['hard-linked C', ({ source, work }) => linkSync(source, join(work, 'other.c')), /invalid native bootstrap tool C snapshot/],
  ['set-id C', ({ source }) => chmodSync(source, 0o4600), /invalid native bootstrap tool C snapshot/],
  ['missing C', ({ source }) => rmSync(source), /ENOENT/],
  ['missing executable', ({ executable }) => rmSync(executable), /ENOENT/],
  ['empty executable', ({ executable }) => writeFileSync(executable, ''), /invalid native bootstrap tool executable/],
  ['non-executable mode', ({ executable }) => chmodSync(executable, 0o600), /invalid native bootstrap tool executable/],
  ['set-id mode', ({ executable }) => chmodSync(executable, 0o4700), /invalid native bootstrap tool executable/],
  ['oversized executable', ({ executable }) => writeFileSync(executable, Buffer.alloc(8 * 1024 * 1024 + 1)), /invalid native bootstrap tool executable/],
  ['symlink executable', ({ executable, source }) => { rmSync(executable); symlinkSync(source, executable); }, /invalid native bootstrap tool executable/],
  ['directory executable', ({ executable }) => { rmSync(executable); mkdirSync(executable); }, /invalid native bootstrap tool executable/],
  ['hard-linked executable', ({ executable, work }) => linkSync(executable, join(work, 'other-program')), /invalid native bootstrap tool executable/],
]) {
  test(`native tool setup rejects ${name} without a host build fallback`, t => {
    const fixture = setup(t, change);
    assert.throws(() => buildBootstrapTool(fixture.options), diagnostic);
    assert.equal(fixture.calls(), 1);
  });
}

test('native tool setup rejects a FIFO C snapshot before any blocking read', { timeout: 5000 }, t => {
  const fixture = setup(t);
  // Isolate the synchronous read so a regression cannot hang the test runner.
  const code = `import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { buildBootstrapTool } from ${JSON.stringify(new URL('./native-bootstrap-tool-build.mjs', import.meta.url).href)};
const options = ${JSON.stringify({ ...fixture.options, reference: undefined })};
options.reference = Buffer.from('C source\\n');
let calls = 0;
options.run = (_command, args) => {
 calls++;
 const source = args[args.indexOf('build.source') + 1];
 const result = spawnSync('/usr/bin/mkfifo', [source], { timeout: 1000 });
 assert.ifError(result.error); assert.equal(result.status, 0);
 return Buffer.from('native compiler build complete\\n');
};
assert.throws(() => buildBootstrapTool(options), /invalid native bootstrap tool C snapshot/);
assert.equal(calls, 1);`;
  const result = spawnSync(process.execPath, ['--input-type=module', '-e', code], { timeout: 2000, encoding: 'utf8' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});

test('native tool setup rejects unsafe labels and unknown platform before compiler execution', t => {
  const fixture = setup(t);
  assert.throws(() => buildBootstrapTool({ ...fixture.options, label: '../tool' }), /invalid native bootstrap tool label/);
  assert.throws(() => buildBootstrapTool({ ...fixture.options, platform: 'unknown' }), /unsupported native bootstrap tool platform/);
  assert.equal(fixture.calls(), 0);
});

for (const kind of ['regular file', 'symlink', 'FIFO']) {
  test(`native tool setup rejects ${kind} replacement between preflight and open`, t => {
    const fixture = setup(t);
    const originalOpen = fs.openSync, originalClose = fs.closeSync;
    let replaced = false, descriptor, closed = false;
    t.mock.method(fs, 'openSync', (path, flags, ...args) => {
      if (!replaced && typeof flags === 'number' && (flags & fs.constants.O_NOFOLLOW)) {
        replaced = true;
        const saved = `${path}.saved`;
        renameSync(path, saved);
        if (kind === 'regular file') writeFileSync(path, 'C source');
        if (kind === 'symlink') symlinkSync(saved, path);
        if (kind === 'FIFO') {
          const result = spawnSync('/usr/bin/mkfifo', [path], { timeout: 1000 });
          assert.ifError(result.error); assert.equal(result.status, 0);
        }
        descriptor = originalOpen(path, flags, ...args);
        return descriptor;
      }
      return originalOpen(path, flags, ...args);
    });
    t.mock.method(fs, 'closeSync', fd => { if (fd === descriptor) closed = true; return originalClose(fd); });
    assert.throws(() => buildBootstrapTool(fixture.options), kind === 'symlink' ? /ELOOP/ : /changed before read/);
    assert.equal(replaced, true);
    if (descriptor !== undefined) assert.equal(closed, true);
    assert.equal(fixture.calls(), 1);
  });
}

for (const kind of ['path replacement', 'growth', 'truncation', 'read error']) {
  test(`native tool setup rejects ${kind} during bounded C read and closes its descriptor`, t => {
    let source;
    const fixture = setup(t, value => { source = value.source; });
    const originalRead = fs.readSync, originalClose = fs.closeSync;
    let changed = false, descriptor, closed = false;
    t.mock.method(fs, 'readSync', (fd, bytes, offset, length, position) => {
      descriptor = fd;
      assert.ok(length <= fixture.options.reference.length);
      if (!changed) {
        changed = true;
        if (kind === 'path replacement') { renameSync(source, `${source}.saved`); writeFileSync(source, 'C source'); }
        if (kind === 'growth') fs.appendFileSync(source, 'extra');
        if (kind === 'truncation') fs.truncateSync(source, 1);
        if (kind === 'read error') throw new Error('injected read failure');
      }
      return originalRead(fd, bytes, offset, length, position);
    });
    t.mock.method(fs, 'closeSync', fd => { if (fd === descriptor) closed = true; return originalClose(fd); });
    assert.throws(() => buildBootstrapTool(fixture.options), kind === 'read error' ? /injected read failure/ : /changed during read/);
    assert.equal(changed, true);
    assert.equal(closed, true);
    assert.equal(fixture.calls(), 1);
  });
}

test('native tool setup completes bounded partial reads and closes the descriptor on success', t => {
  const fixture = setup(t);
  const originalRead = fs.readSync, originalClose = fs.closeSync;
  let reads = 0, descriptor, closed = false;
  t.mock.method(fs, 'readSync', (fd, bytes, offset, length, position) => {
    reads++; descriptor = fd;
    return originalRead(fd, bytes, offset, Math.min(length, 2), position);
  });
  t.mock.method(fs, 'closeSync', fd => { if (fd === descriptor) closed = true; return originalClose(fd); });
  buildBootstrapTool(fixture.options);
  assert.equal(reads, 5);
  assert.equal(closed, true);
});
