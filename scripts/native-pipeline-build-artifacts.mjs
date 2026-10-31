import assert from 'node:assert/strict';
import fs from 'node:fs';
import {join,resolve} from 'node:path';
import {createHash} from 'node:crypto';
import {readCheckedFile} from './checked-file-read.mjs';
import {parseUniqueJson} from './unique-json.mjs';

const stages=['capture','body','pipeline','backend'];
const hash=b=>createHash('sha256').update(b).digest('hex');
const exact=(v,keys)=>{assert.ok(v&&typeof v==='object'&&!Array.isArray(v));assert.deepEqual(Object.keys(v).sort(),[...keys].sort());};
function proof(report){
 exact(report,['kind','formatVersion','results','inputSha256','units','languageOwnedSequencing','receiptDigestBound','sourceDirectoryDescriptorForwarded','generatedFixtureDriver','fullStagedCompilerSelfReproductionAccepted','publicPipelineIntegrated','defaultCommandMigrated','imageFormatMigrated','productionAccepted','installed','deployed','imageExported','liveProviderCalls']);
 assert.equal(report.kind,'native-compiler-pipeline-smoke');assert.equal(report.formatVersion,1);
 assert.deepEqual(report.results.map(r=>r.sanitized),[false,true]);
 const receiptMode=Object.hasOwn(report.results[0],'receiptModeChecks');
 for(const r of report.results){
  exact(r,['sanitized','checks','stageUnitsReproduced','completeBytecodeAndCParity','fullPipelineSelfReproduction','secondGenerationExecuted','unchangedResourceProfile','substitutionAndFramingRefusals','buildAndPublicationChecks',...(receiptMode?['receiptModeChecks','receiptStageRefusals','receiptModePublishesArtifacts']:[])]);
  assert.equal(r.checks,receiptMode?56:42);assert.equal(r.stageUnitsReproduced,4);
  for(const key of ['completeBytecodeAndCParity','fullPipelineSelfReproduction','secondGenerationExecuted','unchangedResourceProfile'])assert.equal(r[key],true);
  assert.equal(r.substitutionAndFramingRefusals,11);assert.equal(r.buildAndPublicationChecks,9);
  if(receiptMode){assert.equal(r.receiptModeChecks,3);assert.equal(r.receiptStageRefusals,11);assert.equal(r.receiptModePublishesArtifacts,false);}
 }
 for(const key of ['languageOwnedSequencing','receiptDigestBound','sourceDirectoryDescriptorForwarded','fullStagedCompilerSelfReproductionAccepted'])assert.equal(report[key],true);
 for(const key of ['generatedFixtureDriver','publicPipelineIntegrated','defaultCommandMigrated','imageFormatMigrated','productionAccepted','installed','deployed','imageExported','liveProviderCalls'])assert.equal(report[key],false);
 exact(report.units,stages);
 assert.ok(report.inputSha256&&typeof report.inputSha256==='object'&&!Array.isArray(report.inputSha256));
 for(const value of Object.values(report.inputSha256))assert.match(value,/^[a-f0-9]{64}$/);
 for(const name of stages){const unit=report.units[name];exact(unit,['entry','cSha256','bytecodeSha256']);assert.equal(typeof unit.entry,'string');assert.match(unit.cSha256,/^[a-f0-9]{64}$/);assert.match(unit.bytecodeSha256,/^[a-f0-9]{64}$/);}
}

// Local build retention only. This neither writes an image nor authenticates its producer.
export function retainPipelineBuild(root,{inputs,units,report}){
 proof(report);assert.ok(inputs instanceof Map);exact(units,stages);
 assert.deepEqual([...inputs.keys()].sort(),Object.keys(report.inputSha256).sort());
 const payloads=[];
 for(const name of stages){const unit=units[name];assert.equal(unit.entry,report.units[name].entry);for(const[field,suffix,expected]of [['binary','',null],['c','.c',report.units[name].cSha256],['ir','.ooxbc',report.units[name].bytecodeSha256]]){const bytes=unit[field];assert.ok(Buffer.isBuffer(bytes)&&bytes.length>0&&bytes.length<=8388608);if(expected)assert.equal(hash(bytes),expected);payloads.push({path:name+suffix,bytes,mode:field==='binary'?0o700:0o600});}}
 const sources=[];
 for(const[path,bytes]of inputs){assert.ok(Buffer.isBuffer(bytes)&&bytes.length>0&&bytes.length<=8388608);assert.equal(hash(bytes),report.inputSha256[path]);const artifact='input-'+String(sources.length).padStart(3,'0');sources.push({path,artifact});payloads.push({path:artifact,bytes,mode:0o600});}
 const parent=join(resolve(root),'build'),parentStat=fs.lstatSync(parent,{bigint:true});assert.ok(parentStat.isDirectory()&&!parentStat.isSymbolicLink(),'invalid local build parent');
 const directory=fs.mkdtempSync(join(parent,'verified-pipeline-'));fs.chmodSync(directory,0o700);
 const identity=fs.lstatSync(directory,{bigint:true});
 function owned(){const s=fs.lstatSync(directory,{bigint:true});assert.ok(s.isDirectory()&&s.dev===identity.dev&&s.ino===identity.ino&&(s.mode&0o7777n)===0o700n,'local build directory changed');}
 function write(path,bytes,mode){owned();const target=join(directory,path),fd=fs.openSync(target,fs.constants.O_WRONLY|fs.constants.O_CREAT|fs.constants.O_EXCL|fs.constants.O_NOFOLLOW,mode);try{fs.fchmodSync(fd,mode);fs.writeFileSync(fd,bytes);fs.fsyncSync(fd);}finally{fs.closeSync(fd);}owned();assert.ok(readCheckedFile(target,8388608,s=>assert.equal(Number(s.mode&0o7777n),mode)).equals(bytes));}
 const files=[];
 for(const item of payloads){write(item.path,item.bytes,item.mode);files.push({path:item.path,bytes:item.bytes.length,sha256:hash(item.bytes),mode:item.mode});}
 const receipt={kind:'objective-oxide-native-pipeline-local-build',formatVersion:1,platform:process.platform,architecture:process.arch,files,sources,proof:report,imageExported:false,installed:false,deployed:false};
 const bytes=Buffer.from(JSON.stringify(receipt,null,2)+'\n');assert.ok(bytes.length<=262144);write('build-receipt.json',bytes,0o600);
 const receiptSha256=hash(bytes);verifyPipelineBuild(directory,receiptSha256);
 return {directory,receiptSha256,files:files.length,stageExecutables:4,imageExported:false,installed:false,deployed:false};
}

export function verifyPipelineBuild(directory,expectedReceiptSha256){
 assert.match(expectedReceiptSha256,/^[a-f0-9]{64}$/);
 directory=resolve(directory);const identity=fs.lstatSync(directory,{bigint:true});assert.ok(identity.isDirectory()&&!identity.isSymbolicLink()&&(identity.mode&0o7777n)===0o700n,'invalid local build directory');
 const bytes=readCheckedFile(join(directory,'build-receipt.json'),262144,s=>assert.equal(s.mode&0o7777n,0o600n));assert.equal(hash(bytes),expectedReceiptSha256,'local build receipt digest mismatch');
 const receipt=parseUniqueJson(new TextDecoder('utf-8',{fatal:true}).decode(bytes));
 exact(receipt,['kind','formatVersion','platform','architecture','files','sources','proof','imageExported','installed','deployed']);
 assert.equal(receipt.kind,'objective-oxide-native-pipeline-local-build');assert.equal(receipt.formatVersion,1);assert.equal(receipt.platform,process.platform);assert.equal(receipt.architecture,process.arch);
 for(const key of ['imageExported','installed','deployed'])assert.equal(receipt[key],false);
 proof(receipt.proof);assert.ok(Array.isArray(receipt.sources)&&receipt.sources.length>0&&receipt.sources.length<=64);
 const allowed=new Map(stages.flatMap(n=>[[n,0o700],[n+'.c',0o600],[n+'.ooxbc',0o600]]));const sourceNames=new Set();
 receipt.sources.forEach((source,i)=>{exact(source,['path','artifact']);assert.equal(typeof source.path,'string');assert.ok(Object.hasOwn(receipt.proof.inputSha256,source.path));assert.ok(!sourceNames.has(source.path));sourceNames.add(source.path);assert.equal(source.artifact,'input-'+String(i).padStart(3,'0'));allowed.set(source.artifact,0o600);});
 assert.deepEqual([...sourceNames].sort(),Object.keys(receipt.proof.inputSha256).sort());assert.equal(receipt.files.length,allowed.size);const payloads=new Map();
 for(const record of receipt.files){exact(record,['path','bytes','sha256','mode']);assert.ok(allowed.has(record.path)&&!payloads.has(record.path),'unexpected/duplicate local build path');assert.equal(record.mode,allowed.get(record.path));assert.ok(Number.isSafeInteger(record.bytes)&&record.bytes>0&&record.bytes<=8388608);assert.match(record.sha256,/^[a-f0-9]{64}$/);const file=readCheckedFile(join(directory,record.path),record.bytes,s=>assert.equal(Number(s.mode&0o7777n),record.mode));assert.equal(file.length,record.bytes);assert.equal(hash(file),record.sha256,'local build artifact digest mismatch');payloads.set(record.path,file);}
 assert.deepEqual(fs.readdirSync(directory).sort(),[...allowed.keys(),'build-receipt.json'].sort(),'unexpected local build contents');
 for(const name of stages){assert.equal(hash(payloads.get(name+'.c')),receipt.proof.units[name].cSha256);assert.equal(hash(payloads.get(name+'.ooxbc')),receipt.proof.units[name].bytecodeSha256);}
 for(const source of receipt.sources)assert.equal(hash(payloads.get(source.artifact)),receipt.proof.inputSha256[source.path]);
 const after=fs.lstatSync(directory,{bigint:true});assert.ok(after.isDirectory()&&after.dev===identity.dev&&after.ino===identity.ino&&after.mode===identity.mode,'local build directory changed');
 return {receipt,payloads};
}
