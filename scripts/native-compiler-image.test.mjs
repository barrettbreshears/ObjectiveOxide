import assert from 'node:assert/strict';
import fs from 'node:fs';
import { createHash } from 'node:crypto';
import { chmodSync, existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { syncBuiltinESMExports } from 'node:module';
import { join } from 'node:path';
import test from 'node:test';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { imageSources, verifyCompilerImage, writeCompilerImage } from './native-compiler-image.mjs';
import { archiveCompilerImage } from './archive-native-compiler-image.mjs';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
function publishFixtureFile(path, bytes, mode) {
  writeFileSync(path, bytes, { flag: 'wx', mode });
  chmodSync(path, mode);
}
// Synthetic payloads test image integrity only, never native execution acceptance.
function fixture() {
  const sources = new Map(imageSources.map(path => [path, Buffer.from(`fixture ${path}\n`)]));
  const artifact = Buffer.from('oox-bytecode 1\nfixture\n');
  const cSource = Buffer.from('fixture C\n');
  const report = {
    exactNativeRegeneration: true, exactNativeEntryRegeneration: true,
    exactNativeEntrySourceExecution: true, exactNestedImportExecution: true,
    rustLauncherInvoked: false, physicalResourceAcceptance: false,
    platform: process.platform, architecture: process.arch,
    environment: 'empty', workingDirectory: 'isolated', nativeBuildFlags: process.platform === 'linux'
      ? ['-std=c11', '-O2', '-B/usr/bin/'] : ['-std=c11', '-O2'],
    resources: Array.from({ length: 20 }, () => ({ exitCode: 0, signal: 0, timedOut: false })),
    entryCSha256: sha(cSource), entryArtifactBytes: artifact.length,
    entryArtifactSha256: sha(artifact),
    entrySourceSha256: sha(sources.get(imageSources[0])),
    compilerSourceSha256: sha(sources.get(imageSources[1])),
    backendSourceSha256: sha(sources.get(imageSources[2])),
    codecSourceSha256: sha(sources.get(imageSources[3])),
  };
  return { binary: Buffer.from('fixture binary\n'), cSource, artifact, sources, report };
}

function withImage(t, action) {
  const root = mkdtempSync(join(tmpdir(), 'oxide-image-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const image = join(root, 'image');
  const payload = fixture();
  writeCompilerImage(image, payload);
  return action(image, root, payload);
}

test('image evidence accepts only exact Linux O1 policy while retaining O2 compatibility', t => {
  const root = mkdtempSync(join(tmpdir(), 'oxide-image-o1-test-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const payload = fixture();
  payload.report.nativeBuildFlags = ['-std=c11', '-O1', ...(process.platform === 'linux' ? ['-B/usr/bin/'] : [])];
  const image = join(root, 'image');
  if (process.platform === 'linux') {
    writeCompilerImage(image, payload);
    verifyCompilerImage(image);
  } else {
    assert.throws(() => writeCompilerImage(image, payload), /invalid bootstrap evidence build flags/);
    assert.equal(existsSync(image), false);
  }
});

for (const flags of [['-std=c11'], ['-std=c11', '-O2', '-B/tmp/'], ['-O2', '-std=c11'],
  process.platform === 'linux' ? ['-std=c11', '-O2'] : ['-std=c11', '-O2', '-B/usr/bin/']]) {
  test(`image publisher rejects incorrect platform flags ${JSON.stringify(flags)}`, t => {
    const root = mkdtempSync(join(tmpdir(), 'oxide-image-flags-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    const payload = fixture();
    payload.report.nativeBuildFlags = flags;
    const image = join(root, 'image');
    assert.throws(() => writeCompilerImage(image, payload));
    assert.equal(existsSync(image), false);
  });
}

function changeManifest(image, change) {
  const path = join(image, 'manifest.json');
  const manifest = JSON.parse(readFileSync(path));
  change(manifest);
  writeFileSync(path, JSON.stringify(manifest));
}

function rehash(image, path) {
  const bytes = readFileSync(join(image, path));
  changeManifest(image, manifest => Object.assign(manifest.files.find(file => file.path === path), {
    bytes: bytes.length, sha256: sha(bytes),
  }));
}

test('native publisher fixtures own final modes under a private umask', t => {
  const previous = process.umask(0o077);
  try {
    withImage(t, (image, root, payload) => {
      const expected = readFileSync(join(image, 'manifest.json'));
      const destination = join(root, 'private-mask-image');
      writeCompilerImage(destination, { ...payload, imagePublisher: (output, files) => {
        for (const [path, bytes] of [...files, ['manifest.json', expected]]) {
          publishFixtureFile(join(output, path), bytes, path.startsWith('bin/') ? 0o755 : 0o600);
        }
      } });
      assert.equal(lstatSync(join(destination, 'bin/oox')).mode & 0o7777, 0o755);
      assert.equal(lstatSync(join(destination, 'manifest.json')).mode & 0o7777, 0o600);
      verifyCompilerImage(destination);
    });
  } finally { process.umask(previous); }
});

test('local tar round trip preserves complete image bytes and Unix modes', t => withImage(t, (image, root) => {
  const archive = join(root, 'image.tar');
  const result = archiveCompilerImage(image, archive);
  assert.equal(result.productionAccepted, false);
  assert.ok(result.bytes > 0);
  assert.equal(lstatSync(archive).mode & 0o777, 0o600);
  assert.equal(lstatSync(archive).nlink, 1);
  // An artifact transport may normalize the archive's own mode, not its entries.
  chmodSync(archive, 0o644);
  const restored = join(root, 'restored'); mkdirSync(restored);
  const extracted = spawnSync('/usr/bin/tar', ['-xf', archive, '-C', restored]);
  assert.ifError(extracted.error);
  assert.equal(extracted.status, 0, extracted.stderr.toString());
  const copy = join(restored, 'image');
  const manifest = verifyCompilerImage(image);
  assert.deepEqual(verifyCompilerImage(copy), manifest);
  for (const path of ['manifest.json', ...manifest.files.map(file => file.path)]) {
    assert.deepEqual(readFileSync(join(copy, path)), readFileSync(join(image, path)));
    assert.equal(lstatSync(join(copy, path)).mode & 0o7777, lstatSync(join(image, path)).mode & 0o7777);
  }
  assert.deepEqual(readFileSync(join(copy, 'manifest.json')), readFileSync(join(image, 'manifest.json')));
}));

test('local archiving refuses existing destinations and preserves their bytes', t => withImage(t, (image, root) => {
  const archive = join(root, 'existing.tar'); writeFileSync(archive, 'keep');
  for (const destination of [archive, join(root, 'link')]) {
    if (destination !== archive) symlinkSync(join(root, 'missing'), destination);
    assert.throws(() => archiveCompilerImage(image, destination), /already exists/);
  }
  assert.equal(readFileSync(archive).toString(), 'keep');
}));

test('archive excludes incidental files and uses pinned bytes after source mutation', t => withImage(t, (image, root) => {
  const original = readFileSync(join(image, 'bin/oox-native'));
  writeFileSync(join(image, 'private-notes.txt'), 'not part of the image');
  mkdirSync(join(image, 'incidental'));
  symlinkSync('/etc/passwd', join(image, 'incidental', 'outside'));
  const archive = join(root, 'snapshot.tar');
  archiveCompilerImage(image, archive, { run: (command, args, policy) => {
    writeFileSync(join(image, 'bin/oox-native'), 'changed after snapshot validation');
    return spawnSync(command, args, policy);
  } });
  const restored = join(root, 'restored'); mkdirSync(restored);
  const result = spawnSync('/usr/bin/tar', ['-xf', archive, '-C', restored]);
  assert.ifError(result.error); assert.equal(result.status, 0, result.stderr.toString());
  const copy = join(restored, 'image');
  verifyCompilerImage(copy);
  assert.deepEqual(readFileSync(join(copy, 'bin/oox-native')), original);
  assert.equal(existsSync(join(copy, 'private-notes.txt')), false);
  assert.equal(existsSync(join(copy, 'incidental')), false);
}));

test('snapshot names cannot collide with the staged archive filename', t => withImage(t, (image, root) => {
  const renamed = join(root, 'image.tar'); renameSync(image, renamed);
  const archive = join(root, 'output.tar');
  assert.ok(archiveCompilerImage(renamed, archive).bytes > 0);
  verifyCompilerImage(renamed);
}));

test('archive refuses a payload rewritten while copying the declared snapshot', t => withImage(t, (image, root) => {
  const path = join(image, 'bin/oox-native'), archive = join(root, 'image.tar');
  const original = readFileSync(path);
  const open = fs.openSync;
  t.mock.method(fs, 'openSync', (...args) => {
    if (args[0] === path && typeof args[1] === 'number') {
      const descriptor = open(path, 'r+');
      try { fs.writeSync(descriptor, Buffer.alloc(original.length, 120), 0, original.length, 0); }
      finally { fs.closeSync(descriptor); }
      fs.utimesSync(path, 1, 1);
    }
    return open(...args);
  });
  assert.throws(() => archiveCompilerImage(image, archive, { run: () => assert.fail('tar started') }), /changed before read/);
  assert.equal(existsSync(archive), false);
  assert.equal(readdirSync(root).some(name => name.startsWith('.oxide-image-archive-')), false);
}));

test('local archiving refuses image-contained output without modifying the source', t => withImage(t, image => {
  const manifest = verifyCompilerImage(image);
  for (const destination of [image, join(image, 'image.tar'), join(image, 'share/image.tar')]) {
    assert.throws(() => archiveCompilerImage(image, destination), /outside the image/);
  }
  assert.deepEqual(verifyCompilerImage(image), manifest);
}));

test('archive refuses destination ancestor aliases into the source before staging', t => withImage(t, (image, root) => {
  const manifest = verifyCompilerImage(image);
  const rootEntries = readdirSync(image), shareEntries = readdirSync(join(image, 'share'));
  const alias = join(root, 'source-alias');
  symlinkSync(image, alias);
  for (const destination of [join(alias, 'image.tar'), join(alias, 'share/image.tar')]) {
    assert.throws(() => archiveCompilerImage(image, destination, {
      run: () => assert.fail('tar started'),
    }), /resolved archive destination must be outside/);
    assert.equal(existsSync(destination), false);
  }
  // Source ancestor aliases must not defeat the resolved containment comparison.
  const parentAlias = join(root, 'parent-alias');
  symlinkSync(root, parentAlias);
  assert.throws(() => archiveCompilerImage(join(parentAlias, 'image'), join(image, 'image.tar')),
    /resolved archive destination must be outside/);
  assert.deepEqual(readdirSync(image), rootEntries);
  assert.deepEqual(readdirSync(join(image, 'share')), shareEntries);
  assert.deepEqual(verifyCompilerImage(image), manifest);
}));

test('archive permits an external destination directory alias', t => withImage(t, (image, root) => {
  const output = join(root, 'output'), alias = join(root, 'output-alias');
  mkdirSync(output); symlinkSync(output, alias);
  const result = archiveCompilerImage(image, join(alias, 'image.tar'));
  assert.ok(result.bytes > 0);
  assert.equal(lstatSync(join(output, 'image.tar')).mode & 0o777, 0o600);
  verifyCompilerImage(image);
}));

test('local archiving refuses tampered images before invoking tar', t => withImage(t, (image, root) => {
  writeFileSync(join(image, 'bin/oox-native'), 'tampered');
  const archive = join(root, 'image.tar');
  assert.throws(() => archiveCompilerImage(image, archive, { run: () => assert.fail('tar started') }));
  assert.equal(existsSync(archive), false);
}));

test('local archiving cleans failed stages and never publishes partial tar output', t => withImage(t, (image, root) => {
  for (const failure of [{ status: 7 }, { status: 0, signal: 'SIGTERM' },
    { status: 0, error: new Error('timeout') }]) {
    const archive = join(root, 'image.tar');
    assert.throws(() => archiveCompilerImage(image, archive, { run: (_command, args) => {
      writeFileSync(args[1], 'partial'); return failure;
    } }));
    assert.equal(existsSync(archive), false);
    assert.equal(readdirSync(root).some(name => name.startsWith('.oxide-image-archive-')), false);
  }
}));

test('archive child runs with empty environment and pinned working directory', t => withImage(t, (image, root) => {
  const key = 'TAR_OPTIONS', previous = process.env[key];
  process.env[key] = '--deliberately-invalid-fixture-option';
  try {
    const archive = join(root, 'isolated.tar');
    let called = false;
    const result = archiveCompilerImage(image, archive, { run: (command, args, policy) => {
      called = true;
      assert.equal(command, '/usr/bin/tar');
      assert.deepEqual(policy.env, {});
      assert.equal(policy.cwd, args[3]);
      assert.equal(policy.shell, false);
      assert.equal(policy.timeout, 120000);
      assert.equal(policy.maxBuffer, 65536);
      assert.deepEqual(policy.stdio, ['ignore', 'pipe', 'pipe']);
      return spawnSync(command, args, policy);
    } });
    assert.equal(called, true);
    assert.equal(result.productionAccepted, false);
    assert.equal(process.env[key], '--deliberately-invalid-fixture-option');
    const restored = join(root, 'isolated-restored'); mkdirSync(restored);
    const extracted = spawnSync('/usr/bin/tar', ['-xf', archive, '-C', restored], { env: {} });
    assert.equal(extracted.status, 0, extracted.stderr?.toString());
    assert.deepEqual(verifyCompilerImage(join(restored, 'image')), verifyCompilerImage(image));
  } finally {
    if (previous === undefined) delete process.env[key];
    else process.env[key] = previous;
  }
}));

test('archive refuses warning, noisy and incomplete child results without publication and recovers', t => withImage(t, (image, root) => {
  const source = readFileSync(join(image, 'manifest.json'));
  for (const changed of [
    { stderr: Buffer.from('tar warning') }, { stdout: Buffer.from('unexpected output') },
    { stdout: undefined }, { stderr: undefined }, { stdout: 'not a Buffer' },
    { stderr: 'not a Buffer' }, { signal: 'SIGTERM' }, { error: new Error('spawn fixture failure') },
  ]) {
    const archive = join(root, 'refused.tar');
    assert.throws(() => archiveCompilerImage(image, archive, { run: (_command, args) => {
      writeFileSync(args[1], 'partial');
      return { status: 0, signal: null, stdout: Buffer.alloc(0), stderr: Buffer.alloc(0), ...changed };
    } }));
    assert.equal(existsSync(archive), false);
    assert.equal(readdirSync(root).some(name => name.startsWith('.oxide-image-archive-')), false);
    assert.deepEqual(readFileSync(join(image, 'manifest.json')), source);
  }
  const result = archiveCompilerImage(image, join(root, 'recovered.tar'));
  assert.ok(result.bytes > 0);
  assert.equal(result.productionAccepted, false);
}));

test('archive output admission refuses empty, oversized and unsafe stages before publication', t => {
  for (const kind of ['empty', 'oversized', 'directory', 'symlink', 'hardlink', 'set-id', ...(process.platform === 'win32' ? [] : ['fifo'])]) {
    withImage(t, (image, root) => {
      const archive = join(root, 'refused.tar'), external = join(root, 'external');
      writeFileSync(external, 'keep');
      assert.throws(() => archiveCompilerImage(image, archive, { run: (_command, args) => {
        const staged = args[1];
        if (kind === 'directory') mkdirSync(staged);
        else if (kind === 'symlink') symlinkSync(external, staged);
        else if (kind === 'hardlink') fs.linkSync(external, staged);
        else if (kind === 'fifo') {
          const made = spawnSync('/usr/bin/mkfifo', [staged], { env: {}, timeout: 5000 });
          assert.equal(made.status, 0, made.stderr?.toString());
        } else {
          writeFileSync(staged, kind === 'empty' ? '' : 'fixture');
          if (kind === 'oversized') fs.truncateSync(staged, 1024 * 1024 * 1024);
          if (kind === 'set-id') chmodSync(staged, 0o4600);
        }
        return { status: 0, signal: null, stdout: Buffer.alloc(0), stderr: Buffer.alloc(0) };
      } }), /invalid (evidence file|native image archive)/);
      assert.equal(existsSync(archive), false);
      assert.equal(readFileSync(external, 'utf8'), 'keep');
      assert.equal(lstatSync(external).mode & 0o6000, 0);
      assert.equal(readdirSync(root).some(name => name.startsWith('.oxide-image-archive-')), false);
      assert.equal(verifyCompilerImage(image).installedRustCommandReplaced, false);
    });
  }
});

test('archive admits exact output byte ceiling and preserves a real padded tar round trip', t => withImage(t, (image, root) => {
  const archive = join(root, 'ceiling.tar');
  const result = archiveCompilerImage(image, archive, { run: (command, args, policy) => {
    const child = spawnSync(command, args, policy);
    assert.equal(child.status, 0, child.stderr?.toString());
    fs.truncateSync(args[1], 16 * 1024 * 1024);
    return child;
  } });
  assert.equal(result.bytes, 16 * 1024 * 1024);
  assert.equal(result.productionAccepted, false);
  const restored = join(root, 'ceiling-restored'); mkdirSync(restored);
  const extracted = spawnSync('/usr/bin/tar', ['-xf', archive, '-C', restored], { env: {} });
  assert.equal(extracted.status, 0, extracted.stderr?.toString());
  assert.deepEqual(verifyCompilerImage(join(restored, 'image')), verifyCompilerImage(image));
}));

test('archive output checked read refuses same-inode mutation and cleans before recovery', t => withImage(t, (image, root) => {
  let staged, descriptor, mutated = false;
  const open = fs.openSync, read = fs.readSync;
  t.mock.method(fs, 'openSync', (...args) => {
    const fd = open(...args);
    if (args[0] === staged && typeof args[1] === 'number') descriptor = fd;
    return fd;
  });
  t.mock.method(fs, 'readSync', (...args) => {
    const count = read(...args);
    if (args[0] === descriptor && !mutated) {
      mutated = true;
      const writer = open(staged, 'r+');
      try { fs.writeSync(writer, Buffer.from('changed'), 0, 7, 0); }
      finally { fs.closeSync(writer); }
      fs.utimesSync(staged, 1, 1);
    }
    return count;
  });
  const archive = join(root, 'mutated.tar');
  assert.throws(() => archiveCompilerImage(image, archive, { run: (command, args, policy) => {
    const child = spawnSync(command, args, policy);
    staged = args[1];
    return child;
  } }), /evidence changed during read/);
  assert.equal(mutated, true);
  assert.equal(existsSync(archive), false);
  assert.equal(readdirSync(root).some(name => name.startsWith('.oxide-image-archive-')), false);
  assert.ok(archiveCompilerImage(image, archive).bytes > 0);
}));

test('local archiving cannot overwrite a destination created during tar execution', t => withImage(t, (image, root) => {
  const archive = join(root, 'image.tar');
  assert.throws(() => archiveCompilerImage(image, archive, { run: (command, args, policy) => {
    const result = spawnSync(command, args, policy);
    writeFileSync(archive, 'new owner');
    return result;
  } }), { code: 'EEXIST' });
  assert.equal(readFileSync(archive).toString(), 'new owner');
}));

test('compiler image round trip preserves fixed payload and native modes', t => withImage(t, image => {
  const manifest = verifyCompilerImage(image);
  assert.equal(manifest.files.length, 9);
  assert.equal(manifest.commandEntrypoint, 'bin/oox');
  assert.equal(manifest.formatVersion, 3);
  assert.deepEqual(manifest.commands, ['bytecode', 'compile', 'lower', 'build', 'run', 'serve']);
  assert.deepEqual(manifest.modes, ['bytecode', 'lower', 'compile']);
  assert.equal(manifest.installedRustCommandReplaced, false);
}));

test('compiler image preserves native manifest bytes after payload publication', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  const encoded = Buffer.from(JSON.stringify(expected) + '\n');
  const output = join(root, 'native-output');
  let called = false;
  writeCompilerImage(output, { ...payload, manifestWriter: destination => {
    called = true; assert.equal(destination, output); assert.equal(existsSync(join(destination, 'manifest.json')), false);
    for (const record of expected.files) assert.equal(sha(readFileSync(join(destination, record.path))), record.sha256);
    return encoded;
  } });
  assert.equal(called, true); assert.deepEqual(readFileSync(join(output, 'manifest.json')), encoded);
  assert.deepEqual(verifyCompilerImage(output), expected);
}));

test('native manifest failures clean owned exports without publishing success', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  for (const [name, manifestWriter, diagnostic] of [
    ['throw', () => { throw new Error('native writer failed'); }, /native writer failed/],
    ['empty', () => Buffer.alloc(0), /invalid native manifest output/],
    ['mismatch', () => Buffer.from(JSON.stringify({ ...expected, installedRustCommandReplaced: true })), /native manifest metadata differs/],
  ]) {
    const destination = join(root, name);
    assert.throws(() => writeCompilerImage(destination, { ...payload, manifestWriter }), diagnostic);
    assert.equal(existsSync(destination), false);
  }
}));

test('compiler image validates published metadata without rewriting its bytes or inode', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  const encoded = Buffer.from(JSON.stringify(expected, null, 1) + '\n');
  const output = join(root, 'native-published');
  let published;
  writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
    assert.equal(destination, output); assert.equal(existsSync(join(destination, 'manifest.json')), false);
    for (const record of expected.files) assert.equal(sha(readFileSync(join(destination, record.path))), record.sha256);
    writeFileSync(join(destination, 'manifest.json'), encoded, { flag: 'wx', mode: 0o600 });
    published = lstatSync(join(destination, 'manifest.json'));
  } });
  const retained = lstatSync(join(output, 'manifest.json'));
  assert.equal(retained.dev, published.dev); assert.equal(retained.ino, published.ino);
  assert.equal(retained.mode & 0o7777, 0o600);
  assert.deepEqual(readFileSync(join(output, 'manifest.json')), encoded);
  assert.deepEqual(verifyCompilerImage(output), expected);
}));

test('image publisher owns file bytes and executable permissions without adapter repair', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  const encoded = Buffer.from(JSON.stringify(expected) + '\n');
  const output = join(root, 'native-image');
  const inodes = new Map();
  writeCompilerImage(output, { ...payload, imagePublisher: (destination, files) => {
    for (const path of [...files.keys(), 'manifest.json']) assert.equal(existsSync(join(destination, path)), false);
    for (const [path, bytes] of [...files, ['manifest.json', encoded]]) {
      publishFixtureFile(join(destination, path), bytes, path.startsWith('bin/') ? 0o755 : 0o600);
      inodes.set(path, lstatSync(join(destination, path)).ino);
    }
  } });
  for (const path of [...expected.files.map(record => record.path), 'manifest.json']) {
    const stat = lstatSync(join(output, path));
    assert.equal(stat.ino, inodes.get(path), 'adapter must not replace published payloads');
    assert.equal(stat.mode & 0o7777, path.startsWith('bin/') ? 0o755 : 0o600);
    assert.deepEqual(readFileSync(join(output, path)), path === 'manifest.json' ? encoded : readFileSync(join(image, path)));
  }
  assert.deepEqual(verifyCompilerImage(output), expected);
}));

test('trusted image verifier owns final file policy without host JSON fallback', t => withImage(t, (image, root, payload) => {
  const output = join(root, 'delegated-verification');
  const events = [];
  const result = writeCompilerImage(output, { ...payload,
    imagePublisher: (destination, files) => {
      events.push('publish');
      for (const [path, bytes] of files) writeFileSync(join(destination, path), bytes, { flag: 'wx', mode: 0o600 });
      // An opaque receipt proves this adapter does not parse or decide file policy.
      writeFileSync(join(destination, 'manifest.json'), 'trusted verifier fixture', { flag: 'wx', mode: 0o600 });
    },
    imageVerifier: destination => {
      events.push('verify'); assert.equal(destination, output);
      assert.equal(readFileSync(join(destination, 'manifest.json'), 'utf8'), 'trusted verifier fixture');
      assert.deepEqual(readFileSync(join(destination, 'bin/oox-native')), payload.binary);
    },
  });
  assert.equal(result, undefined); assert.deepEqual(events, ['publish', 'verify']);
  assert.equal(lstatSync(join(output, 'bin/oox')).mode & 0o7777, 0o600);
}));

test('native verification failure or invalid acknowledgement rejects and cleans without fallback', t => withImage(t, (image, root, payload) => {
  const expected = readFileSync(join(image, 'manifest.json'));
  for (const [name, imageVerifier, diagnostic] of [
    ['failed', () => { throw new Error('native verification failed'); }, /native verification failed/],
    ['invalid-ack', () => 'verified', /invalid native verification acknowledgement/],
  ]) {
    const output = join(root, name);
    assert.throws(() => writeCompilerImage(output, { ...payload,
      imagePublisher: (destination, files) => {
        for (const [path, bytes] of files) publishFixtureFile(join(destination, path), bytes, path.startsWith('bin/') ? 0o755 : 0o600);
        writeFileSync(join(destination, 'manifest.json'), expected, { flag: 'wx', mode: 0o600 });
      }, imageVerifier,
    }), diagnostic);
    assert.equal(existsSync(output), false);
  }
  assert.throws(() => writeCompilerImage(join(root, 'invalid-verifier'), { ...payload, imageVerifier: true }), /invalid image verifier/);
  assert.throws(() => writeCompilerImage(join(root, 'no-publisher'), { ...payload, imageVerifier: () => {} }), /image verifier requires image publisher/);
  assert.equal(existsSync(join(root, 'no-publisher')), false);
  let verified = false;
  for (const [name, imagePublisher, diagnostic] of [
    ['publish-failed', () => { throw new Error('publication failed'); }, /publication failed/],
    ['publish-invalid-ack', () => 'published', /invalid native publication acknowledgement/],
  ]) {
    const output = join(root, name);
    assert.throws(() => writeCompilerImage(output, { ...payload, imagePublisher,
      imageVerifier: () => { verified = true; },
    }), diagnostic);
    assert.equal(verified, false); assert.equal(existsSync(output), false);
  }
}));

test('delegated verification retains directory checks and preserves foreign replacement on failure', t => withImage(t, (image, root, payload) => {
  let called = false;
  const output = join(root, 'bad-directory');
  assert.throws(() => writeCompilerImage(output, { ...payload,
    imagePublisher: destination => { rmSync(join(destination, 'share'), { recursive: true }); symlinkSync(join(image, 'share'), join(destination, 'share')); },
    imageVerifier: () => { called = true; },
  }), /not a regular directory/);
  assert.equal(called, false); assert.equal(existsSync(output), false);
  const foreign = join(root, 'foreign-replacement');
  assert.throws(() => writeCompilerImage(foreign, { ...payload,
    imagePublisher: () => {},
    imageVerifier: destination => {
      renameSync(destination, join(root, 'moved-export'));
      mkdirSync(destination); writeFileSync(join(destination, 'marker'), 'foreign');
      throw new Error('verification interrupted');
    },
  }), /verification interrupted/);
  assert.equal(readFileSync(join(foreign, 'marker'), 'utf8'), 'foreign');
}));

test('native evidence verifier owns preflight before any directory creation', t => withImage(t, (image, root, payload) => {
  const output = join(root, 'native-evidence-policy');
  const events = [];
  // Deliberately invalid host evidence proves no duplicate host policy runs.
  // Actual native policy rejection is covered by the image-tool smoke suite.
  payload.report.exactNativeRegeneration = false;
  payload.report.entryCSha256 = 'opaque native fixture';
  assert.equal(writeCompilerImage(output, { ...payload,
    evidenceVerifier: files => {
      events.push('evidence');
      assert.equal(existsSync(output), false);
      assert.deepEqual(files.get('share/native-entry.c'), payload.cSource);
      assert.equal(JSON.parse(files.get('share/bootstrap-verification.json')).exactNativeRegeneration, false);
    },
    directoryCreator: destination => {
      events.push('create'); mkdirSync(destination);
      return lstatSync(destination, { bigint: true });
    },
    directoryVerifier: () => { events.push('directories'); },
    imagePublisher: () => { events.push('publish'); },
    imageVerifier: () => { events.push('verify'); },
  }), undefined);
  assert.deepEqual(events, ['evidence', 'create', 'directories', 'publish', 'verify']);
}));

test('native evidence failure or invalid acknowledgement leaves no export and never falls back', t => withImage(t, (image, root, payload) => {
  for (const [name, evidenceVerifier, diagnostic] of [
    ['evidence-failed', () => { throw new Error('native evidence rejected'); }, /native evidence rejected/],
    ['evidence-bad-ack', () => 'verified', /invalid native evidence verification acknowledgement/],
  ]) {
    const output = join(root, name);
    assert.throws(() => writeCompilerImage(output, { ...payload, evidenceVerifier,
      directoryCreator: () => { assert.fail('creation must not start'); },
      directoryVerifier: () => { assert.fail('directory inspection must not start'); },
      imagePublisher: () => { assert.fail('publication must not start'); },
      imageVerifier: () => { assert.fail('final verification must not start'); },
    }), diagnostic);
    assert.equal(existsSync(output), false);
  }
  assert.throws(() => writeCompilerImage(join(root, 'bad-evidence-verifier'), { ...payload, evidenceVerifier: true }), /invalid evidence verifier/);
  assert.throws(() => writeCompilerImage(join(root, 'unpaired-evidence-verifier'), { ...payload, evidenceVerifier: () => {} }), /requires native creation and verification/);
}));

test('existing destinations reject before native evidence verification', t => withImage(t, (image, root, payload) => {
  assert.throws(() => writeCompilerImage(image, { ...payload,
    evidenceVerifier: () => { assert.fail('existing image must not be preflighted'); },
    directoryCreator: () => {}, directoryVerifier: () => {}, imagePublisher: () => {}, imageVerifier: () => {},
  }), /already exists/);
}));

test('native directory verifier owns preparation and final directory policy', t => withImage(t, (image, root, payload) => {
  const output = join(root, 'native-directory-policy');
  const events = [];
  let receipt;
  assert.equal(writeCompilerImage(output, { ...payload,
    directoryCreator: destination => {
      events.push('create'); mkdirSync(destination, { mode: 0o755 });
      chmodSync(destination, 0o755);
      for (const path of ['bin', 'share', 'src', 'src/compiler', 'src/runtime']) {
        mkdirSync(join(destination, path), { mode: 0o755 });
        chmodSync(join(destination, path), 0o755);
      }
      const stat = lstatSync(destination, { bigint: true });
      receipt = { dev: stat.dev, ino: stat.ino }; return receipt;
    },
    directoryVerifier: (destination, owned) => {
      events.push('inspect'); assert.equal(destination, output); assert.deepEqual(owned, receipt);
      assert.equal(lstatSync(destination).mode & 0o7777, 0o755);
    },
    // Invalid fixture metadata proves policy is delegated, not repeated by Node.
    imagePublisher: destination => {
      events.push('publish'); rmSync(join(destination, 'share'), { recursive: true });
      symlinkSync(join(image, 'share'), join(destination, 'share'));
    },
    imageVerifier: destination => {
      events.push('verify'); assert.equal(lstatSync(join(destination, 'share')).isSymbolicLink(), true);
    },
  }), undefined);
  assert.deepEqual(events, ['create', 'inspect', 'publish', 'verify']);
}));

test('native directory rejection blocks publication and never falls back', t => withImage(t, (image, root, payload) => {
  for (const [name, inspect, diagnostic] of [
    ['failed', () => { throw new Error('native directory rejected'); }, /native directory rejected/],
    ['bad-ack', () => 'verified', /invalid native directory verification acknowledgement/],
  ]) {
    const output = join(root, `inspect-${name}`); let published = false;
    assert.throws(() => writeCompilerImage(output, { ...payload,
      directoryCreator: destination => {
        mkdirSync(destination, { mode: 0o700 }); const stat = lstatSync(destination, { bigint: true });
        return { dev: stat.dev, ino: stat.ino };
      }, directoryVerifier: inspect, imageVerifier: () => {},
      imagePublisher: () => { published = true; },
    }), diagnostic);
    assert.equal(published, false); assert.equal(existsSync(output), false);
  }
  assert.throws(() => writeCompilerImage(join(root, 'bad-directory-verifier'), { ...payload, directoryVerifier: true }), /invalid directory verifier/);
  assert.throws(() => writeCompilerImage(join(root, 'unpaired-directory-verifier'), { ...payload, directoryVerifier: () => {} }), /requires native creation and image verification/);
}));

test('native directory inspection failure preserves a foreign replacement', t => withImage(t, (image, root, payload) => {
  const output = join(root, 'directory-verification-replacement');
  assert.throws(() => writeCompilerImage(output, { ...payload,
    directoryCreator: destination => {
      mkdirSync(destination); const stat = lstatSync(destination, { bigint: true });
      return { dev: stat.dev, ino: stat.ino };
    }, directoryVerifier: destination => {
      renameSync(destination, join(root, 'receipted-directory'));
      mkdirSync(destination); writeFileSync(join(destination, 'marker'), 'foreign');
      throw new Error('native directory identity differs');
    }, imagePublisher: () => { assert.fail('publication must not start'); }, imageVerifier: () => {},
  }), /native directory identity differs/);
  assert.equal(readFileSync(join(output, 'marker'), 'utf8'), 'foreign');
}));

test('image publisher failures never fall back to host file writes', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  const publish = (destination, files) => {
    for (const [path, bytes] of files) publishFixtureFile(join(destination, path), bytes, path.startsWith('bin/') ? 0o755 : 0o600);
    writeFileSync(join(destination, 'manifest.json'), JSON.stringify(expected, null, 2) + '\n', { flag: 'wx', mode: 0o600 });
  };
  for (const [name, imagePublisher, diagnostic] of [
    ['image-missing', () => {}, /ENOENT/],
    ['image-partial', (destination, files) => { writeFileSync(join(destination, 'bin/oox'), files.get('bin/oox'), { mode: 0o600 }); throw new Error('partial image failed'); }, /partial image failed/],
    ['image-committed', (destination, files) => { publish(destination, files); throw new Error('image sync failed'); }, /image sync failed/],
    ['image-mode', (destination, files) => { publish(destination, files); chmodSync(join(destination, 'share/compiler.ooxbc'), 0o644); }, /invalid published payload permissions/],
    ['image-no-execute', (destination, files) => { publish(destination, files); chmodSync(join(destination, 'bin/oox'), 0o600); }, /invalid published payload permissions/],
    ['image-extra-execute', (destination, files) => { publish(destination, files); chmodSync(join(destination, 'share/compiler.ooxbc'), 0o755); }, /invalid published payload permissions/],
    ['image-symlink', (destination, files) => { publish(destination, files); rmSync(join(destination, 'bin/oox')); symlinkSync(join(image, 'bin/oox'), join(destination, 'bin/oox')); }, /not a regular file/],
    ['image-metadata', (destination, files) => { publish(destination, files); writeFileSync(join(destination, 'manifest.json'), '{}'); }, /native manifest metadata differs/],
    ['image-bytes', (destination, files) => { publish(destination, files); writeFileSync(join(destination, 'bin/oox-native'), 'tampered'); }, /image size differs|image digest differs/],
    ['image-acknowledgement', (destination, files) => { publish(destination, files); return 'published'; }, /invalid native publication acknowledgement/],
  ]) {
    const destination = join(root, name);
    assert.throws(() => writeCompilerImage(destination, { ...payload, imagePublisher }), diagnostic);
    assert.equal(existsSync(destination), false);
  }
  assert.deepEqual(verifyCompilerImage(image), expected);
}));

test('native directory creator owns an absent root before payload publication', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  const output = join(root, 'native-directories');
  let created = false;
  writeCompilerImage(output, { ...payload,
    directoryCreator: destination => {
      assert.equal(existsSync(destination), false);
      mkdirSync(destination, { mode: 0o700 });
      const identity = lstatSync(destination, { bigint: true });
      for (const path of ['bin', 'share', 'src', 'src/compiler', 'src/runtime']) mkdirSync(join(destination, path), { mode: 0o700 });
      created = true;
      return { dev: identity.dev, ino: identity.ino };
    },
    imagePublisher: (destination, files) => {
      assert.equal(created, true);
      for (const [path, bytes] of files) publishFixtureFile(join(destination, path), bytes, path.startsWith('bin/') ? 0o755 : 0o600);
      writeFileSync(join(destination, 'manifest.json'), JSON.stringify(expected), { flag: 'wx', mode: 0o600 });
    },
  });
  assert.deepEqual(verifyCompilerImage(output), expected);
}));

test('directory failures clean only a receipted root and never fall back to mkdir', t => withImage(t, (image, root, payload) => {
  let published = false;
  const output = join(root, 'directory-failure');
  const creator = destination => {
    mkdirSync(destination, { mode: 0o700 });
    const owned = lstatSync(destination, { bigint: true });
    const error = new Error('native child creation failed');
    error.ownedDirectory = { dev: owned.dev, ino: owned.ino };
    throw error;
  };
  assert.throws(() => writeCompilerImage(output, { ...payload, directoryCreator: creator, imagePublisher: () => { published = true; } }), /native child creation failed/);
  assert.equal(published, false); assert.equal(existsSync(output), false);
  assert.throws(() => writeCompilerImage(output, { ...payload, directoryCreator: () => { throw new Error('before creation'); }, imagePublisher: () => {} }), /before creation/);
  assert.equal(existsSync(output), false);
  const foreign = join(root, 'unreceipted-root');
  assert.throws(() => writeCompilerImage(foreign, { ...payload, directoryCreator: destination => {
    mkdirSync(destination); writeFileSync(join(destination, 'marker'), 'foreign'); throw new Error('no ownership receipt');
  }, imagePublisher: () => {} }), /no ownership receipt/);
  assert.equal(readFileSync(join(foreign, 'marker'), 'utf8'), 'foreign');
}));

test('directory receipts preserve foreign replacements and reject incomplete trees', t => withImage(t, (image, root, payload) => {
  const output = join(root, 'replaced-directory');
  assert.throws(() => writeCompilerImage(output, { ...payload, directoryCreator: destination => {
    mkdirSync(destination); const owned = lstatSync(destination, { bigint: true });
    renameSync(destination, join(root, 'moved-owned-directory'));
    mkdirSync(destination); writeFileSync(join(destination, 'marker'), 'foreign');
    return { dev: owned.dev, ino: owned.ino };
  }, imagePublisher: () => {} }), /native directory identity differs/);
  assert.equal(readFileSync(join(output, 'marker'), 'utf8'), 'foreign');
  const incomplete = join(root, 'incomplete-directory');
  assert.throws(() => writeCompilerImage(incomplete, { ...payload, directoryCreator: destination => {
    mkdirSync(destination, { mode: 0o700 }); const owned = lstatSync(destination, { bigint: true });
    return { dev: owned.dev, ino: owned.ino };
  }, imagePublisher: () => {} }), /ENOENT/);
  assert.equal(existsSync(incomplete), false);
  assert.throws(() => writeCompilerImage(join(root, 'invalid-creator'), { ...payload, directoryCreator: true }), /invalid directory creator/);
  assert.throws(() => writeCompilerImage(join(root, 'unpaired-creator'), { ...payload, directoryCreator: () => {} }), /directory creator requires image publisher/);
}));

test('publisher rejection removes only the owned export, including post-commit failures', t => withImage(t, (image, root, payload) => {
  const expected = JSON.parse(readFileSync(join(image, 'manifest.json')));
  const encoded = Buffer.from(JSON.stringify(expected) + '\n');
  const publish = destination => writeFileSync(join(destination, 'manifest.json'), encoded, { flag: 'wx', mode: 0o600 });
  for (const [name, manifestPublisher, diagnostic] of [
    ['before-commit', () => { throw new Error('publication not committed'); }, /publication not committed/],
    ['after-commit', destination => { publish(destination); throw new Error('committed without directory sync acknowledgement'); }, /committed without directory sync/],
    ['missing', () => {}, /ENOENT/],
    ['empty', destination => { writeFileSync(join(destination, 'manifest.json'), '', { mode: 0o600 }); }, /invalid published manifest size/],
    ['oversized', destination => { writeFileSync(join(destination, 'manifest.json'), Buffer.alloc(16385), { mode: 0o600 }); }, /invalid published manifest size/],
    ['permissions', destination => { publish(destination); chmodSync(join(destination, 'manifest.json'), 0o644); }, /invalid published manifest permissions/],
    ['symlink', destination => { symlinkSync(join(image, 'manifest.json'), join(destination, 'manifest.json')); }, /not a regular file/],
    ['directory', destination => { mkdirSync(join(destination, 'manifest.json')); }, /not a regular file/],
    ['invalid-json', destination => { writeFileSync(join(destination, 'manifest.json'), '{', { mode: 0o600 }); }, /JSON/],
    ['metadata', destination => { writeFileSync(join(destination, 'manifest.json'), JSON.stringify({ ...expected, installedRustCommandReplaced: true }), { mode: 0o600 }); }, /native manifest metadata differs/],
    ['payload', destination => { publish(destination); writeFileSync(join(destination, 'bin/oox-native'), 'changed'); }, /image size differs|image digest differs/],
    ['acknowledgement', destination => { publish(destination); return encoded; }, /invalid native publication acknowledgement/],
  ]) {
    const destination = join(root, name);
    assert.throws(() => writeCompilerImage(destination, { ...payload, manifestPublisher }), diagnostic);
    assert.equal(existsSync(destination), false);
  }
  assert.deepEqual(verifyCompilerImage(image), expected, 'external symlink target remains unchanged');
}));

test('published manifest accepts the exact 16 KiB ceiling without rewriting bytes', t => withImage(t, (image, root, payload) => {
  const original = readFileSync(join(image, 'manifest.json'));
  const encoded = Buffer.concat([original, Buffer.alloc(16384 - original.length, 0x20)]);
  const output = join(root, 'exact-manifest');
  const source = join(output, 'manifest.json'), read = fs.readFileSync;
  t.mock.method(fs, 'readFileSync', (...args) => {
    assert.notEqual(args[0], source, 'published manifest must never use unbounded pathname capture');
    return read(...args);
  });
  syncBuiltinESMExports();
  try {
    writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
      publishFixtureFile(join(destination, 'manifest.json'), encoded, 0o600);
    } });
  } finally {
    t.mock.restoreAll();
    syncBuiltinESMExports();
  }
  assert.deepEqual(readFileSync(join(output, 'manifest.json')), encoded);
  assert.deepEqual(verifyCompilerImage(output), verifyCompilerImage(image));
}));

test('published manifest growth is bounded during capture and cleans the owned export', t => withImage(t, (image, root, payload) => {
  const encoded = readFileSync(join(image, 'manifest.json'));
  const output = join(root, 'growing-manifest'), source = join(output, 'manifest.json');
  const open = fs.openSync, read = fs.readSync;
  let targetDescriptor, mutated = false, captured = 0;
  t.mock.method(fs, 'openSync', (...args) => {
    const descriptor = open(...args);
    if (args[0] === source && typeof args[1] === 'number') targetDescriptor = descriptor;
    return descriptor;
  });
  t.mock.method(fs, 'readSync', (...args) => {
    const count = read(...args);
    if (args[0] === targetDescriptor) {
      captured += count;
      assert.ok(args[2] + args[3] <= encoded.length + 1, 'capture allocation exceeds admitted size plus sentinel');
      if (!mutated) { mutated = true; fs.truncateSync(source, 1024 * 1024 * 1024); }
    }
    return count;
  });
  assert.throws(() => writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
    publishFixtureFile(join(destination, 'manifest.json'), encoded, 0o600);
  } }), /evidence changed during read/);
  assert.equal(mutated, true);
  assert.ok(captured <= encoded.length + 1);
  assert.equal(existsSync(output), false);
  t.mock.restoreAll();
  writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
    publishFixtureFile(join(destination, 'manifest.json'), encoded, 0o600);
  } });
  assert.deepEqual(readFileSync(source), encoded);
}));

test('published manifest replacement between admission and open refuses without success', t => withImage(t, (image, root, payload) => {
  const encoded = readFileSync(join(image, 'manifest.json'));
  const output = join(root, 'replaced-manifest'), source = join(output, 'manifest.json');
  const open = fs.openSync;
  let replaced = false;
  t.mock.method(fs, 'openSync', (...args) => {
    if (args[0] === source && typeof args[1] === 'number' && !replaced) {
      replaced = true;
      renameSync(source, join(output, 'old-manifest'));
      publishFixtureFile(source, encoded, 0o600);
    }
    return open(...args);
  });
  assert.throws(() => writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
    publishFixtureFile(join(destination, 'manifest.json'), encoded, 0o600);
  } }), /evidence changed before read/);
  assert.equal(replaced, true);
  assert.equal(existsSync(output), false);
  assert.deepEqual(readFileSync(join(image, 'manifest.json')), encoded);
}));

test('published manifest hardlinks refuse before capture and preserve the external link', t => withImage(t, (image, root, payload) => {
  const encoded = readFileSync(join(image, 'manifest.json'));
  const output = join(root, 'linked-manifest'), source = join(output, 'manifest.json');
  const external = join(root, 'linked-external'), open = fs.openSync;
  let captured = false;
  t.mock.method(fs, 'openSync', (...args) => {
    if (args[0] === source && typeof args[1] === 'number') captured = true;
    return open(...args);
  });
  assert.throws(() => writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
    publishFixtureFile(join(destination, 'manifest.json'), encoded, 0o600);
    fs.linkSync(source, external);
  } }), /invalid evidence file/);
  assert.equal(captured, false);
  assert.equal(existsSync(output), false);
  assert.deepEqual(readFileSync(external), encoded);
}));

test('published manifest permissions are checked on the admitted snapshot before open', t => withImage(t, (image, root, payload) => {
  const encoded = readFileSync(join(image, 'manifest.json'));
  const output = join(root, 'permission-manifest'), source = join(output, 'manifest.json');
  const inspect = fs.lstatSync, open = fs.openSync;
  let changed = false, captured = false;
  t.mock.method(fs, 'lstatSync', (...args) => {
    if (args[0] === source && args[1]?.bigint && !changed) {
      changed = true; chmodSync(source, 0o644);
    }
    return inspect(...args);
  });
  t.mock.method(fs, 'openSync', (...args) => {
    if (args[0] === source && typeof args[1] === 'number') captured = true;
    return open(...args);
  });
  assert.throws(() => writeCompilerImage(output, { ...payload, manifestPublisher: destination => {
    publishFixtureFile(join(destination, 'manifest.json'), encoded, 0o600);
  } }), /invalid published manifest permissions/);
  assert.equal(changed, true);
  assert.equal(captured, false);
  assert.equal(existsSync(output), false);
}));

test('ambiguous or invalid publication adapters fail before creating an export', t => withImage(t, (image, root, payload) => {
  for (const [name, adapters, diagnostic] of [
    ['ambiguous', { manifestWriter: () => {}, manifestPublisher: () => {} }, /ambiguous manifest adapter/],
    ['writer', { manifestWriter: true }, /invalid manifest writer/],
    ['publisher', { manifestPublisher: true }, /invalid manifest publisher/],
    ['image-adapter', { imagePublisher: true }, /invalid image publisher/],
    ['image-manifest', { imagePublisher: () => {}, manifestPublisher: () => {} }, /ambiguous manifest adapter/],
    ['image-writer', { imagePublisher: () => {}, manifestWriter: () => {} }, /ambiguous manifest adapter/],
  ]) {
    const destination = join(root, name);
    assert.throws(() => writeCompilerImage(destination, { ...payload, ...adapters }), diagnostic);
    assert.equal(existsSync(destination), false);
  }
}));

test('publisher failure never cleans a replacement export directory it does not own', t => withImage(t, (image, root, payload) => {
  const destination = join(root, 'replaced');
  const original = join(root, 'original-owned');
  assert.throws(() => writeCompilerImage(destination, { ...payload, manifestPublisher: path => {
    renameSync(path, original); mkdirSync(path); writeFileSync(join(path, 'marker'), 'foreign');
    throw new Error('publisher failed');
  } }), /publisher failed/);
  assert.equal(readFileSync(join(destination, 'marker'), 'utf8'), 'foreign');
  assert.equal(existsSync(join(original, 'bin/oox-native')), true);
}));

test('version two images remain verifiable without advertising serve', t => withImage(t, image => {
  changeManifest(image, manifest => {
    manifest.formatVersion = 2;
    manifest.commands = ['bytecode', 'compile', 'lower', 'build', 'run'];
  });
  assert.equal(verifyCompilerImage(image).formatVersion, 2);
  changeManifest(image, manifest => manifest.commands.push('serve'));
  assert.throws(() => verifyCompilerImage(image));
}));

test('legacy compiler-only image remains verifiable without claiming command support', t => withImage(t, image => {
  rmSync(join(image, 'bin/oox'));
  changeManifest(image, manifest => {
    manifest.formatVersion = 1;
    manifest.files = manifest.files.filter(file => file.path !== 'bin/oox');
    delete manifest.commandEntrypoint;
    delete manifest.commands;
  });
  assert.equal(verifyCompilerImage(image).formatVersion, 1);
}));

for (const path of ['bin/oox', 'bin/oox-native', 'share/native-entry.c', 'share/compiler.ooxbc',
  'share/bootstrap-verification.json', ...imageSources.map(path => `src/${path}`)]) {
  test(`compiler image rejects changed ${path}`, t => withImage(t, image => {
    writeFileSync(join(image, path), 'tampered');
    assert.throws(() => verifyCompilerImage(image), /image (size|digest) differs/);
  }));
}

test('all supported image versions refuse unknown and missing manifest keys', t => {
  for (const version of [1, 2, 3]) {
    withImage(t, image => {
      changeManifest(image, manifest => {
        manifest.formatVersion = version;
        if (version === 1) {
          delete manifest.commandEntrypoint; delete manifest.commands;
          manifest.files = manifest.files.filter(file => file.path !== 'bin/oox');
        } else if (version === 2) manifest.commands = ['bytecode', 'compile', 'lower', 'build', 'run'];
      });
      const path = join(image, 'manifest.json'), original = readFileSync(path);
      for (const key of ['productionAccepted', 'hostedRunnerAccepted', '__proto__', 'untrusted\nfield']) {
        writeFileSync(path, original);
        changeManifest(image, manifest => Object.defineProperty(manifest, key, { value: true, enumerable: true }));
        assert.throws(() => verifyCompilerImage(image), /unexpected\/missing image manifest keys/);
      }
      writeFileSync(path, original);
      changeManifest(image, manifest => delete manifest.installedRustCommandReplaced);
      assert.throws(() => verifyCompilerImage(image), /unexpected\/missing image manifest keys/);
      writeFileSync(path, original);
      assert.equal(verifyCompilerImage(image).formatVersion, version);
    });
  }
});

test('image file records require exact decoded keys and object shape', t => withImage(t, image => {
  const path = join(image, 'manifest.json'), original = readFileSync(path);
  for (const change of [record => ({ ...record, executable: true }),
    record => ({ ...record, productionAccepted: true }),
    record => ({ path: record.path, sha256: record.sha256 }),
    () => null, () => [], () => 'record']) {
    writeFileSync(path, original);
    changeManifest(image, manifest => { manifest.files[0] = change(manifest.files[0]); });
    assert.throws(() => verifyCompilerImage(image), /image file record/);
  }
  writeFileSync(path, original);
  verifyCompilerImage(image);
}));

test('image manifest shape and escaped unknown keys are refused', t => withImage(t, image => {
  const path = join(image, 'manifest.json'), original = readFileSync(path, 'utf8');
  for (const text of ['null', '[]', '"manifest"', '1']) {
    writeFileSync(path, text);
    assert.throws(() => verifyCompilerImage(image), /invalid image manifest object/);
  }
  writeFileSync(path, original.replace('{', '{"\\u0070roductionAccepted":true,'));
  assert.throws(() => verifyCompilerImage(image), /unexpected\/missing image manifest keys/);
  writeFileSync(path, original);
  verifyCompilerImage(image);
}));

test('image manifest duplicate decoded keys refuse in verification and CLI without rewriting', t => withImage(t, (image) => {
  const path = join(image, 'manifest.json');
  const original = readFileSync(path), manifest = JSON.parse(original);
  const clean = JSON.stringify(manifest);
  for (const text of [
    clean.replace('"installedRustCommandReplaced":false', '"installedRustCommandReplaced":true,"installedRustCommandReplaced":false'),
    clean.replace('"bytes":', '"bytes":0,"bytes":'),
    clean.replace('"path":', '"pa\\u0074h":"wrong","path":'),
  ]) {
    assert.deepEqual(JSON.parse(text), manifest);
    writeFileSync(path, text);
    assert.throws(() => verifyCompilerImage(image), /duplicate JSON object key/);
    const result = spawnSync(process.execPath, [fileURLToPath(new URL('./native-compiler-image.mjs', import.meta.url)), 'verify', image],
      { encoding: 'utf8', timeout: 5000 });
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /duplicate JSON object key/);
    assert.equal(readFileSync(path, 'utf8'), text);
  }
  writeFileSync(path, original);
  assert.deepEqual(verifyCompilerImage(image), manifest);
}));

test('self-consistently rehashed bootstrap reports cannot shadow verification or resource fields', t => withImage(t, image => {
  const relative = 'share/bootstrap-verification.json', path = join(image, relative);
  const original = readFileSync(path), report = JSON.parse(original);
  const clean = JSON.stringify(report);
  for (const text of [
    clean.replace('"exactNativeRegeneration":true', '"exactNativeRegeneration":false,"exactNativeRegeneration":true'),
    clean.replace('"exitCode":0', '"exitCode":1,"exitCode":0'),
    clean.replace('"timedOut":false', '"timed\\u004fut":true,"timedOut":false'),
  ]) {
    assert.deepEqual(JSON.parse(text), report);
    writeFileSync(path, text);
    rehash(image, relative);
    assert.throws(() => verifyCompilerImage(image), /duplicate JSON object key/);
    assert.equal(readFileSync(path, 'utf8'), text);
  }
  writeFileSync(path, original);
  rehash(image, relative);
  assert.equal(verifyCompilerImage(image).installedRustCommandReplaced, false);
}));

test('duplicate native manifest adapters refuse and clean only owned exports before recovery', t => withImage(t, (image, root, payload) => {
  const original = readFileSync(join(image, 'manifest.json'));
  const expected = JSON.parse(original);
  const duplicate = Buffer.from(JSON.stringify(expected).replace('"formatVersion":3', '"formatVersion":0,"formatVersion":3'));
  assert.deepEqual(JSON.parse(duplicate), expected);
  for (const kind of ['manifestWriter', 'manifestPublisher']) {
    const output = join(root, `duplicate-${kind}`);
    const adapter = bytes => kind === 'manifestWriter' ? () => bytes : destination => {
      publishFixtureFile(join(destination, 'manifest.json'), bytes, 0o600);
    };
    assert.throws(() => writeCompilerImage(output, { ...payload, [kind]: adapter(duplicate) }), /duplicate JSON object key/);
    assert.equal(existsSync(output), false);
    assert.deepEqual(readFileSync(join(image, 'manifest.json')), original);
    writeCompilerImage(output, { ...payload, [kind]: adapter(original) });
    assert.deepEqual(verifyCompilerImage(output), expected);
    assert.deepEqual(readFileSync(join(output, 'manifest.json')), original);
  }
}));

test('self-consistently rehashed image text must still be valid UTF-8', t => {
  const reportPath = 'share/bootstrap-verification.json';
  for (const [path, field] of [
    ['share/native-entry.c', 'entryCSha256'], ['share/compiler.ooxbc', 'entryArtifactSha256'],
    ['src/oox-native.oox', 'entrySourceSha256'], ['src/compiler/ooxc.oox', 'compilerSourceSha256'],
    ['src/runtime/native-c.oox', 'backendSourceSha256'],
    ['src/runtime/json-string-codec.oox', 'codecSourceSha256'], ['bin/oox', null], [reportPath, null],
  ]) {
    withImage(t, image => {
      if (path !== reportPath) {
        const bytes = Buffer.concat([readFileSync(join(image, path)), Buffer.from([255])]);
        writeFileSync(join(image, path), bytes);
        rehash(image, path);
        const report = JSON.parse(readFileSync(join(image, reportPath)));
        if (field) report[field] = sha(bytes);
        if (path === 'share/compiler.ooxbc') report.entryArtifactBytes = bytes.length;
        writeFileSync(join(image, reportPath), JSON.stringify(report));
      } else {
        const report = JSON.parse(readFileSync(join(image, reportPath)));
        report.notes = 'x';
        const bytes = Buffer.from(JSON.stringify(report));
        bytes[bytes.indexOf(Buffer.from('"notes":"x"')) + 9] = 255;
        writeFileSync(join(image, reportPath), bytes);
      }
      rehash(image, reportPath);
      assert.throws(() => verifyCompilerImage(image), /encoded data was not valid/);
    });
  }
});

test('image text admits valid multibyte UTF-8 without constraining binary payloads', t => withImage(t, image => {
  const path = 'share/native-entry.c', reportPath = 'share/bootstrap-verification.json';
  const bytes = Buffer.concat([readFileSync(join(image, path)), Buffer.from('/* \u96ea */\n')]);
  writeFileSync(join(image, path), bytes);
  rehash(image, path);
  const report = JSON.parse(readFileSync(join(image, reportPath)));
  report.entryCSha256 = sha(bytes);
  report.notes = '\u96ea';
  writeFileSync(join(image, reportPath), JSON.stringify(report));
  rehash(image, reportPath);
  writeFileSync(join(image, 'bin/oox-native'), Buffer.from([255, 128, 0, 254]));
  rehash(image, 'bin/oox-native');
  verifyCompilerImage(image);
}));

test('rehashed source still must match bootstrap evidence', t => withImage(t, image => {
  const path = 'src/compiler/ooxc.oox';
  writeFileSync(join(image, path), 'tampered compiler');
  rehash(image, path);
  assert.throws(() => verifyCompilerImage(image), /source evidence differs/);
}));

test('rehashed same-size IR still must match bootstrap evidence', t => withImage(t, image => {
  const path = 'share/compiler.ooxbc';
  const bytes = readFileSync(join(image, path));
  bytes[bytes.length - 2] ^= 1;
  writeFileSync(join(image, path), bytes);
  rehash(image, path);
  assert.throws(() => verifyCompilerImage(image), /IR evidence differs/);
}));

for (const [name, mutate] of [
  ['failed regeneration', report => { report.exactNativeRegeneration = false; }],
  ['wrong architecture', report => { report.architecture = 'invalid'; }],
  ['failed stage', report => { report.resources[0].exitCode = 1; }],
  ['timed out stage', report => { report.resources[0].timedOut = true; }],
  ['missing stages', report => { report.resources.pop(); }],
]) {
  test(`compiler image rejects rehashed report with ${name}`, t => withImage(t, (image, root, payload) => {
    mutate(payload.report);
    writeFileSync(join(image, 'share/bootstrap-verification.json'), JSON.stringify(payload.report));
    rehash(image, 'share/bootstrap-verification.json');
    assert.throws(() => verifyCompilerImage(image));
  }));
}

for (const path of ['../../outside', '/tmp/outside', 'unknown', 'bin/oox-native']) {
  test(`compiler image rejects unexpected or duplicate path ${path}`, t => withImage(t, image => {
    changeManifest(image, manifest => { manifest.files[0].path = path; });
    assert.throws(() => verifyCompilerImage(image), /unexpected\/duplicate image paths/);
  }));
}

for (const path of ['bin', 'src/compiler', 'bin/oox-native', 'manifest.json']) {
  test(`compiler image rejects symlink at ${path}`, t => withImage(t, (image, root) => {
    const target = join(root, 'target');
    writeFileSync(target, 'untouched');
    rmSync(join(image, path), { recursive: true, force: true });
    symlinkSync(target, join(image, path));
    assert.throws(() => verifyCompilerImage(image), /not a regular/);
    assert.equal(readFileSync(target, 'utf8'), 'untouched');
  }));
}

test('compiler image bounds manifest reads and refuses malformed UTF-8', t => {
  withImage(t, image => {
    fs.truncateSync(join(image, 'manifest.json'), 2 * 1024 * 1024 + 1);
    assert.throws(() => verifyCompilerImage(image), /invalid evidence file/);
  });
  withImage(t, image => {
    const path = join(image, 'manifest.json');
    const bytes = readFileSync(path);
    bytes[bytes.indexOf(Buffer.from('objective-oxide-native-compiler'))] = 255;
    writeFileSync(path, bytes);
    assert.throws(() => verifyCompilerImage(image), /encoded data was not valid/);
  });
});

test('compiler image enforces its aggregate snapshot byte budget', t => withImage(t, image => {
  for (const path of ['bin/oox-native', 'share/compiler.ooxbc']) {
    writeFileSync(join(image, path), Buffer.alloc(4 * 1024 * 1024));
    rehash(image, path);
  }
  assert.throws(() => verifyCompilerImage(image), /snapshot byte limit exceeded/);
}));

test('compiler image refuses hardlinked and set-ID manifest or payload reads', t => {
  for (const path of ['manifest.json', 'bin/oox-native']) {
    for (const kind of ['hardlink', 'set-id']) {
      withImage(t, (image, root) => {
        const source = join(image, path);
        if (kind === 'hardlink') fs.linkSync(source, join(root, 'extra-link'));
        else chmodSync(source, lstatSync(source).mode | 0o4000);
        assert.throws(() => verifyCompilerImage(image), /invalid evidence file/);
      });
    }
  }
});

test('compiler image refuses same-inode mutation during a checked payload read', t => withImage(t, image => {
  const source = join(image, 'bin/oox-native');
  const open = fs.openSync, read = fs.readSync;
  let targetDescriptor, mutated = false;
  t.mock.method(fs, 'openSync', (...args) => {
    const descriptor = open(...args);
    if (args[0] === source && typeof args[1] === 'number') targetDescriptor = descriptor;
    return descriptor;
  });
  t.mock.method(fs, 'readSync', (...args) => {
    const count = read(...args);
    if (args[0] === targetDescriptor && !mutated) {
      mutated = true;
      const descriptor = open(source, 'r+');
      try { fs.writeSync(descriptor, Buffer.from('changed'), 0, 7, 0); }
      finally { fs.closeSync(descriptor); }
      fs.utimesSync(source, 1, 1);
    }
    return count;
  });
  assert.throws(() => verifyCompilerImage(image), /evidence changed during read/);
  assert.equal(mutated, true);
}));

test('image executable permission is checked against admitted read metadata', t => {
  for (const path of ['bin/oox', 'bin/oox-native']) {
    withImage(t, image => {
      const source = join(image, path), inspect = fs.lstatSync, open = fs.openSync;
      let changed = false, opened = false;
      t.mock.method(fs, 'lstatSync', (...args) => {
        if (args[0] === source && args[1]?.bigint && !changed) {
          changed = true;
          chmodSync(source, 0o600);
        }
        return inspect(...args);
      });
      t.mock.method(fs, 'openSync', (...args) => {
        if (args[0] === source) opened = true;
        return open(...args);
      });
      assert.throws(() => verifyCompilerImage(image), /native entrypoint is not executable/);
      assert.equal(changed, true);
      assert.equal(opened, false, 'metadata rejection must precede payload open');
      t.mock.restoreAll();
      chmodSync(source, 0o755);
      verifyCompilerImage(image);
    });
  }
});

test('image refuses executable permission changes after read admission', t => withImage(t, image => {
  const source = join(image, 'bin/oox-native'), open = fs.openSync;
  let changed = false;
  t.mock.method(fs, 'openSync', (...args) => {
    if (args[0] === source && typeof args[1] === 'number') {
      changed = true;
      chmodSync(source, 0o600);
    }
    return open(...args);
  });
  assert.throws(() => verifyCompilerImage(image), /evidence changed before read/);
  assert.equal(changed, true);
}));

test('compiler image rejects a symlink root and nonexecutable entrypoint', t => withImage(t, (image, root) => {
  const alias = join(root, 'alias');
  symlinkSync(image, alias);
  assert.throws(() => verifyCompilerImage(alias), /not a regular/);
  chmodSync(join(image, 'bin/oox-native'), 0o644);
  assert.throws(() => verifyCompilerImage(image), /not executable/);
}));

test('compiler image never replaces existing directories or dangling symlinks', t => withImage(t, (image, root, payload) => {
  assert.throws(() => writeCompilerImage(image, payload), /already exists/);
  verifyCompilerImage(image);
  const dangling = join(root, 'dangling');
  symlinkSync(join(root, 'absent'), dangling);
  assert.throws(() => writeCompilerImage(dangling, payload), /already exists/);
  const existing = join(root, 'existing');
  mkdirSync(existing);
  writeFileSync(join(existing, 'marker'), 'untouched');
  assert.throws(() => writeCompilerImage(existing, payload), /already exists/);
  assert.equal(readFileSync(join(existing, 'marker'), 'utf8'), 'untouched');
}));

test('invalid evidence or missing payload fails before creating an image', t => withImage(t, (image, root, payload) => {
  const destination = join(root, 'invalid');
  payload.report.exactNativeEntryRegeneration = false;
  assert.throws(() => writeCompilerImage(destination, payload));
  assert.equal(existsSync(destination), false);
  payload.report.exactNativeEntryRegeneration = true;
  payload.sources.delete(imageSources[0]);
  assert.throws(() => writeCompilerImage(destination, payload), /missing image payload/);
  assert.equal(existsSync(destination), false);
}));
