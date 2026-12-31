import assert from 'node:assert/strict';
import test from 'node:test';
import { checkLinkedScopeReport } from './compiler-source-scopes.mjs';
import { entryInventoryDigest } from './native-package-entry-results.mjs';

const order = ['main.oox', 'lib.oox'];
const header = { kind: 'native-package-linked-admission', formatVersion: 1 };
const encode = report => Buffer.from(JSON.stringify(report) + '\n');
function accepted() {
  const inventory = { kind: 'native-package-linked-inventory', formatVersion: 1, linkedSetCount: 1,
    importInventorySha256: 'a'.repeat(64), sets: { 'linked/0': { order: order.join('\n'), sourceCount: 2, tokenBytes: 194 } } };
  return { ...header, valid: true, error: '', linkedCompilerChecksExecuted: true, linkedTypecheckExecuted: false,
    packageTypecheckExecuted: false, defaultRustHostRemoved: false, inventory, inventorySha256: entryInventoryDigest(inventory) };
}

test('check linked membership and order even when the inventory hash is valid', () => {
  const report = accepted();
  assert.deepEqual(checkLinkedScopeReport(encode(report), order).order, order);
  assert.throws(() => checkLinkedScopeReport(encode(report), [...order].reverse()));
  report.inventory.sets['linked/0'].sourceCount = 1;
  report.inventorySha256 = entryInventoryDigest(report.inventory);
  assert.throws(() => checkLinkedScopeReport(encode(report), order));
});

test('reject skipped checks, stale inventory and excessive claims of coverage', () => {
  for (const change of [{ linkedCompilerChecksExecuted: false }, { linkedTypecheckExecuted: true },
    { packageTypecheckExecuted: true }, { inventorySha256: '0'.repeat(64) }]) {
    assert.throws(() => checkLinkedScopeReport(encode({ ...accepted(), ...change }), order));
  }
});

test('only the expected diagnostic without a partial inventory counts as a refusal', () => {
  const error = 'linked/0: duplicate declaration main';
  const rejected = { ...header, valid: false, error };
  assert.equal(checkLinkedScopeReport(encode(rejected), order, error).native, error);
  const ambiguous = encode(rejected).toString().replace('"valid":false', '"valid":true,"valid":false');
  assert.throws(() => checkLinkedScopeReport(Buffer.from(ambiguous), order, error), /duplicate JSON object key/);
  assert.throws(() => checkLinkedScopeReport(encode(rejected), order));
  assert.throws(() => checkLinkedScopeReport(encode(accepted()), order, error));
  assert.throws(() => checkLinkedScopeReport(encode({ ...rejected, inventory: {} }), order, error));
  assert.throws(() => checkLinkedScopeReport(encode({ ...rejected, error: 'compiler-error' }), order, error));
});
