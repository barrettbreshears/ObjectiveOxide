import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { loadPipelineImagePayloads } from './native-pipeline-image-payloads.mjs';
import { readCheckedFile } from './checked-file-read.mjs';

// Use a private, fresh scratch directory owned by the caller. This checks
// local inputs against a supplied receipt. It does not authenticate a build.
export function stageLocalLauncher(scratch, directory, receiptSha256) {
  const sourceRoot = fileURLToPath(new URL('..', import.meta.url));
  const { payloads } = loadPipelineImagePayloads(directory, receiptSha256, { sourceRoot });
  const bin = join(scratch, 'bin');
  mkdirSync(bin, { mode: 0o700 });
  for (const stage of ['oox-native', 'oox-capture', 'oox-body', 'oox-backend']) {
    writeFileSync(join(bin, stage), payloads.get('bin/' + stage), { mode: 0o700, flag: 'wx' });
  }
  const launcher = join(bin, 'oox');
  const script = readCheckedFile(join(sourceRoot, 'scripts/native-pipeline-launcher.sh'), 8388608);
  writeFileSync(launcher, script, { mode: 0o700, flag: 'wx' });
  return launcher;
}
