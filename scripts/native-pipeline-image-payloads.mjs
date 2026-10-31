import assert from 'node:assert/strict';
import {join} from 'node:path';
import {createHash} from 'node:crypto';
import {verifyPipelineBuild} from './native-pipeline-build-artifacts.mjs';
import {pipelineSnapshotPaths} from './native-pipeline-snapshots.mjs';
import {readCheckedFile} from './checked-file-read.mjs';

const entries = {capture:'oox-compiler-capture.oox', body:'oox-compiler-body.oox',
  pipeline:'oox-compiler-pipeline.oox', backend:'runtime/native-staged-backend.oox'};
const hash = b => createHash('sha256').update(b).digest('hex');

export function pipelineCompilerInventorySha256(payloads) {
  const paths = pipelineSnapshotPaths.filter(p => !['bin/oox','share/bootstrap-verification.json'].includes(p)).sort();
  assert.ok(payloads instanceof Map);
  assert.deepEqual([...payloads.keys()].sort(),paths);
  const rows = paths.map(path => {
    const bytes = payloads.get(path);
    assert.ok(Buffer.isBuffer(bytes) && bytes.length > 0 && bytes.length <= 8388608);
    return path+'\t'+bytes.length+'\t'+hash(bytes)+'\n';
  });
  return hash(Buffer.from(rows.join('')));
}

// Admit saved local compiler payloads and derive separately bound evidence.
// This does not supply a launcher, write an image, or authenticate a producer.
export function loadPipelineImagePayloads(directory, receiptSha256, {sourceRoot = null} = {}) {
  const {receipt,payloads} = verifyPipelineBuild(directory,receiptSha256);
  const sourcePaths = pipelineSnapshotPaths.filter(p => p.startsWith('src/')).map(p => p.slice(4));
  assert.deepEqual(receipt.sources.filter(s => s.path.endsWith('.oox')).map(s => s.path).sort(),
    [...sourcePaths].sort(), 'saved compiler source closure differs');
  const sources = new Map(receipt.sources.map(s => [s.path,s.artifact]));
  const mapped = new Map();
  for (const [name,entry] of Object.entries(entries)) {
    assert.equal(receipt.proof.units[name].entry,entry,'saved stage entry differs');
    const c = payloads.get(name+'.c'), ir = payloads.get(name+'.ooxbc');
    assert.ok(c.subarray(0,34).toString().startsWith('#define _POSIX_C_SOURCE 200809L\n'),'invalid saved C framing');
    assert.ok(ir.subarray(0,15).toString().startsWith('oox-bytecode 1\n'),'invalid saved bytecode framing');
    mapped.set(name==='pipeline'?'bin/oox-native':'bin/oox-'+name,payloads.get(name));
    mapped.set('share/'+name+'.c',c);
    mapped.set('share/'+name+'.ooxbc',ir);
  }
  for (const path of sourcePaths) {
    const bytes = payloads.get(sources.get(path));
    new TextDecoder('utf-8',{fatal:true}).decode(bytes);
    if (sourceRoot !== null) {
      const current = readCheckedFile(join(sourceRoot,path),8388608);
      assert.ok(current.equals(bytes),'saved compiler source differs from current source: '+path);
    }
    mapped.set('src/'+path,bytes);
  }
  const expected = pipelineSnapshotPaths.filter(p => !['bin/oox','share/bootstrap-verification.json'].includes(p));
  assert.deepEqual([...mapped.keys()].sort(),[...expected].sort());
  const compilerInventorySha256 = pipelineCompilerInventorySha256(mapped);
  const bootstrapEvidence = Buffer.from(JSON.stringify({formatVersion:1,kind:'objective-oxide-staged-bootstrap',
    platform:receipt.platform,architecture:receipt.architecture,buildReceiptSha256:receiptSha256,
    compilerInventorySha256,stages:4,checks:84,secondGenerationExecuted:true,exactReproduction:true,
    physicalResourceAcceptance:false,producerAuthenticated:false,installed:false,deployed:false,
    imageExported:false,productionAccepted:false})+'\n');
  return {payloads:mapped,receiptSha256,platform:receipt.platform,architecture:receipt.architecture,
    compilerInventorySha256,bootstrapEvidence,
    compilerPayloadFiles:mapped.size,compilerPayloadBytes:[...mapped.values()].reduce((n,b)=>n+b.length,0),
    localStagePermissionsVerified:true,currentCompilerSourcesVerified:sourceRoot!==null,
    launcherIncluded:false,bootstrapEvidenceIncluded:false,actualImageVerified:false,
    installed:false,deployed:false,imageExported:false};
}
