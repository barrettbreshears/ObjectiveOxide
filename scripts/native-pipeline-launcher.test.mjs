import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join} from 'node:path';
import {tmpdir} from 'node:os';
import {spawnSync} from 'node:child_process';

const quote=s=>"'"+s.replaceAll("'","'\\''")+"'";
function fixture(t,body=null){
 const root=fs.realpathSync(fs.mkdtempSync(join(tmpdir(),'oxide-pipeline-cli-')));t.after(()=>fs.rmSync(root,{recursive:true,force:true}));
 const bin=join(root,'compiler fixture','bin'),project=join(root,'project with spaces;literal');
 fs.mkdirSync(bin,{recursive:true});fs.mkdirSync(project);const source=join(project,'main.oox'),trace=join(root,'argv');
 fs.writeFileSync(source,'fn main() {}');const launcher=join(bin,'oox');fs.copyFileSync(new URL('./native-pipeline-launcher.sh',import.meta.url),launcher);
 for(const name of ['oox-capture','oox-body','oox-backend'])fs.writeFileSync(join(bin,name),'#!/bin/sh\nexit 99\n',{mode:0o700});
 fs.writeFileSync(join(bin,'oox-native'),'#!/bin/sh\ntest -z "${OOX_TEST_SECRET-}" || exit 91\n'+(body??`printf '%s\\0' "$@" > ${quote(trace)}
if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\nfixture\\n'; else printf '#define _POSIX_C_SOURCE 200809L\\nfixture\\n'; fi`),{mode:0o700});
 const invoke=args=>spawnSync('/bin/sh',[launcher,...args],{cwd:root,env:{OOX_TEST_SECRET:'must-not-leak',PATH:'/unusable'},timeout:10000});
 return {root,bin,project,source,launcher,trace,invoke};
}
test('staged launcher passes literal configurations and only fixed process/source-directory grants',t=>{
 const f=fixture(t),value='literal;$(touch injected)';const r=f.invoke(['--project-root',f.project,'bytecode',f.source,'--config','collector.depth',value]);
 assert.equal(r.status,0,r.stderr.toString());assert.equal(r.stderr.length,0);
 const args=fs.readFileSync(f.trace).toString().split('\0').slice(0,-1);
 for(const[key,expected]of [['compiler.pipeline.capture',join(f.bin,'oox-capture')],['compiler.pipeline.body',join(f.bin,'oox-body')],['compiler.lowering.backend',join(f.bin,'oox-backend')],['project',f.project],['collector.depth',value]])assert.equal(args[args.indexOf(key)+1],expected);
 assert.equal(args.includes('--source'),false);assert.equal(args.filter(a=>a==='--resource-profile').length,1);assert.equal(fs.existsSync(join(f.root,'injected')),false);
});
test('lowering grants only its IR snapshot and backend, not project capture authority',t=>{
 const f=fixture(t),r=f.invoke(['lower',f.source]);assert.equal(r.status,0,r.stderr.toString());
 const args=fs.readFileSync(f.trace).toString().split('\0');assert.ok(args.includes('--source'));assert.equal(args.includes('--source-directory'),false);assert.equal(args.includes('compiler.pipeline.capture'),false);
});
test('compiler profile is fixed and repeated or malformed options fail before native execution',t=>{
 const f=fixture(t);
 for(const options of [['--resource-profile','default'],['--resource-profile','compiler','--resource-profile','compiler'],['--execute','override','/bin/sh'],['--source','logical','path'],['--config','key'],['--']]){
  const r=f.invoke(['compile',f.source,...options]);assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);assert.equal(fs.existsSync(f.trace),false);
 }
 assert.equal(f.invoke(['compile',f.source,'--resource-profile','compiler']).status,0);
});
test('missing and symlinked stage executables fail without any fallback invocation',t=>{
 const f=fixture(t);fs.renameSync(join(f.bin,'oox-body'),join(f.bin,'saved-body'));
 assert.match(f.invoke(['compile',f.source]).stderr.toString(),/no fallback/);assert.equal(fs.existsSync(f.trace),false);
 fs.symlinkSync(join(f.bin,'saved-body'),join(f.bin,'oox-body'));assert.notEqual(f.invoke(['compile',f.source]).status,0);assert.equal(fs.existsSync(f.trace),false);
});
test('project escape and symlink inputs are refused before native execution',t=>{
 const f=fixture(t),outside=join(f.root,'outside.oox');fs.writeFileSync(outside,'fn main() {}');
 assert.notEqual(f.invoke(['--project-root',f.project,'compile',outside]).status,0);
 const alias=join(f.project,'alias.oox');fs.symlinkSync(f.source,alias);assert.notEqual(f.invoke(['compile',alias]).status,0);assert.equal(fs.existsSync(f.trace),false);
});
test('serve requires one explicit listener and does not permit application profile overrides',t=>{
 const f=fixture(t);for(const options of [[],['--'],['--','--listen','127.0.0.1:0','100','--listen','127.0.0.1:0','100'],['--','--listen','127.0.0.1:0','100','--resource-profile','default']]){
  const r=f.invoke(['serve',f.source,...options]);assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);assert.equal(fs.existsSync(f.trace),false);
 }
});
test('serve admits explicit secret grants and rejects malformed grants before compiling',t=>{
 const f=fixture(t,'exit 99');
 const missing=f.invoke(['serve',f.source,'--','--listen','127.0.0.1:0','100','--secret','credential']);
 assert.equal(missing.status,64);assert.equal(missing.stdout.length,0);
 const admitted=f.invoke(['serve',f.source,'--','--listen','127.0.0.1:0','100','--secret','credential','/private/fixture']);
 assert.equal(admitted.status,99);assert.doesNotMatch(admitted.stderr.toString(),/serve options must be grants/);
});
test('serve forwards secret grants only to the application',t=>{
 const f=fixture(t),applicationTrace=join(f.root,'application-argv'),compilerTrace=join(f.root,'compiler-argv');
 const app=`#!/bin/sh\nprintf '%s\\0' "$@" > ${quote(applicationTrace)}\n`;
 const host=`#!/bin/sh\nprintf '%s\\0' "$@" >> ${quote(compilerTrace)}\nmode=$3\nif [ "$mode" = bytecode ]; then printf 'oox-bytecode 1\\nfixture\\n'; exit; fi\nwhile [ "$#" -gt 0 ]; do if [ "$1" = --execute-directory ] && [ "$2" = build.work ]; then work=$3; break; fi; shift; done\nprintf '%s' ${quote(app)} > "$work/program"\nchmod 700 "$work/program"\nprintf 'native compiler build complete\\n'\n`;
 fs.writeFileSync(join(f.bin,'oox-native'),host,{mode:0o700});
 const r=f.invoke(['serve',f.source,'--','--listen','127.0.0.1:0','100','--secret','credential','/private/fixture']);
 assert.equal(r.status,0,r.stderr.toString());
 const args=fs.readFileSync(applicationTrace).toString().split('\0').slice(0,-1);
 assert.deepEqual(args,['--resource-profile','service','--listen','127.0.0.1:0','100','--secret','credential','/private/fixture']);
 assert.equal(fs.readFileSync(compilerTrace).toString().includes('--secret\0'),false);
});
test('semantic errors, malformed envelopes and nonzero compiler exits never produce success output',t=>{
 for(const body of ["printf 'compiler-error\\nfixture error\\n'", "printf 'not compiler output\\n'",'exit 7']){
  const f=fixture(t,body),r=f.invoke(['compile',f.source]);assert.notEqual(r.status,0);assert.equal(r.stdout.length,0);
 }
});
test('cancellation before child PID registration is forwarded and the child is reaped',t=>{
 const f=fixture(t),started=join(f.root,'started'),observed=join(f.root,'observed'),program=join(f.root,'waiting.mjs');
 fs.writeFileSync(program,`import fs from 'node:fs'; process.on('SIGTERM',()=>{fs.writeFileSync(${JSON.stringify(observed)},'SIGTERM');process.exit(0);});fs.writeFileSync(${JSON.stringify(started)},String(process.pid));setInterval(()=>{},1000);`);
 fs.writeFileSync(join(f.bin,'oox-native'),'#!/bin/sh\nexec '+quote(process.execPath)+' '+quote(program)+'\n',{mode:0o700});
 const text=fs.readFileSync(f.launcher,'utf8').replace('    child=$!',()=>`    while [ ! -f ${quote(started)} ]; do /bin/sleep 0.01; done\n    kill -TERM $$\n    child=$!`);fs.writeFileSync(f.launcher,text);
 const r=f.invoke(['compile',f.source]);assert.ifError(r.error);assert.equal(r.status,143);assert.equal(r.stdout.length,0);
 assert.equal(fs.readFileSync(observed,'utf8'),'SIGTERM');assert.throws(()=>process.kill(Number(fs.readFileSync(started,'utf8')),0),{code:'ESRCH'});
});
