import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { test } from 'node:test';
import { entryInventoryDigest, verifyEntryResults } from './native-package-entry-results.mjs';
const sha = bytes => createHash('sha256').update(bytes).digest('hex');
function fixture() {
  const manifestBytes = Buffer.from('application "a.oox"\nexample "b.oox"\nlibrary "lib.oox"');
  const snapshots = new Map([['a.oox',Buffer.from('import "lib.oox"; fn main() {}')],['b.oox',Buffer.from('fn main() {}')],['lib.oox',Buffer.from('fn helper() {}')]]);
  const plan = {valid:true,graph:{sources:[...snapshots.keys()],linkedSources:[],entrySources:['a.oox','b.oox'],sourceRoles:{'a.oox':'application','b.oox':'example','lib.oox':'library'}}};
  const report = (kind,inventory) => ({kind:`native-package-${kind}-admission`,formatVersion:1,valid:true,error:'',inventory:{kind:`native-package-${kind}-inventory`,formatVersion:1,...inventory}});
  const sourceAdmission = report('source',{manifestSha256:sha(manifestBytes),paths:[...snapshots.keys()],sourceCount:3,
    totalBytes:[...snapshots.values()].reduce((sum,b) => sum+b.length,0),
    sourceBytes:Object.fromEntries([...snapshots].map(([p,b]) => [p,b.length])),sourceSha256:Object.fromEntries([...snapshots].map(([p,b]) => [p,sha(b)]))});
  const importAdmission = report('import',{imports:{'a.oox':'lib.oox','b.oox':'','lib.oox':''},scopeRoots:{},scopeOrder:{}});
  const graphAdmission = report('entry',{imports:{...importAdmission.inventory.imports},entryCount:2,entries:{
    'a.oox':{role:'application',order:'lib.oox\na.oox',sourceCount:2},'b.oox':{role:'example',order:'b.oox',sourceCount:1}}});
  Object.assign(graphAdmission,{entryGraphsResolved:true,entryCompilerChecksExecuted:false,entryTypecheckExecuted:false,packageTypecheckExecuted:false,defaultRustHostRemoved:false});
  const entryChecks = ['a.oox','b.oox'].map(entry => {
    const order = graphAdmission.inventory.entries[entry].order.split('\n');
    return {kind:'native-package-entry-check',formatVersion:1,valid:true,error:'',entryCompilerChecksExecuted:true,entryGraphAdmissionVerified:false,
      entryTypecheckExecuted:false,packageTypecheckExecuted:false,defaultRustHostRemoved:false,
      inventory:{kind:'native-package-entry-check-inventory',formatVersion:1,entry,order:order.join('\n'),sourceCount:order.length,tokenBytes:100,
        sourceBytes:order.reduce((sum,p) => sum+snapshots.get(p).length,0),sourceSha256:Object.fromEntries(order.map(p => [p,sha(snapshots.get(p))]))}};
  });
  const f = {manifestBytes,snapshots,plan,sourceAdmission,importAdmission,graphAdmission,entryChecks}; seal(f); return f;
}
function seal(f) {
  f.sourceAdmission.inventorySha256 = entryInventoryDigest(f.sourceAdmission.inventory);
  f.importAdmission.inventory.sourceInventorySha256 = f.sourceAdmission.inventorySha256;
  f.importAdmission.inventorySha256 = entryInventoryDigest(f.importAdmission.inventory);
  f.graphAdmission.inventory.importInventorySha256 = f.importAdmission.inventorySha256;
  f.graphAdmission.inventorySha256 = entryInventoryDigest(f.graphAdmission.inventory);
  for (const report of f.entryChecks) report.inventorySha256 = entryInventoryDigest(report.inventory);
}
test('complete chain binds snapshots without claiming native ownership or production', () => {
  const f = fixture(), before = JSON.stringify(f), result = verifyEntryResults(f);
  assert.equal(result.checkedEntryCount,2); assert.equal(result.completeEntryCoverage,true);
  assert.equal(result.entryCompilerChecksExecuted,true); assert.equal(result.verificationRuntime,'node');
  for (const flag of ['authenticatedProvenance','entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved','productionAccepted']) assert.equal(result[flag],false);
  assert.equal(result.inventorySha256,entryInventoryDigest(result.inventory)); assert.equal(JSON.stringify(f),before);
});
test('partial evidence rejects by default and explicitly lists pending entries', () => {
  const f = fixture(); f.entryChecks.pop(); assert.throws(() => verifyEntryResults(f),/coverage incomplete/);
  const result = verifyEntryResults({...f,requireComplete:false});
  assert.deepEqual(result.inventory.pendingEntries,['b.oox']); assert.equal(result.checkedEntryCount,1);
  assert.equal(result.completeEntryCoverage,false); assert.equal(result.entryCompilerChecksExecuted,false);
});

for (const [label, target, field, value] of [
  ['production claim', 'report', 'productionAccepted', true],
  ['authentication claim', 'report', 'authenticatedProvenance', true],
  ['unknown report field', 'report', 'futureMetadata', 'not version 1'],
  ['false extra claim', 'report', 'productionAccepted', false],
  ['inventory claim', 'inventory', 'entryTypecheckExecuted', true],
  ['prototype-named inventory field', 'inventory', '__proto__', 'extra'],
]) test(`rejects resealed entry ${label}`, () => {
  const f = fixture();
  const object = target === 'report' ? f.entryChecks[0] : f.entryChecks[0].inventory;
  Object.defineProperty(object, field, { value, enumerable: true });
  seal(f);
  assert.throws(() => verifyEntryResults(f), /entry (report|inventory) keys differ/);
});
test('empty entries are not compiler execution', () => {
  const f = fixture(); f.plan.graph.entrySources=[]; f.graphAdmission.inventory.entries={}; f.graphAdmission.inventory.entryCount=0;
  f.graphAdmission.entryGraphsResolved=false; f.entryChecks=[]; seal(f);
  assert.equal(verifyEntryResults(f).entryCompilerChecksExecuted,false);
});
test('canonical hashing uses UTF-8 key order and handles prototype-named JSON keys', () => {
  const a = JSON.parse('{"__proto__":"safe","constructor":1,"z":2,"a":3}');
  const b = JSON.parse('{"a":3,"z":2,"constructor":1,"__proto__":"safe"}');
  assert.equal(entryInventoryDigest(a),entryInventoryDigest(b));
  assert.equal(entryInventoryDigest({'2':'two','10':'ten'}),sha('{"10":"ten","2":"two"}'));
  assert.equal(entryInventoryDigest({'\u{10000}':1,'\ue000':2}),sha('{"\ue000":2,"\u{10000}":1}'));
  assert.throws(() => entryInventoryDigest({n:NaN}),/invalid JSON value/);
});
test('inventory hashing accepts exact canonical byte ceiling and refuses oversized output', () => {
  const limit = 2 * 1024 * 1024, value = 'x'.repeat(limit - 2);
  assert.equal(entryInventoryDigest(value), sha(JSON.stringify(value)));
  for (const oversized of [value + 'x', 'x'.repeat(limit + 1), '\0'.repeat(limit / 2),
    { ['x'.repeat(limit + 1)]: 0 }, ['x'.repeat(limit / 2), 'x'.repeat(limit / 2)]]) {
    assert.throws(() => entryInventoryDigest(oversized), /inventory byte limit exceeded/);
  }
  assert.equal(entryInventoryDigest({ok:true}), sha('{"ok":true}'));
});
test('inventory hashing bounds nesting and refuses cycles without stack exhaustion', () => {
  let value = 0;
  for (let depth = 0; depth < 64; depth++) value = [value];
  assert.equal(entryInventoryDigest(value), sha(JSON.stringify(value)));
  assert.throws(() => entryInventoryDigest([value]), /inventory depth limit exceeded/);
  const cyclic = {}; cyclic.self = cyclic;
  assert.throws(() => entryInventoryDigest(cyclic), /inventory depth limit exceeded/);
  let deep = 0;
  for (let depth = 0; depth < 12000; depth++) deep = {next:deep};
  assert.throws(() => entryInventoryDigest(deep), /inventory depth limit exceeded/);
  const shared = {value:1};
  assert.equal(entryInventoryDigest([shared, shared]), sha('[{"value":1},{"value":1}]'));
});
test('inventory hashing bounds aggregate nodes independently of canonical bytes', () => {
  const exact = Array(65535).fill(0);
  assert.equal(entryInventoryDigest(exact), sha(JSON.stringify(exact)));
  for (const value of [Array(65536).fill(0), [Array(32767).fill(0), Array(32767).fill(0)]]) {
    assert.throws(() => entryInventoryDigest(value), /inventory node limit exceeded/);
  }
  const manyKeys = Object.fromEntries(Array.from({length:65536}, (_, index) => [String(index), 0]));
  assert.throws(() => entryInventoryDigest(manyKeys), /inventory node limit exceeded/);
});
test('entry result verification refuses deeply nested upstream inventory metadata', () => {
  for (const field of ['sourceAdmission','importAdmission','graphAdmission']) {
    const f = fixture();
    let metadata = 0;
    for (let depth = 0; depth < 12000; depth++) metadata = {next:metadata};
    f[field].inventory.extra = metadata;
    assert.throws(() => verifyEntryResults(f), /inventory depth limit exceeded/);
  }
  assert.equal(verifyEntryResults(fixture()).completeEntryCoverage, true);
});
test('source binding rejects escaped ill-formed paths at every shared path boundary', () => {
  for (const field of ['sources', 'linkedSources', 'entrySources', 'admitted paths']) {
    const f = fixture(), path = 'bad\ud800.oox';
    if (field === 'admitted paths') {
      f.sourceAdmission.inventory.paths[0] = path;
      seal(f);
    } else {
      f.plan.graph[field][0] = path;
      f.plan = JSON.parse(JSON.stringify(f.plan));
    }
    assert.throws(() => verifyEntryResults(f), /unsafe logical source path/, field);
  }
});
for (const [name,mutate] of [
  ['changed manifest',f => {f.manifestBytes=Buffer.from('changed');}],
  ['changed source',f => {f.snapshots.set('lib.oox',Buffer.from('changed'));}],
  ['missing snapshot',f => {f.snapshots.delete('lib.oox');}],
  ['extra snapshot',f => {f.snapshots.set('extra.oox',Buffer.from(''));}],
  ['duplicate roots',f => {f.plan.graph.entrySources.push('a.oox');}],
  ['unsafe path',f => {f.plan.graph.sources[0]='../a.oox';}],
  ['forged source count',f => {f.sourceAdmission.inventory.sourceCount=99;}],
  ['forged source size',f => {f.sourceAdmission.inventory.sourceBytes['a.oox']=99;}],
  ['forged source hash',f => {f.sourceAdmission.inventory.sourceSha256['a.oox']='0'.repeat(64);}],
  ['forged total',f => {f.sourceAdmission.inventory.totalBytes=0;}],
  ['missing graph entry',f => {delete f.graphAdmission.inventory.entries['a.oox'];}],
  ['extra import edge',f => {f.importAdmission.inventory.imports['extra.oox']=''; f.graphAdmission.inventory.imports['extra.oox']='';}],
  ['wrong graph role',f => {f.graphAdmission.inventory.entries['a.oox'].role='example';}],
  ['wrong dependency order',f => {f.graphAdmission.inventory.entries['a.oox'].order='a.oox\nlib.oox';}],
  ['cycle',f => {f.importAdmission.inventory.imports['lib.oox']='a.oox'; f.graphAdmission.inventory.imports['lib.oox']='a.oox';}],
  ['linked-only import',f => {f.plan.graph.sources=f.plan.graph.sources.filter(p => p!=='lib.oox'); f.plan.graph.linkedSources=['lib.oox'];}],
  ['duplicate checks',f => {f.entryChecks.push(structuredClone(f.entryChecks[0]));}],
  ['unknown check root',f => {f.entryChecks[0].inventory.entry='lib.oox';}],
  ['wrong checked order',f => {f.entryChecks[0].inventory.order='a.oox';}],
  ['missing checked hash',f => {delete f.entryChecks[0].inventory.sourceSha256['lib.oox'];}],
  ['extra checked hash',f => {f.entryChecks[0].inventory.sourceSha256['b.oox']=f.sourceAdmission.inventory.sourceSha256['b.oox'];}],
  ['changed checked hash',f => {f.entryChecks[0].inventory.sourceSha256['a.oox']='f'.repeat(64);}],
  ['wrong checked bytes',f => {f.entryChecks[0].inventory.sourceBytes=0;}],
  ['invalid token count',f => {f.entryChecks[0].inventory.tokenBytes=-1;}],
  ['false compiler coverage',f => {f.entryChecks[0].entryCompilerChecksExecuted=false;}],
  ['overclaimed graph validation',f => {f.entryChecks[0].entryGraphAdmissionVerified=true;}],
  ['overclaimed typechecking',f => {f.entryChecks[0].packageTypecheckExecuted=true;}],
  ['rejected check',f => {f.entryChecks[0].valid=false;}],
  ['wrong format',f => {f.sourceAdmission.formatVersion=2;}],
]) test(`rejects resealed ${name}`, () => {const f=fixture(); mutate(f); seal(f); assert.throws(() => verifyEntryResults(f));});
for (const [name,mutate] of [
  ['source digest',f => {f.sourceAdmission.inventorySha256='0'.repeat(64);}],
  ['source/import binding',f => {f.importAdmission.inventory.sourceInventorySha256='0'.repeat(64); f.importAdmission.inventorySha256=entryInventoryDigest(f.importAdmission.inventory);}],
  ['import/graph binding',f => {f.graphAdmission.inventory.importInventorySha256='0'.repeat(64); f.graphAdmission.inventorySha256=entryInventoryDigest(f.graphAdmission.inventory);}],
  ['graph edges',f => {f.graphAdmission.inventory.imports['a.oox']=''; f.graphAdmission.inventorySha256=entryInventoryDigest(f.graphAdmission.inventory);}],
  ['check digest',f => {f.entryChecks[0].inventorySha256='0'.repeat(64);}],
]) test(`rejects broken ${name}`, () => {const f=fixture(); mutate(f); assert.throws(() => verifyEntryResults(f));});
