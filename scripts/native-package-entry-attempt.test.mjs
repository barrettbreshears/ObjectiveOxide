import assert from 'node:assert/strict';
import { test } from 'node:test';
import { classifyEntryAttempt } from './native-package-entry-attempt.mjs';
import { entryInventoryDigest, validateSourcePaths } from './native-package-entry-results.mjs';
function report() {
  const inventory = {kind:'native-package-entry-check-inventory',formatVersion:1,entry:'a.oox',
    order:'a.oox',sourceCount:1,sourceBytes:1,tokenBytes:1,sourceSha256:{'a.oox':'a'.repeat(64)}};
  return {kind:'native-package-entry-check',formatVersion:1,valid:true,error:'',inventory,
    inventorySha256:entryInventoryDigest(inventory),entryCompilerChecksExecuted:true,entryGraphAdmissionVerified:false,
    entryTypecheckExecuted:false,packageTypecheckExecuted:false,defaultRustHostRemoved:false};
}
const result = value => ({status:0,signal:null,stdout:Buffer.from(JSON.stringify(value)+'\n'),stderr:Buffer.alloc(0)});
const malformedPaths = ['bad\ud800.oox', 'bad\udfff.oox', 'dir\ud800/a.oox', 'dir\udfff/a.oox', 'paired\ud83d\ude00\ud800.oox'];
test('logical source paths reject lossy UTF-8 aliases without normalizing valid Unicode', () => {
  const alias = 'bad\ufffd.oox';
  assert.ok(Buffer.from(malformedPaths[0]).equals(Buffer.from(alias)));
  for (const path of malformedPaths) assert.throws(() => validateSourcePaths([path], 'test paths'), /unsafe logical source path/);
  const valid = [alias, 'paired\ud83d\ude00.oox', 'accent\u00e9.oox', 'accent\u0065\u0301.oox'];
  assert.deepEqual(validateSourcePaths(valid, 'test paths'), valid);
});
for (const path of malformedPaths) test(`rejects JSON-escaped ill-formed entry path ${JSON.stringify(path)}`, () => {
  const value = report();
  value.inventory.entry = path;
  value.inventory.order = path;
  value.inventory.sourceSha256 = { [path]: 'a'.repeat(64) };
  value.inventorySha256 = entryInventoryDigest(value.inventory);
  const capture = result(value);
  assert.ok(Buffer.from(capture.stdout.toString('utf8')).equals(capture.stdout));
  const attempt = classifyEntryAttempt(path, capture);
  assert.equal(attempt.status, 'invalid-output');
  assert.equal(attempt.diagnostic, 'invalid accepted source paths');
  assert.equal(attempt.report, undefined);
});
test('accepts valid replacement characters, paired surrogates and distinct normalization forms', () => {
  for (const path of ['bad\ufffd.oox', 'paired\ud83d\ude00.oox', 'accent\u00e9.oox', 'accent\u0065\u0301.oox']) {
    const value = report();
    value.inventory.entry = path;
    value.inventory.order = path;
    value.inventory.sourceSha256 = { [path]: 'a'.repeat(64) };
    value.inventorySha256 = entryInventoryDigest(value.inventory);
    assert.equal(classifyEntryAttempt(path, result(value)).status, 'accepted');
  }
});
test('classifies accepted output but leaves snapshot binding to the verifier', () => {
  const accepted = report(), attempt = classifyEntryAttempt('a.oox',result(accepted));
  assert.equal(attempt.status,'accepted'); assert.deepEqual(attempt.report,accepted);
});
test('duplicate decoded keys cannot shadow accepted entry fields or inventory', () => {
  const value = report(), clean = JSON.stringify(value);
  for (const text of [
    clean.replace('"valid":true', '"valid":false,"valid":true'),
    clean.replace('"valid":true', '"v\\u0061lid":false,"valid":true'),
    clean.replace('"sourceCount":1', '"sourceCount":2,"sourceCount":1'),
    clean.replace('"a.oox":"', `"a.oox":"${'b'.repeat(64)}","a.oox":"`),
  ]) {
    assert.deepEqual(JSON.parse(text), value);
    const capture = { ...result(value), stdout: Buffer.from(text + '\n') };
    const original = Buffer.from(capture.stdout);
    const attempt = classifyEntryAttempt('a.oox', capture);
    assert.equal(attempt.status, 'invalid-output');
    assert.equal(attempt.diagnostic, 'malformed JSON report');
    assert.equal(attempt.report, undefined);
    assert.equal(attempt.inventorySha256, undefined);
    assert.deepEqual(capture.stdout, original);
  }
  assert.equal(classifyEntryAttempt('a.oox', result(value)).status, 'accepted');
});
test('duplicate semantic rejection fields are malformed output, not trusted compiler diagnostics', () => {
  const text = '{"kind":"native-package-entry-check","formatVersion":1,"valid":false,"error":"credential-sentinel","error":"rejected"}';
  const attempt = classifyEntryAttempt('a.oox', { ...result(report()), stdout: Buffer.from(text) });
  assert.equal(attempt.status, 'invalid-output');
  assert.equal(attempt.diagnostic, 'malformed JSON report');
  assert.equal(attempt.report, undefined);
  assert.equal(classifyEntryAttempt('a.oox', result({kind:'native-package-entry-check',formatVersion:1,valid:false,error:'rejected'})).status, 'compiler-rejected');
});
test('classifies semantic rejection without accepted inventory', () => {
  const attempt = classifyEntryAttempt('a.oox',result({kind:'native-package-entry-check',formatVersion:1,valid:false,error:'unknown linked function missing'}));
  assert.equal(attempt.status,'compiler-rejected'); assert.equal(attempt.report,undefined);
});
for (const [name,change] of [
  ['wrong root',r => {r.inventory.entry='b.oox';}],
  ['wrong inventory kind',r => {r.inventory.kind='other';}],
  ['wrong version',r => {r.formatVersion=2;}],
  ['invalid digest',r => {r.inventorySha256='0'.repeat(64);}],
  ['overclaimed graph validation',r => {r.entryGraphAdmissionVerified=true;}],
  ['overclaimed typecheck',r => {r.entryTypecheckExecuted=true;}],
  ['Rust-removal claim',r => {r.defaultRustHostRemoved=true;}],
  ['missing inventory',r => {delete r.inventory;}],
  ['nonboolean validity',r => {r.valid='true';}],
]) test(`rejects ${name}`, () => {const r=report(); change(r); assert.equal(classifyEntryAttempt('a.oox',result(r)).status,'invalid-output');});
for (const [name,raw,status] of [
  ['nonzero exit',{status:1,stderr:Buffer.from('native-error: instruction budget exceeded')},'process-failed'],
  ['signal',{signal:'SIGABRT'},'process-failed'],
  ['timeout',{error:{code:'ETIMEDOUT',message:'deadline exceeded'}},'timeout'],
  ['spawn error',{error:{code:'ENOENT',message:'missing executable'}},'process-failed'],
  ['stderr warning',{stderr:Buffer.from('warning')},'invalid-output'],
  ['empty output',{stdout:Buffer.alloc(0)},'invalid-output'],
  ['malformed JSON',{stdout:Buffer.from('{')},'invalid-output'],
  ['multiple reports',{stdout:Buffer.from('{}\n{}\n')},'invalid-output'],
  ['invalid UTF-8',{stdout:Buffer.from([0xff])},'invalid-output'],
]) test(`classifies ${name} without treating it as success`, () => {
  assert.equal(classifyEntryAttempt('a.oox',{...result(report()),...raw}).status,status);
});
test('malformed semantic rejection is not a compiler diagnostic', () => {
  assert.equal(classifyEntryAttempt('a.oox',result({kind:'native-package-entry-check',formatVersion:1,valid:false,error:'',inventory:{}})).status,'invalid-output');
});
test('bounds native failure diagnostics', () => {
  assert.equal(classifyEntryAttempt('a.oox',{status:1,stderr:Buffer.from('x'.repeat(9999))}).diagnostic.length,2048);
});
for (const [field, fragment, diagnostic] of [
  ['order', '"order":"a.oox"', 'invalid accepted inventory'],
  ['sourceCount', '"sourceCount":1', 'invalid accepted inventory'],
  ['sourceBytes', '"sourceBytes":1', 'invalid accepted inventory'],
  ['tokenBytes', '"tokenBytes":1', 'invalid accepted inventory'],
  ['source hash', `"a.oox":"${'a'.repeat(64)}"`, 'invalid accepted source inventory'],
]) test(`rejects deeply nested ${field} before recursive digest canonicalization`, () => {
  const nested = '['.repeat(12000) + '0' + ']'.repeat(12000);
  const json = JSON.stringify(report());
  assert.equal(json.split(fragment).length, 2);
  const key = fragment.slice(0, fragment.indexOf(':') + 1);
  const stdout = Buffer.from(json.replace(fragment, key + nested));
  assert.ok(stdout.length < 2 * 1024 * 1024);
  assert.doesNotThrow(() => JSON.parse(stdout.toString()));
  const attempt = classifyEntryAttempt('a.oox', { status: 0, signal: null, stdout, stderr: Buffer.alloc(0) });
  assert.equal(attempt.status, 'invalid-output');
  assert.equal(attempt.diagnostic, diagnostic);
  assert.equal(attempt.report, undefined);
});
for (const [name, change] of [
  ['missing stdout', r => { delete r.stdout; }],
  ['missing stderr', r => { delete r.stderr; }],
  ['text stdout', r => { r.stdout = r.stdout.toString(); }],
  ['text stderr', r => { r.stderr = ''; }],
  ['missing signal', r => { delete r.signal; }],
  ['non-null false signal', r => { r.signal = false; }],
  ['oversized capture', r => { r.stdout = Buffer.alloc(2 * 1024 * 1024 + 1, 32); }],
]) test(`rejects malformed successful capture: ${name}`, () => {
  const captured = result(report()); change(captured);
  assert.equal(classifyEntryAttempt('a.oox',captured).status,'invalid-output');
});
for (const [name, change] of [
  ['overclaimed production acceptance', r => { r.productionAccepted = true; }],
  ['extra report field', r => { r.debug = 'unexpected'; }],
  ['extra inventory field', r => { r.inventory.debug = true; }],
  ['missing order', r => { delete r.inventory.order; }],
  ['non-string order', r => { r.inventory.order = ['a.oox']; }],
  ['duplicate order', r => { r.inventory.order = 'a.oox\na.oox'; r.inventory.sourceCount = 2; }],
  ['unsafe source', r => { r.inventory.order = '../a.oox'; }],
  ['wrong final root', r => { r.inventory.order = 'a.oox\nb.oox'; r.inventory.sourceCount = 2; r.inventory.sourceSha256['b.oox'] = 'b'.repeat(64); }],
  ['missing source hash', r => { r.inventory.sourceSha256 = {}; }],
  ['extra source hash', r => { r.inventory.sourceSha256['b.oox'] = 'b'.repeat(64); }],
  ['malformed source hash', r => { r.inventory.sourceSha256['a.oox'] = 'invalid'; }],
  ['array source hashes', r => { r.inventory.sourceSha256 = []; }],
  ['negative bytes', r => { r.inventory.sourceBytes = -1; }],
  ['oversized source bytes', r => { r.inventory.sourceBytes = 4194305; }],
  ['zero token bytes', r => { r.inventory.tokenBytes = 0; }],
  ['oversized token bytes', r => { r.inventory.tokenBytes = 4194305; }],
  ['zero source count', r => { r.inventory.sourceCount = 0; }],
  ['wrong source count', r => { r.inventory.sourceCount = 2; }],
  ['oversized source count', r => { r.inventory.sourceCount = 256; }],
]) test(`rejects digest-consistent malformed acceptance: ${name}`, () => {
  const value = report(); change(value); value.inventorySha256 = entryInventoryDigest(value.inventory);
  assert.equal(classifyEntryAttempt('a.oox',result(value)).status,'invalid-output');
});
test('source hash membership cannot collide through comma-joined key names', () => {
  const value = report();
  value.inventory.entry = 'z.oox'; value.inventory.order = 'a,b\nc\nz.oox'; value.inventory.sourceCount = 3;
  value.inventory.sourceSha256 = {'a':'a'.repeat(64),'b,c':'b'.repeat(64),'z.oox':'c'.repeat(64)};
  value.inventorySha256 = entryInventoryDigest(value.inventory);
  assert.equal(classifyEntryAttempt('z.oox',result(value)).status,'invalid-output');
});
test('fractional inventory values cannot be promoted through invalid digest input', () => {
  const value = report(); value.inventory.sourceBytes = 1.5;
  assert.equal(classifyEntryAttempt('a.oox',result(value)).status,'invalid-output');
});
test('admits valid multi-source shape but still does not authenticate source snapshots', () => {
  const value = report();
  value.inventory.order = 'shared.oox\na.oox'; value.inventory.sourceCount = 2;
  value.inventory.sourceBytes = 4194304; value.inventory.tokenBytes = 4194304;
  value.inventory.sourceSha256['shared.oox'] = 'b'.repeat(64);
  value.inventorySha256 = entryInventoryDigest(value.inventory);
  assert.equal(classifyEntryAttempt('a.oox',result(value)).status,'accepted');
});
