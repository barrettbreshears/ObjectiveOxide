import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';

const sha = bytes => createHash('sha256').update(bytes).digest('hex');
const sorted = keys => [...keys].sort((a,b) => Buffer.compare(Buffer.from(a),Buffer.from(b)));
function object(value) {
  assert.ok(value && Object.getPrototypeOf(value) === Object.prototype, 'expected JSON object');
  return value;
}
const inventoryByteLimit = 2 * 1024 * 1024;
const inventoryNodeLimit = 65536;
function jsonString(value) {
  assert.ok(Buffer.byteLength(value) <= inventoryByteLimit, 'inventory byte limit exceeded');
  return JSON.stringify(value);
}
function* canonical(value, depth, state) {
  assert.ok(depth <= 64, 'inventory depth limit exceeded');
  assert.ok(++state.nodes <= inventoryNodeLimit, 'inventory node limit exceeded');
  if (Array.isArray(value)) {
    assert.ok(value.length <= inventoryNodeLimit - state.nodes, 'inventory node limit exceeded');
    yield '[';
    for (let index = 0; index < value.length; index++) {
      if (index) yield ',';
      yield* canonical(value[index], depth + 1, state);
    }
    yield ']';
  } else if (value && typeof value === 'object') {
    const names = Object.keys(object(value));
    assert.ok(names.length <= inventoryNodeLimit - state.nodes, 'inventory node limit exceeded');
    for (const name of names) assert.ok(Buffer.byteLength(name) <= inventoryByteLimit, 'inventory byte limit exceeded');
    yield '{';
    let index = 0;
    for (const key of sorted(names)) {
      if (index++) yield ',';
      yield jsonString(key); yield ':';
      yield* canonical(value[key], depth + 1, state);
    }
    yield '}';
  } else {
    assert.ok(value === null || ['string','boolean'].includes(typeof value) || Number.isSafeInteger(value), 'invalid JSON value');
    yield typeof value === 'string' ? jsonString(value) : JSON.stringify(value);
  }
}
export function entryInventoryDigest(inventory) {
  const hash = createHash('sha256');
  let bytes = 0;
  for (const chunk of canonical(inventory, 0, { nodes: 0 })) {
    bytes += Buffer.byteLength(chunk);
    assert.ok(bytes <= inventoryByteLimit, 'inventory byte limit exceeded');
    hash.update(chunk);
  }
  return hash.digest('hex');
}
function keys(value, expected, label) {
  assert.deepEqual(sorted(Object.keys(object(value))),sorted(expected), `${label} keys differ`);
}
function paths(value, label) {
  assert.ok(Array.isArray(value) && value.length <= 255, `${label} must be a bounded array`);
  assert.equal(new Set(value).size,value.length, `${label} contains duplicates`);
  for (const path of value) {
    assert.equal(typeof path,'string');
    // JSON escapes can contain lone surrogates even in a valid UTF-8 capture.
    assert.ok(path.length > 0 && path.length <= 4096 && !/[\x00-\x1f\x7f:\\]/.test(path)
      && path.split('/').every(part => part && part !== '.' && part !== '..')
      && Buffer.from(path, 'utf8').toString('utf8') === path, 'unsafe logical source path');
  }
  return value;
}
export { paths as validateSourcePaths };
function admitted(report, kind) {
  object(report);
  assert.equal(report.kind,`native-package-${kind}-admission`);
  assert.equal(report.formatVersion,1); assert.equal(report.valid,true,'admission rejected'); assert.equal(report.error,'');
  const inventory = object(report.inventory);
  assert.equal(inventory.kind,`native-package-${kind}-inventory`); assert.equal(inventory.formatVersion,1);
  assert.match(report.inventorySha256,/^[0-9a-f]{64}$/);
  assert.equal(report.inventorySha256,entryInventoryDigest(inventory),'inventory digest differs');
  return inventory;
}

// This binds already-collected process evidence, not signatures or native ownership.
export function verifyEntryResults({manifestBytes, snapshots, plan, sourceAdmission, importAdmission,
  graphAdmission, entryChecks, requireComplete = true}) {
  assert.ok(Buffer.isBuffer(manifestBytes),'manifest must be captured bytes');
  assert.ok(snapshots instanceof Map,'snapshots must be a captured byte map');
  assert.equal(typeof requireComplete,'boolean'); assert.ok(Array.isArray(entryChecks));
  assert.equal(plan.valid,true,'manifest plan rejected');
  const declarations = object(plan.graph);
  const allowed = paths(declarations.sources,'sources');
  const linked = paths(declarations.linkedSources,'linked sources');
  const roots = paths(declarations.entrySources,'entry roots');
  assert.ok(entryChecks.length <= roots.length,'too many entry checks');
  const all = [...new Set([...allowed,...linked])];
  assert.ok(all.length <= 255);
  assert.deepEqual(sorted(snapshots.keys()),sorted(all),'snapshot membership differs');
  const source = admitted(sourceAdmission,'source');
  const imports = admitted(importAdmission,'import');
  const graph = admitted(graphAdmission,'entry');
  assert.equal(source.manifestSha256,sha(manifestBytes),'manifest bytes differ');
  assert.deepEqual(sorted(paths(source.paths,'admitted sources')),sorted(all));
  assert.equal(source.sourceCount,all.length);
  keys(source.sourceSha256,all,'source hashes'); keys(source.sourceBytes,all,'source sizes');
  let total = 0;
  for (const path of all) {
    const bytes = snapshots.get(path); assert.ok(Buffer.isBuffer(bytes),'source must be captured bytes');
    assert.ok(bytes.length <= 1048576); total += bytes.length;
    assert.equal(source.sourceBytes[path],bytes.length,'source size differs');
    assert.equal(source.sourceSha256[path],sha(bytes),'source snapshot differs');
  }
  assert.ok(total <= 4194304); assert.equal(source.totalBytes,total);
  assert.equal(imports.sourceInventorySha256,sourceAdmission.inventorySha256,'source/import chain differs');
  assert.equal(graph.importInventorySha256,importAdmission.inventorySha256,'import/graph chain differs');
  assert.deepEqual(graph.imports,imports.imports,'graph edges differ');
  keys(imports.imports,all,'import edge membership');
  keys(graph.entries,roots,'entry graph'); assert.equal(graph.entryCount,roots.length);
  assert.equal(graphAdmission.entryGraphsResolved,roots.length > 0);
  for (const flag of ['entryCompilerChecksExecuted','entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved']) assert.equal(graphAdmission[flag],false);
  const expected = new Map();
  let visits = 0;
  for (const root of roots) {
    assert.ok(allowed.includes(root),'entry root outside source membership');
    const entry = object(graph.entries[root]);
    assert.ok(['application','example'].includes(entry.role));
    assert.equal(entry.role,declarations.sourceRoles[root],'entry role differs');
    const order = [], seen = new Set(), ancestors = new Set();
    function visit(path, depth) {
      assert.ok(++visits <= 16384,'entry traversal budget exceeded');
      assert.ok(depth <= 64 && allowed.includes(path),'entry import outside source membership/depth');
      assert.ok(!ancestors.has(path),'entry import cycle');
      if (seen.has(path)) return;
      seen.add(path); ancestors.add(path);
      assert.ok(Object.hasOwn(graph.imports,path) && typeof graph.imports[path] === 'string','missing entry edges');
      for (const dependency of graph.imports[path].split('\n').filter(Boolean)) visit(dependency,depth+1);
      ancestors.delete(path); order.push(path);
    }
    visit(root,0);
    assert.equal(entry.order,order.join('\n'),'entry dependency order differs'); assert.equal(entry.sourceCount,order.length);
    expected.set(root,order);
  }
  const checked = new Map();
  for (const report of entryChecks) {
    keys(report, ['kind','formatVersion','valid','error','inventory','inventorySha256',
      'entryCompilerChecksExecuted','entryGraphAdmissionVerified','entryTypecheckExecuted',
      'packageTypecheckExecuted','defaultRustHostRemoved'], 'entry report');
    object(report); assert.equal(report.kind,'native-package-entry-check'); assert.equal(report.formatVersion,1);
    assert.equal(report.valid,true,'entry compiler rejected'); assert.equal(report.error,'');
    const inventory = object(report.inventory);
    keys(inventory, ['kind','formatVersion','entry','order','sourceCount','sourceBytes',
      'tokenBytes','sourceSha256'], 'entry inventory');
    assert.equal(inventory.kind,'native-package-entry-check-inventory'); assert.equal(inventory.formatVersion,1);
    assert.equal(report.inventorySha256,entryInventoryDigest(inventory),'entry check digest differs');
    const root = inventory.entry;
    assert.ok(expected.has(root),'unknown checked entry'); assert.ok(!checked.has(root),'duplicate checked entry');
    const order = expected.get(root);
    assert.equal(inventory.order,order.join('\n'),'checked entry order differs'); assert.equal(inventory.sourceCount,order.length);
    keys(inventory.sourceSha256,order,'checked source hashes');
    for (const path of order) assert.equal(inventory.sourceSha256[path],source.sourceSha256[path],'checked source snapshot differs');
    assert.equal(inventory.sourceBytes,order.reduce((sum,path) => sum + source.sourceBytes[path],0));
    assert.ok(Number.isSafeInteger(inventory.tokenBytes) && inventory.tokenBytes > 0 && inventory.tokenBytes <= 4194304);
    assert.equal(report.entryCompilerChecksExecuted,true); assert.equal(report.entryGraphAdmissionVerified,false);
    for (const flag of ['entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved']) assert.equal(report[flag],false);
    checked.set(root,report.inventorySha256);
  }
  const pendingEntries = sorted(roots.filter(root => !checked.has(root)));
  if (requireComplete) assert.equal(pendingEntries.length,0,'entry coverage incomplete');
  const inventory = {kind:'native-package-entry-result-inventory',formatVersion:1,
    sourceInventorySha256:sourceAdmission.inventorySha256,importInventorySha256:importAdmission.inventorySha256,
    entryGraphInventorySha256:graphAdmission.inventorySha256,entryCount:roots.length,
    checkedEntries:Object.fromEntries(checked),pendingEntries};
  return {kind:'native-package-entry-result-verification',formatVersion:1,inventory,inventorySha256:entryInventoryDigest(inventory),
    checkedEntryCount:checked.size,completeEntryCoverage:pendingEntries.length === 0,
    entryCompilerChecksExecuted:roots.length > 0 && pendingEntries.length === 0,
    evidenceChainConsistent:true,verificationRuntime:'node',authenticatedProvenance:false,
    entryTypecheckExecuted:false,packageTypecheckExecuted:false,defaultRustHostRemoved:false,productionAccepted:false};
}
