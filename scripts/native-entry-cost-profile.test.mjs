import test from 'node:test';
import assert from 'node:assert/strict';
import {makeEntryCostDiagnostic,readCompletedEntryCostProfile,productionEntryBudget,diagnosticEntryBudget} from './native-entry-cost-profile.mjs';

test('cost profiling changes only the disposable budget and terminal observation',()=>{
 const source='instructions=80000000;\nstatic void unused(void){return;}\n(void)f381(NULL,0); return 0; }\n';
 const diagnostic=makeEntryCostDiagnostic(source);
 assert.equal(productionEntryBudget,80000000);assert.equal(diagnosticEntryBudget,400000000);
 assert.equal(diagnostic,source.replace('instructions=80000000;','instructions=400000000;').replace('(void)f381(NULL,0); return 0;','(void)f381(NULL,0); die("diagnostic measurement complete"); return 0;'));
 assert.ok(source.includes('instructions=80000000;'));assert.ok(!source.includes('diagnostic measurement complete'));
});
test('cost profiling refuses missing or ambiguous compiler budgets',()=>{
 for(const prefix of ['', 'instructions=80000000;instructions=80000000;'])assert.throws(()=>makeEntryCostDiagnostic(prefix+'\n(void)f1(NULL,0); return 0; }'),/expected one compiler budget/);
});
test('cost profiling refuses nonterminal or missing generated main returns',()=>{
 for(const source of ['instructions=80000000;return 0; }','instructions=80000000;\n(void)f1(NULL,0); return 0; }\nnot-the-end'])assert.throws(()=>makeEntryCostDiagnostic(source),/expected terminal generated entry call/);
});
const code='}static V f0(V *a,int n){ Frame q={0};\n }\n';
const artifact='oox-bytecode 1\nmodule test.oox\nentry main\nfn main\nend\n';
const completed='native-frame-profile steps=7 limit=400000000\nnative-frame-profile unattributed=2\nnative-frame-profile ticks=f0 count=5\nnative-error: diagnostic measurement complete\n';
test('completed profiles reconcile all ticks without fabricating a fatal frame',()=>{const p=readCompletedEntryCostProfile(code,artifact,completed);assert.equal(p.steps,7);assert.deepEqual(p.frames,[]);assert.equal(p.functionTicks[0].function,'main');});
test('completed profiles reject mismatched counts, IDs, budget and incomplete execution',()=>{
 for(const text of [completed.replace('count=5','count=6'),completed.replace('ticks=f0','ticks=f1'),completed.replace('limit=400000000','limit=80000000'),completed.replace('measurement complete','not complete'),completed.replace('native-error:', 'native-frame-profile function=f0 line=1\nnative-error:')])assert.throws(()=>readCompletedEntryCostProfile(code,artifact,text));
});
