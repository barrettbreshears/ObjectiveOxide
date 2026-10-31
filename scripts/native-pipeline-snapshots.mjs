import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {parseUniqueJson} from './unique-json.mjs';

export const pipelineSnapshotPaths = Object.freeze([
  'bin/oox', 'bin/oox-native', 'bin/oox-capture', 'bin/oox-body', 'bin/oox-backend',
  'share/bootstrap-verification.json',
  ...['pipeline', 'capture', 'body', 'backend'].flatMap(n => ['share/'+n+'.c', 'share/'+n+'.ooxbc']),
  ...['oox-compiler-pipeline.oox', 'oox-compiler-capture.oox', 'oox-compiler-body.oox',
    'oox-captured-compiler.oox', 'oox-captured-bytecode.oox', 'oox-source-collector.oox',
    'compiler/ooxc.oox', 'runtime/native-compiler-pipeline.oox', 'runtime/native-pipeline-build.oox',
    'runtime/native-compiler-backend.oox', 'runtime/native-staged-backend.oox', 'runtime/native-c.oox',
    'runtime/compiler-stage-receipt.oox', 'runtime/import-graph.oox', 'runtime/source-path.oox',
    'runtime/source-syntax.oox', 'runtime/json-syntax-parser.oox', 'runtime/json-string-codec.oox']
    .map(p => 'src/'+p),
]);
export const pipelineRetainedByteLimit = 16 * 1024 * 1024;
const nativeSnapshotByteLimit = 8 * 1024 * 1024;
const hash = b => createHash('sha256').update(b).digest('hex');

export function assertNativeSnapshotAcknowledgement(result) {
  assert.ok(result && !result.error && result.status === 0 && result.signal === null && !result.timedOut && !result.cancelled, 'native snapshot verification failed');
  assert.ok(Buffer.isBuffer(result.stdout) && result.stdout.equals(Buffer.from('\n')) && Buffer.isBuffer(result.stderr) && result.stderr.length === 0, 'invalid native snapshot acknowledgement');
}

// verifyFile is a trusted synchronous native-process adapter, not an authority
// supplied by the image. It must run the language-owned selected-file policy.
export function verifyPipelineSnapshots({manifest, expectedSha256, payloads, verifyFile}) {
  assert.ok(Buffer.isBuffer(manifest) && manifest.length > 0 && manifest.length <= 65536, 'invalid manifest bytes');
  assert.match(expectedSha256, /^[0-9a-f]{64}$/, 'invalid pinned manifest digest');
  const pinned = Buffer.from(manifest);
  assert.equal(hash(pinned), expectedSha256, 'manifest digest mismatch');
  const text = new TextDecoder('utf-8', {fatal:true}).decode(pinned);
  assert.ok([...text].length <= 16384, 'manifest character limit exceeded');
  const document = parseUniqueJson(text);
  assert.equal(document.formatVersion, 4, 'staged manifest required');
  assert.ok(Array.isArray(document.files) && document.files.length === 32, 'incomplete snapshot inventory');
  assert.ok(payloads instanceof Map && payloads.size === 32, 'incomplete snapshot payloads');
  assert.equal(typeof verifyFile, 'function', 'native verifier adapter required');
  const records = new Map();
  let total = pinned.length;
  for (const record of document.files) {
    assert.ok(record && typeof record === 'object' && !Array.isArray(record), 'invalid snapshot record');
    assert.deepEqual(Object.keys(record).sort(), ['bytes', 'path', 'sha256']);
    assert.ok(pipelineSnapshotPaths.includes(record.path) && !records.has(record.path), 'invalid snapshot path');
    assert.ok(Number.isSafeInteger(record.bytes) && record.bytes > 0 && record.bytes <= nativeSnapshotByteLimit-pinned.length, 'snapshot exceeds native batch budget');
    assert.match(record.sha256, /^[0-9a-f]{64}$/);
    total += record.bytes;
    assert.ok(total <= pipelineRetainedByteLimit, 'staged retained snapshot byte limit exceeded');
    const value = payloads.get(record.path);
    assert.ok(Buffer.isBuffer(value) && value.length === record.bytes, 'snapshot size mismatch');
    records.set(record.path, record);
  }
  // Copy the entire admitted inventory before calling any adapter; later caller
  // mutations cannot change a snapshot between verification and consumption.
  const retained = new Map(pipelineSnapshotPaths.map(path => [path, Buffer.from(payloads.get(path))]));
  for (const path of pipelineSnapshotPaths) {
    const bytes = retained.get(path), record = records.get(path);
    assert.equal(hash(bytes), record.sha256, 'snapshot digest mismatch');
    const offered = Buffer.from(bytes), offeredManifest = Buffer.from(pinned);
    const result = verifyFile({path, bytes:offered, manifest:offeredManifest, expectedSha256});
    assertNativeSnapshotAcknowledgement(result);
    assert.ok(offered.equals(bytes) && offeredManifest.equals(pinned), 'native adapter changed offered snapshot');
  }
  return {manifest:pinned, manifestSha256:expectedSha256, payloads:retained,
    verifiedFiles:32, retainedBytes:total, nativeSnapshotByteLimit,
    retainedByteLimit:pipelineRetainedByteLimit, actualImageVerified:false,
    executablePermissionsVerified:false, bootstrapEvidenceVerified:false,
    installed:false, deployed:false, imageExported:false};
}
