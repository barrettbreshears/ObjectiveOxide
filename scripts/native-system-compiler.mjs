import assert from 'node:assert/strict';
import { lstatSync, realpathSync } from 'node:fs';

function systemExecutable(alias, label, platform, { canonicalize = realpathSync, inspect = lstatSync } = {}) {
  assert.ok(platform === 'darwin' || platform === 'linux', `unsupported native ${label} platform`);
  if (platform === 'darwin') return alias;
  const executable = canonicalize(alias);
  assert.equal(typeof executable, 'string', `invalid resolved ${label} path`);
  assert.match(executable, /^\/usr\/bin\/[A-Za-z0-9_.+-]+$/, `invalid resolved ${label} path`);
  assert.ok(!executable.endsWith('/.') && !executable.endsWith('/..'), `invalid resolved ${label} name`);
  const stat = inspect(executable);
  assert.ok(stat.isFile() && !stat.isSymbolicLink() && (stat.mode & 0o111)
    && !(stat.mode & 0o6000), `resolved ${label} must be a regular non-set-id executable`);
  return executable;
}

export function systemCompiler(platform = process.platform, filesystem) {
  return systemExecutable('/usr/bin/cc', 'compiler', platform, filesystem);
}

export function systemStrip(platform = process.platform, filesystem) {
  return systemExecutable('/usr/bin/strip', 'strip', platform, filesystem);
}
