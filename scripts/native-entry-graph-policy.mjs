import assert from 'node:assert/strict';
import {entryInventoryDigest} from './native-package-entry-results.mjs';

// Invoke the actual language-owned admission tool; these expectations do not
// implement a replacement graph planner.
export function checkEntryGraphPolicy(invoke) {
 let checks=0;
 const manifest='application "a.oox"\nexample "b.oox"\nlibrary "c.oox"\nlibrary "d.oox"\ncompiler "tool.oox"\ntypecheck_set "linked.oox"';
 const files={'a.oox':'import "c.oox"; import "d.oox"; import "c.oox"; fn main() {}',
  'b.oox':'import "c.oox"; fn main() {}','c.oox':'import "d.oox";',
  'd.oox':'','tool.oox':'fn main() {}','linked.oox':'fn helper() {}'};
 function accepted(report,orders){
  assert.equal(report.valid,true,report.error);assert.equal(report.inventorySha256,entryInventoryDigest(report.inventory));
  assert.equal(report.inventory.entryCount,Object.keys(orders).length);
  assert.deepEqual(Object.keys(report.inventory.entries).sort(),Object.keys(orders).sort());
  for(const[path,order]of Object.entries(orders)){
   assert.equal(report.inventory.entries[path].order,order.join('\n'));
   assert.equal(report.inventory.entries[path].sourceCount,order.length);
  }
  for(const flag of ['entryCompilerChecksExecuted','entryTypecheckExecuted','packageTypecheckExecuted','defaultRustHostRemoved'])assert.equal(report[flag],false);
  checks++;
 }
 const orders={'a.oox':['d.oox','c.oox','a.oox'],'b.oox':['d.oox','c.oox','b.oox']};
 const first=invoke(manifest,files)[0];accepted(first,orders);
 assert.equal(first.inventory.entries['a.oox'].role,'application');assert.equal(first.inventory.entries['b.oox'].role,'example');
 const pairs=invoke(manifest,files,'name "empty"');accepted(pairs[0],orders);accepted(pairs[1],{});
 for(const[body,sources,message]of [
  ['application "a.oox"',{'a.oox':'import "a.oox";'},'package import cycle'],
  ['application "a.oox"\ntypecheck_set "linked.oox"',{'a.oox':'import "linked.oox";','linked.oox':''},'import outside link scope'],
  ['application "a.oox"',{'a.oox':'}'},'unbalanced source delimiters'],
  ['application "a.oox"',{'a.oox':'fn main() { [) }'},'unbalanced source delimiters'],
  ['application "a.oox"',{'a.oox':'fn main() { import "a.oox"; }'},'import must be top-level'],
  ['application "a.oox"',{'a.oox':'fn main() {'},'unbalanced source delimiters'],
 ]){
  const report=invoke(body,sources)[0];assert.equal(report.valid,false);assert.ok(report.error.includes(message),report.error);checks++;
 }
 const recovered=invoke('application "missing.oox"',files,manifest);
 assert.equal(recovered[0].valid,false);checks++;
 accepted(recovered[1],orders);assert.equal(recovered[1].inventorySha256,first.inventorySha256);
 return checks;
}
