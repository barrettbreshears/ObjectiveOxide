import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const driver = fileURLToPath(new URL('./native-entry-cost-diagnostic.mjs', import.meta.url));
const base = [driver, '--local-build', 'absent-build', '0'.repeat(64), 'one.oox'];

for (const [name, args, diagnostic] of [
  ['missing target', ['--also-entry'], /missing or duplicate additional entry/],
  ['flag as target', ['--also-entry', '--retain-failure'], /missing or duplicate additional entry/],
  ['repeated target', ['--also-entry', 'one.oox'], /missing or duplicate additional entry/],
  ['candidate entry', ['--also-entry', 'two.oox', '--entry-source', 'other.oox', 'abc'], /require a single target/],
  ['candidate compiler', ['--compiler-source', 'other.oox', 'abc', '--also-entry', 'two.oox'], /require a single target/],
]) {
  test('batch diagnostics reject ' + name + ' before loading a build', () => {
    const result = spawnSync(process.execPath, [...base, ...args], { encoding: 'utf8' });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, diagnostic);
  });
}
