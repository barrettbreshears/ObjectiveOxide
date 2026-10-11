import assert from 'node:assert/strict';
import { copyFileSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, readlinkSync, renameSync, rmSync, statSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

function setup(t) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-verifier-install-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  mkdirSync(join(root, 'scripts'));
  const script = join(root, 'scripts/build-native-image-verifier.sh');
  copyFileSync(new URL('./build-native-image-verifier.sh', import.meta.url), script);
  writeFileSync(join(root, 'scripts/native-image-verifier-launcher.sh'), '#!/bin/sh\nexit 0\n');
  const image = join(root, 'trusted image');
  mkdirSync(join(image, 'bin'), { recursive: true });
  const marker = join(root, 'compiler-executed');
  writeFileSync(join(image, 'bin/oox'), `#!/bin/sh\n: > '${marker}'\n/bin/mkdir -p "$3"\nprintf 'program' > "$3/program"\nchmod 700 "$3/program"\n`, { mode: 0o700 });
  const destination = join(root, 'new verifier');
  const invoke = (target = destination) => spawnSync('/bin/sh', [script, image, target], {
    cwd: root, env: { PATH: '/usr/bin:/bin' }, encoding: 'utf8', timeout: 10000,
  });
  return { root, script, image, destination, marker, invoke };
}

test('verifier builder refuses a symlinked trusted compiler before execution', t => {
  const { root, image, marker, destination, invoke } = setup(t);
  const target = join(root, 'compiler');
  copyFileSync(join(image, 'bin/oox'), target);
  rmSync(join(image, 'bin/oox')); symlinkSync(target, join(image, 'bin/oox'));
  const result = invoke();
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.equal(existsSync(marker), false);
  assert.equal(existsSync(destination), false);
  assert.equal(result.stdout, '');
});

for (const kind of ['image', 'bin']) {
  test(`verifier builder refuses symlinked ${kind} directory before compiler execution`, t => {
    const { image, marker, destination, invoke } = setup(t);
    const path = kind === 'image' ? image : join(image, 'bin');
    renameSync(path, `${path}.saved`); symlinkSync(`${path}.saved`, path);
    const result = invoke();
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /compiler directory is invalid/);
    assert.equal(existsSync(marker), false);
    assert.equal(existsSync(destination), false);
  });
}

for (const kind of ['missing program', 'empty program', 'nonexecutable program', 'symlink program', 'symlink directory', 'existing wrapper']) {
  test(`verifier builder refuses ${kind} before installing its wrapper`, t => {
    const { root, image, destination, invoke } = setup(t);
    const foreign = join(root, 'foreign'); mkdirSync(foreign);
    const preserved = join(foreign, 'program'); writeFileSync(preserved, 'foreign program', { mode: 0o700 });
    writeFileSync(join(foreign, 'oox-image-verify'), 'foreign wrapper', { mode: 0o700 });
    let action = '/bin/mkdir "$3"\n';
    if (kind === 'symlink directory') action = `/bin/ln -s '${foreign}' "$3"\n`;
    else if (kind === 'symlink program') action += `/bin/ln -s '${preserved}' "$3/program"\n`;
    else if (kind !== 'missing program') {
      action += `${kind === 'empty program' ? ':' : "printf program"} > "$3/program"\n`;
      if (kind !== 'nonexecutable program') action += 'chmod 700 "$3/program"\n';
    }
    if (kind === 'existing wrapper') action += 'printf original > "$3/oox-image-verify"\n';
    writeFileSync(join(image, 'bin/oox'), `#!/bin/sh\n${action}`, { mode: 0o700 });
    const result = invoke();
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /invalid directory or executable|wrapper destination must not already exist/);
    assert.equal(readFileSync(preserved, 'utf8'), 'foreign program');
    assert.equal(readFileSync(join(foreign, 'oox-image-verify'), 'utf8'), 'foreign wrapper');
    if (kind === 'existing wrapper') assert.equal(readFileSync(join(destination, 'oox-image-verify'), 'utf8'), 'original');
    else if (kind !== 'symlink directory') assert.equal(existsSync(join(destination, 'oox-image-verify')), false);
  });
}

for (const kind of ['directory', 'file', 'directory symlink', 'dangling symlink']) {
  test(`verifier builder rejects existing ${kind} before invoking compiler`, t => {
    const { root, destination, marker, invoke } = setup(t);
    if (kind === 'directory') mkdirSync(destination);
    if (kind === 'file') writeFileSync(destination, 'existing destination');
    if (kind === 'directory symlink') {
      const directory = join(root, 'existing directory');
      mkdirSync(directory);
      symlinkSync(directory, destination);
    }
    if (kind === 'dangling symlink') symlinkSync(join(root, 'absent'), destination);
    const original = lstatSync(destination);
    const link = original.isSymbolicLink() ? readlinkSync(destination) : null;
    const files = kind.includes('directory') ? ['program', 'oox-image-verify'].map(name => join(destination, name)) : [];
    const snapshots = files.map(path => {
      writeFileSync(path, 'trusted bytes', { mode: 0o700 });
      return { path, bytes: readFileSync(path), stat: statSync(path) };
    });
    const result = invoke();
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /destination must not already exist/);
    assert.equal(existsSync(marker), false);
    assert.equal(lstatSync(destination).ino, original.ino);
    assert.equal(lstatSync(destination).mode, original.mode);
    if (link !== null) assert.equal(readlinkSync(destination), link);
    for (const snapshot of snapshots) {
      assert.deepEqual(readFileSync(snapshot.path), snapshot.bytes);
      assert.equal(statSync(snapshot.path).ino, snapshot.stat.ino);
      assert.equal(statSync(snapshot.path).mode, snapshot.stat.mode);
    }
    if (kind === 'file') assert.equal(readFileSync(destination, 'utf8'), 'existing destination');
  });
}

for (const relative of [false, true]) {
  test(`verifier builder accepts a new ${relative ? 'relative' : 'absolute'} destination with spaces`, t => {
    const { destination, marker, invoke } = setup(t);
    const result = invoke(relative ? 'new verifier' : destination);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    assert.equal(existsSync(marker), true);
    assert.equal(readFileSync(join(destination, 'program'), 'utf8'), 'program');
    assert.equal(readFileSync(join(destination, 'oox-image-verify'), 'utf8'), '#!/bin/sh\nexit 0\n');
    assert.equal(statSync(join(destination, 'oox-image-verify')).mode & 0o777, 0o700);
    assert.equal(statSync(join(destination, 'oox-image-verify')).nlink, 1);
    assert.deepEqual(readdirSync(destination).sort(), ['oox-image-verify', 'program']);
  });
}

for (const kind of ['file', 'symlink', 'directory', 'directory symlink']) {
  test(`atomic wrapper publication preserves a racing ${kind}`, t => {
    const { root, script, destination, invoke } = setup(t);
    const foreign = join(root, 'foreign wrapper');
    if (kind.includes('directory')) mkdirSync(foreign);
    else writeFileSync(foreign, 'foreign bytes', { mode: 0o600 });
    const entry = '"$destination/oox-image-verify"';
    const hook = kind.includes('symlink') ? `/bin/ln -s '${foreign}' ${entry}`
      : kind === 'directory' ? `/bin/mkdir ${entry}` : `printf original > ${entry}`;
    const publication = 'ln "$stage/oox-image-verify" "$destination/"';
    const source = readFileSync(script, 'utf8');
    assert.ok(source.includes(publication));
    writeFileSync(script, source.replace(publication, `${hook}\n${publication}`));
    const result = invoke();
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /wrapper publication refused/);
    assert.deepEqual(readdirSync(destination).sort(), ['oox-image-verify', 'program']);
    if (kind.includes('symlink')) assert.equal(readlinkSync(join(destination, 'oox-image-verify')), foreign);
    if (kind.includes('directory')) {
      assert.deepEqual(readdirSync(foreign), []);
      assert.deepEqual(readdirSync(join(destination, 'oox-image-verify')), []);
    } else {
      assert.equal(readFileSync(foreign, 'utf8'), 'foreign bytes');
      assert.equal(statSync(foreign).mode & 0o777, 0o600);
      if (kind === 'file') assert.equal(readFileSync(join(destination, 'oox-image-verify'), 'utf8'), 'original');
    }
  });
}
