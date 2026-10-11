import assert from 'node:assert/strict';
import fs from 'node:fs';
import { basename, dirname, isAbsolute, join, relative, resolve, sep } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { readEvidenceFile } from './linux-native-evidence.mjs';

export function archiveCompilerImage(image, destination, { run = spawnSync } = {}) {
  image = resolve(image);
  destination = resolve(destination);
  const within = relative(image, destination);
  assert.ok(isAbsolute(within) || within === '..' || within.startsWith(`..${sep}`),
    'archive destination must be outside the image');
  try {
    fs.lstatSync(destination);
    assert.fail('archive destination already exists');
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
  const manifest = verifyCompilerImage(image);
  const resolvedWithin = relative(fs.realpathSync(image),
    join(fs.realpathSync(dirname(destination)), basename(destination)));
  assert.ok(isAbsolute(resolvedWithin) || resolvedWithin === '..' || resolvedWithin.startsWith(`..${sep}`),
    'resolved archive destination must be outside the image');
  const scratch = fs.mkdtempSync(join(dirname(destination), '.oxide-image-archive-'));
  try {
    const snapshotRoot = join(scratch, 'snapshot');
    fs.mkdirSync(snapshotRoot, { mode: 0o700 });
    const snapshot = join(snapshotRoot, basename(image));
    const rootMode = fs.lstatSync(image).mode & 0o777;
    fs.mkdirSync(snapshot, { mode: rootMode });
    fs.chmodSync(snapshot, rootMode);
    for (const directory of ['bin', 'share', 'src', 'src/compiler', 'src/runtime']) {
      const mode = fs.lstatSync(join(image, directory)).mode & 0o777;
      const path = join(snapshot, directory);
      fs.mkdirSync(path, { mode });
      fs.chmodSync(path, mode);
    }
    const manifestBytes = readEvidenceFile(join(image, 'manifest.json'), 2 * 1024 * 1024);
    assert.deepEqual(JSON.parse(manifestBytes.toString('utf8')), manifest, 'image manifest changed before snapshot');
    for (const record of [...manifest.files, { path: 'manifest.json', bytes: manifestBytes.length }]) {
      const source = join(image, record.path), target = join(snapshot, record.path);
      const bytes = record.path === 'manifest.json' ? manifestBytes : readEvidenceFile(source, record.bytes);
      const mode = fs.lstatSync(source).mode & 0o777;
      fs.writeFileSync(target, bytes, { flag: 'wx', mode });
      fs.chmodSync(target, mode);
    }
    assert.deepEqual(verifyCompilerImage(snapshot), manifest, 'image snapshot differs');
    const staged = join(scratch, 'image.tar');
    const result = run('/usr/bin/tar', ['-cf', staged, '-C', snapshotRoot, '--', basename(image)], {
      timeout: 120000, maxBuffer: 65536, shell: false, stdio: ['ignore', 'pipe', 'pipe'],
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, `native image archive failed: ${result.stderr?.toString() ?? ''}`);
    assert.equal(result.signal ?? null, null, 'native image archive interrupted');
    const stat = fs.lstatSync(staged);
    assert.ok(stat.isFile() && stat.nlink === 1 && stat.size > 0, 'invalid native image archive');
    fs.chmodSync(staged, 0o600);
    // Linking publishes a complete archive without replacing an existing destination.
    fs.linkSync(staged, destination);
    return { archive: destination, bytes: stat.size, platform: manifest.platform,
      architecture: manifest.architecture, productionAccepted: false };
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    assert.equal(process.argv.length, 4, 'usage: archive-native-compiler-image.mjs <image-directory> <new-archive>');
    process.stdout.write(`${JSON.stringify(archiveCompilerImage(...process.argv.slice(2)))}\n`);
  } catch (error) {
    process.stderr.write(`${error.message}\n`);
    process.exitCode = 1;
  }
}
