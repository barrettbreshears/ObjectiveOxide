import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdtempSync,mkdirSync,readFileSync,writeFileSync,statSync,symlinkSync,rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join,dirname} from 'node:path';
import {fileURLToPath} from 'node:url';
import {spawnSync} from 'node:child_process';
import {systemCompiler} from './native-system-compiler.mjs';
import {checkedNativeSmokeResult} from './native-smoke-result.mjs';

assert.equal(process.argv.length,2,'usage: native-source-collector-smoke.mjs');
const root=fileURLToPath(new URL('..',import.meta.url));
const scratch=mkdtempSync(join(tmpdir(),'oxide-native-collector-'));
const digest=b=>createHash('sha256').update(b).digest('hex');
const paths=['build/native-compiler.c','build/native-driver.c','build/bytecode/oox-source-collector.oox.ooxbc','oox-source-collector.oox',
  'runtime/import-graph.oox','runtime/json-string-codec.oox','runtime/source-path.oox','runtime/source-syntax.oox','compiler/ooxc.oox','runtime/native-c.oox'];
const inputs=new Map(paths.map(p=>[p,readFileSync(join(root,p))]));
const results=[];
const verify=()=>{for(const[p,b]of inputs)assert.ok(readFileSync(join(root,p)).equals(b),'input changed: '+p);};
const sanitizerEnvironment={ASAN_OPTIONS:'symbolize=0',UBSAN_OPTIONS:'halt_on_error=1'};
function invoke(command,args,environment={}){
  verify();
  const result=spawnSync(command,args,{cwd:scratch,env:environment,timeout:170000,maxBuffer:2097152});
  verify();assert.ifError(result.error);assert.equal(result.signal,null);
  return result;
}
function run(command,args){return checkedNativeSmokeResult(command,args,invoke(command,args));}
function build(name,bytes,sanitized=false){
  const c=join(scratch,name+'.c'),exe=join(scratch,name);writeFileSync(c,bytes);
  run(systemCompiler(),['-std=c11',sanitized?'-O1':'-O2',...(sanitized?['-fsanitize=address,undefined','-fno-sanitize-recover=all','-fno-omit-frame-pointer']:[]),...(process.platform==='linux'?['-B/usr/bin/']:[]),c,'-o',exe]);
  return exe;
}
function project(name,files){
  const dir=join(scratch,name);mkdirSync(dir,{mode:0o700});
  for(const[p,text]of Object.entries(files)){mkdirSync(dirname(join(dir,p)),{recursive:true,mode:0o700});writeFileSync(join(dir,p),text,{mode:0o600});}
  return dir;
}
function collect(binary,dir,entry,limits={}){
  return invoke(binary,['--resource-profile','compiler','--config','collector.entry',entry,...Object.entries(limits).flatMap(([k,v])=>['--config','collector.'+k,String(v)]),'--source-directory','project',dir],binary.endsWith('collector-sanitized')?sanitizerEnvironment:{});
}
function report(binary,dir,entry,limits={}){
  const result=collect(binary,dir,entry,limits);assert.equal(result.status,0,result.stderr.toString());assert.equal(result.stderr.length,0,result.stderr.toString());
  const value=JSON.parse(result.stdout.toString());assert.equal(value.kind,'native-source-collection');assert.equal(value.formatVersion,1);return value;
}
try{
  const compiler=build('compiler',inputs.get('build/native-compiler.c'));
  const backend=build('backend',inputs.get('build/native-driver.c'));
  const grants=[];
  for(const[p,b]of inputs)if(p.endsWith('.oox')&&p!=='compiler/ooxc.oox'&&p!=='runtime/native-c.oox'){const copy=join(scratch,p);mkdirSync(dirname(copy),{recursive:true});writeFileSync(copy,b);grants.push('--source',p,copy);}
  const artifact=run(compiler,['--resource-profile','compiler','--config','compiler.mode','bytecode','--config','compiler.input','oox-source-collector.oox',...grants]);
  assert.ok(artifact.toString().startsWith('oox-bytecode 1\n'),artifact.toString());
  assert.ok(artifact.equals(Buffer.concat([inputs.get('build/bytecode/oox-source-collector.oox.ooxbc'),Buffer.from('\n')])),'native collector artifact differs from current package build');
  assert.match(artifact.toString(),/capability filesystem\n/);
  const bytecode=join(scratch,'collector.ooxbc');writeFileSync(bytecode,artifact);
  const c=run(backend,['--resource-profile','compiler','--config','native.input','collector.ooxbc','--source','collector.ooxbc',bytecode]);
  assert.ok(c.toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),c.toString());
  const files={'main.oox':'import "lib/left.oox"; import "lib/shared.oox"; fn main() { return; }\n',
    'lib/left.oox':'import "shared.oox"; fn left() { return; }\n','lib/shared.oox':'// UTF-8 snapshot: é\nfn shared() { return; }\n'};
  const diamond=project('diamond',files),sum=Object.values(files).reduce((s,t)=>s+Buffer.byteLength(t),0);
  const malformed=project('malformed',{'main.oox':'import "missing.oox"; fn main() { let x = ; }'});
  const cycle=project('cycle',{'main.oox':'import "child.oox";','child.oox':'import "main.oox";'});
  const empty=project('empty',{'main.oox':''});
  const unsafe=project('unsafe',{'main.oox':'import "../escape.oox";'});
  const missing=project('missing',{'main.oox':'import "missing.oox";'});
  const link=project('link',{'main.oox':'import "child.oox";'});symlinkSync(join(diamond,'main.oox'),join(link,'child.oox'));
  const deepFiles={};for(let i=0;i<5;i++)deepFiles[i+'.oox']=i===4?'fn tail() {}':`import "${i+1}.oox";`;
  const deep=project('depth',deepFiles);
  const chain = {};
  for (let i = 0; i < 128; i++) chain[i + '.oox'] = `import "${i + 1}.oox";`;
  const atDepth = project('at-depth', {...chain, '127.oox': 'fn tail() {}'});
  const overDepth = project('over-depth', {...chain, '128.oox': 'fn tail() {}'});
  const nested = levels => `fn f(x: ${'Box<'.repeat(levels - 1)}String${'>'.repeat(levels - 1)}) {}`;
  const atNesting = project('at-nesting', {'main.oox': nested(128)});
  const overNesting = project('over-nesting', {'main.oox': 'import "unread.oox"; ' + nested(129)});
  // A flat invalid stream reaches the ordinary grammar error only if all
  // tokens fit. It exercises the scanner independently of parser depth.
  const atTokens = project('at-tokens', {'main.oox': ';'.repeat(262144)});
  const overTokens = project('over-tokens', {'main.oox': ';'.repeat(262145)});
  const truncations = project('truncations', {});
  const declaration = 'import "first.oox";';
  const definition = declaration + ' class C { init x: Number {} msg go a: String other b: Number -> String { if true { return a; } else { return "b"; } } }';
  const complete = definition + ' fn main() { let c = C x: 1; [c go: "x" other: 2]; }';
  const completePrefixes = new Set(['', declaration, definition, complete]);
  writeFileSync(join(truncations, 'first.oox'), 'fn helper() {}');
  const compilerProject=project('actual-compiler',{'compiler/ooxc.oox':inputs.get('compiler/ooxc.oox')});
  const escaped=project('escaped',{'main.oox':'import "\\q.oox"; fn main() { let text = "a\\\nb\rc"; }','q.oox':''});
  const badLex=project('bad-lex',{'main.oox':'import "missing.oox"; fn\u00a0main() {}'});
  const unsafeDecoded=project('unsafe-decoded',{'main.oox':'import "a\\nb.oox";'});
  const countSentinel=project('count-sentinel',{'main.oox':'import "child.oox";','child.oox':'import "missing.oox";'});
  const lateFailure=project('late-failure',{'main.oox':'import "good.oox"; import "bad.oox";','good.oox':'fn good() {}','bad.oox':'import "missing.oox"; fn bad() { let value = ; }'});
  for(const sanitized of [false,true]){
    const binary=build(sanitized?'collector-sanitized':'collector',c,sanitized);
    const success=report(binary,diamond,'main.oox',{totalBytes:sum,sources:3,depth:3});assert.equal(success.error,'');
    assert.deepEqual(success.sources.map(s=>s.path),['lib/shared.oox','lib/left.oox','main.oox']);
    for(const record of success.sources){const st=statSync(join(diamond,record.path),{bigint:true});assert.equal(record.text,files[record.path]);assert.equal(record.bytes,Buffer.byteLength(record.text));assert.equal(record.identity,`${st.dev}:${st.ino}`);}
    let checks=1;
    for(const[dir,entry,limits,error]of [
      [malformed,'main.oox',{},'expected expression'],
      [lateFailure,'main.oox',{},'expected expression'],
      [cycle,'main.oox',{},'import cycle'],
      [unsafe,'main.oox',{},'unsafe source path'],
      [unsafeDecoded,'main.oox',{},'unsafe source path'],
      [badLex,'main.oox',{},'unexpected character'],
      [diamond,'main.oox',{sources:2},'import source count limit exceeded (max 2)'],
      [countSentinel,'main.oox',{sources:2},'import source count limit exceeded (max 2)'],
      [deep,'0.oox',{depth:4},'import depth limit exceeded (max 4)'],
      [overDepth,'0.oox',{},'import depth limit exceeded (max 128)'],
      [overNesting,'main.oox',{},'source syntax nesting limit exceeded'],
      [atTokens,'main.oox',{},'expected `import`, `fn`, `class`, or `protocol`'],
      [overTokens,'main.oox',{},'source syntax token limit exceeded'],
      [diamond,'../main.oox',{},'unsafe source path'],
      [diamond,'main.oox',{depth:129},'invalid native import limits'],
      [diamond,'main.oox',{sources:4097},'invalid native import limits'],
      [diamond,'main.oox',{sourceBytes:4194305},'invalid native import limits'],
      [diamond,'main.oox',{totalBytes:8388609},'invalid native import limits']
    ]){const value=report(binary,dir,entry,limits);assert.equal(value.error,error);assert.deepEqual(value.sources,[]);checks++;}
    const zero=report(binary,empty,'main.oox',{sourceBytes:0,totalBytes:0});assert.equal(zero.error,'');assert.equal(zero.sources.length,1);assert.equal(zero.sources[0].bytes,0);checks++;
    const depth=report(binary,deep,'0.oox',{depth:5,sources:5});assert.equal(depth.error,'');assert.equal(depth.sources.length,5);checks++;
    const fullDepth = report(binary, atDepth, '0.oox');
    assert.equal(fullDepth.error, '');
    assert.deepEqual(fullDepth.sources.map(s => s.path), Array.from({length: 128}, (_, i) => (127 - i) + '.oox'));
    checks++;
    const fullNesting = report(binary, atNesting, 'main.oox');
    assert.equal(fullNesting.error, '');
    assert.equal(fullNesting.sources[0].text, nested(128));
    checks++;
    // Same source as source_syntax_matches_rust_grammar_and_publishes_imports_atomically.
    for (let end = 0; end <= complete.length; end++) {
      const prefix = complete.slice(0, end);
      writeFileSync(join(truncations, 'main.oox'), prefix);
      const partial = report(binary, truncations, 'main.oox');
      if (completePrefixes.has(prefix.trimEnd())) {
        assert.equal(partial.error, '', prefix);
        assert.deepEqual(partial.sources.map(s => s.path), end ? ['first.oox', 'main.oox'] : ['main.oox']);
      } else {
        if (prefix.endsWith('-')) assert.equal(partial.error, 'unexpected character');
        else if (prefix.split('"').length % 2 === 0) assert.equal(partial.error, 'unterminated string literal');
        else assert.match(partial.error, /^expected /, prefix);
        assert.deepEqual(partial.sources, [], prefix);
      }
      checks++;
    }
    const decoded=report(binary,escaped,'main.oox');assert.equal(decoded.error,'');assert.deepEqual(decoded.sources.map(s=>s.path),['q.oox','main.oox']);checks++;
    for(const[dir,limits,diagnostic]of [[diamond,{totalBytes:sum-1},'source grant byte limit exceeded'],[diamond,{sourceBytes:0},'source grant byte limit exceeded'],[missing,{},'entry open failed'],[link,{},'entry open failed']]){
      const result=collect(binary,dir,'main.oox',limits);assert.equal(result.status,1);assert.equal(result.stdout.length,0);assert.ok(result.stderr.toString().includes(diagnostic),result.stderr.toString());checks++;
    }
    const setting=collect(binary,diamond,'main.oox',{depth:'invalid'});assert.equal(setting.status,1);assert.equal(setting.stdout.length,0);assert.match(setting.stderr.toString(),/invalid native import limit setting/);checks++;
    const recovered=report(binary,diamond,'main.oox',{totalBytes:sum});assert.equal(recovered.error,'');assert.equal(recovered.sources.length,3);checks++;
    const current=report(binary,compilerProject,'compiler/ooxc.oox');assert.equal(current.error,'');assert.equal(current.sources.length,1);assert.equal(current.sources[0].text,inputs.get('compiler/ooxc.oox').toString());checks++;
    results.push({sanitized,checks,parentAdmittedBeforeMissingChild:true,noPartialResultsAfterSiblingEmission:true,exactByteAllowance:sum,postorderDeduplicated:true,freshProcessRecovery:true,actualCompilerSourceAdmitted:true});
  }
  console.log(JSON.stringify({kind:'native-source-collector-smoke',formatVersion:1,platform:process.platform,architecture:process.arch,
    nativeCompilerUsed:true,nativeBackendUsed:true,exactCurrentCollectorArtifact:true,environment:'empty except explicit sanitizer diagnostic options',sanitizerEnvironment,workingDirectory:'isolated',results,
    programBytecodeSha256:digest(artifact),programCSha256:digest(c),inputSha256:Object.fromEntries([...inputs].map(([p,b])=>[p,digest(b)])),
    compilerTokenDebugIntegration:false,defaultRustHostRemoved:false,productionAccepted:false,imageExported:false,installed:false,deployed:false,liveProviderCalls:false},null,2));
}finally{rmSync(scratch,{recursive:true,force:true});}
