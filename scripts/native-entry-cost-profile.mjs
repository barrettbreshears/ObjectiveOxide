import assert from 'node:assert/strict';
import {nativeFunctionNames} from './native-frame-profile.mjs';

export const productionEntryBudget=80000000;
export const diagnosticEntryBudget=400000000;

// This changes only a disposable profiling executable, never a release artifact.
export function makeEntryCostDiagnostic(source){
 const budget='instructions='+productionEntryBudget+';';
 assert.equal(source.split(budget).length-1,1,'expected one compiler budget');
 const terminal=/\(void\)f\d+\(NULL,0\); return 0; }\s*$/;
 assert.ok(terminal.test(source),'expected terminal generated entry call');
 return source.replace(budget,'instructions='+diagnosticEntryBudget+';')
  .replace(terminal,match=>match.replace('return 0;','die("diagnostic measurement complete"); return 0;'));
}

export function readCompletedEntryCostProfile(source,artifact,stderr){
 assert.ok(stderr.endsWith('native-error: diagnostic measurement complete\n'),'missing completion marker');
 assert.ok(!stderr.includes('native-frame-profile function='),'completed entry retained active frames');
 const names=nativeFunctionNames(artifact);
 const ids=[...source.matchAll(/static V f(\d+)\(V \*a,int n\)\{ Frame q=\{0\};/g)].map(m=>Number(m[1])).sort((a,b)=>a-b);
 assert.deepEqual(ids,Array.from({length:names.length},(_,i)=>i),'function inventory differs');
 const headers=[...stderr.matchAll(/^native-frame-profile steps=(\d+) limit=(\d+)$/gm)];assert.equal(headers.length,1);
 const steps=Number(headers[0][1]),instructionLimit=Number(headers[0][2]);assert.ok(Number.isSafeInteger(steps)&&steps>=0&&steps<=diagnosticEntryBudget);assert.equal(instructionLimit,diagnosticEntryBudget);
 const anonymous=[...stderr.matchAll(/^native-frame-profile unattributed=(\d+)$/gm)];assert.equal(anonymous.length,1);const unattributedTicks=Number(anonymous[0][1]);assert.ok(Number.isSafeInteger(unattributedTicks)&&unattributedTicks>=0);
 const seen=new Set();const functionTicks=[...stderr.matchAll(/^native-frame-profile ticks=f(\d+) count=(\d+)$/gm)].map(m=>{const id=Number(m[1]),ticks=Number(m[2]);assert.ok(Number.isSafeInteger(id)&&id<names.length&&!seen.has(id));assert.ok(Number.isSafeInteger(ticks)&&ticks>0);seen.add(id);return{generatedFunction:'f'+id,function:names[id],ticks};});
 const accountedTicks=functionTicks.reduce((n,row)=>n+row.ticks,unattributedTicks);assert.equal(accountedTicks,steps,'ticks do not reconcile');functionTicks.sort((a,b)=>b.ticks-a.ticks||Number(a.generatedFunction.slice(1))-Number(b.generatedFunction.slice(1)));
 return{steps,instructionLimit,frames:[],functionTicks,unattributedTicks,accountedTicks};
}
