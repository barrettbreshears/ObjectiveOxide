import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readCheckedFile } from './checked-file-read.mjs';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';
import { profileNativeBuilds } from './native-build-profile.mjs';

export function checkEntryBuilds(image, { profile = profileNativeBuilds, sanitized = false } = {}) {
  assert.equal(typeof sanitized, 'boolean', 'invalid entry sanitizer option');
  const manifest = verifyCompilerImage(image);
  assert.equal(manifest.formatVersion, 3, 'entry diagnostic requires image format 3');
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-entry-build-check-'));
  try {
    const snapshots = new Map();
    const paths = ['share/native-entry.c', 'share/compiler.ooxbc', ...imageSources.map(path => `src/${path}`)];
    for (const [index, path] of paths.entries()) {
      const declared = manifest.files.find(row => row.path === path);
      assert.ok(declared, 'missing entry diagnostic input');
      const bytes = readCheckedFile(join(image, path), declared.bytes);
      assert.equal(bytes.length, declared.bytes, 'entry input size changed');
      assert.equal(createHash('sha256').update(bytes).digest('hex'), declared.sha256, 'entry input digest changed');
      const snapshot = join(scratch, `input-${index}${path.endsWith('.c') ? '.c' : '.txt'}`);
      writeFileSync(snapshot, bytes, { mode: 0o600 });
      snapshots.set(path, { snapshot, bytes });
    }
    const checks = [
      { name: 'self-bytecode', args: ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
        '--config', 'compiler.input', 'oox-native.oox',
        ...imageSources.flatMap(path => ['--source', path, snapshots.get(`src/${path}`).snapshot])],
      expectedStdout: Buffer.concat([snapshots.get('share/compiler.ooxbc').bytes, Buffer.from('\n')]) },
      { name: 'self-lower', args: ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'lower',
        '--config', 'native.input', 'entry.ooxbc', '--source', 'entry.ooxbc', snapshots.get('share/compiler.ooxbc').snapshot],
      expectedStdout: snapshots.get('share/native-entry.c').bytes },
      { name: 'unsupported-mode', args: ['--config', 'compiler.mode', 'unsupported',
        '--source', 'oox-native.oox', snapshots.get('src/oox-native.oox').snapshot],
        expectedStdout: Buffer.from('compiler-error\nunsupported native compiler mode\n') },
    ];
    const report = { diagnosticOnly: true, nativeBootstrapAccepted: false, productionAccepted: false,
      profiles: [] };
    const optimizations = sanitized ? ['O1'] : ['O2', 'O1'];
    for (const optimization of optimizations) {
      const measured = profile([snapshots.get('share/native-entry.c').snapshot], {
        optimization, toolResolution: process.platform === 'linux' ? 'linux-system-prefix' : 'default', checks, sanitized });
      report.profiles.push(measured);
      if (!measured.success) break;
    }
    report.success = report.profiles.length === optimizations.length && report.profiles.every(row => row.success);
    return report;
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const args = process.argv.slice(2);
  const sanitized = args[0] === '--sanitized';
  assert.ok(((sanitized && args.length === 2) || (!sanitized && args.length === 1))
    && !args[sanitized ? 1 : 0].startsWith('--'),
    'usage: node native-entry-build-check.mjs [--sanitized] <trusted-image>');
  const report = checkEntryBuilds(resolve(args[sanitized ? 1 : 0]), { sanitized });
  console.log(JSON.stringify(report, null, 2));
  if (!report.success) process.exitCode = 1;
}
