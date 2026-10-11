import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { bootstrapProgress } from './native-bootstrap-progress.mjs';

test('partial bootstrap files are diagnostic, never accepted stages', () => {
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-progress-'));
  try {
    writeFileSync(join(scratch, 'seed-compiler'), 'partial');
    writeFileSync(join(scratch, 'artifact'), '');
    writeFileSync(join(scratch, 'rebuilt.c'), 'partial');
    mkdirSync(join(scratch, 'rebuilt'));
    symlinkSync(join(scratch, 'artifact'), join(scratch, 'linked'));
    const result = bootstrapProgress(scratch, [
      { stage: 'compile', output: 'artifact', build: 'rebuilt' },
      { stage: 'lower', output: 'linked', build: '' },
      { stage: 'execute', output: 'missing', build: '' },
    ]);
    assert.equal(result.diagnosticOnly, true);
    assert.equal(result.stageAcceptanceEstablished, false);
    assert.deepEqual(result.seedFilesPresent.map(row => row.present), [true, false]);
    assert.deepEqual(result.stages, [
      { index: 0, stage: 'compile', outputPublished: true, buildSourcePublished: true, buildFilePresent: false },
      { index: 1, stage: 'lower', outputPublished: false },
      { index: 2, stage: 'execute', outputPublished: false },
    ]);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});

test('inspection failures do not mask the original bootstrap failure', () => {
  const result = bootstrapProgress('/unused', [{ stage: 'compile', output: 'artifact', build: '' }],
    () => { throw new Error('permission denied'); });
  assert.equal(result.stages[0].outputPublished, false);
  assert.equal(result.stageAcceptanceEstablished, false);
});
