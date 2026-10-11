import assert from 'node:assert/strict';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

for (const script of ['native-process-admission-smoke.mjs', 'native-process-smoke.mjs']) {
for (const kind of ['missing', 'unverified']) {
  test(`${script} rejects ${kind} image before invoking its compiler`, t => {
    const root = mkdtempSync(join(tmpdir(), 'oxide-admission-image-unit-'));
    t.after(() => rmSync(root, { recursive: true, force: true }));
    const image = join(root, 'image');
    const marker = join(root, 'compiler-executed');
    if (kind === 'unverified') {
      mkdirSync(join(image, 'bin'), { recursive: true });
      writeFileSync(join(image, 'bin', 'oox'), `#!/bin/sh\n: > '${marker}'\nexit 99\n`, { mode: 0o700 });
    }
    const result = spawnSync(process.execPath, [new URL(`./${script}`, import.meta.url).pathname, image], {
      encoding: 'utf8', timeout: 3000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.notEqual(result.stderr, '');
    assert.equal(existsSync(marker), false);
  });
}
}
