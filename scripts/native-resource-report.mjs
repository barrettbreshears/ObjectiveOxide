import assert from 'node:assert/strict';

export function parseResourceReport(stderr) {
  const text = stderr.toString('utf8');
  const prefix = 'native-resource ';
  assert.ok(text.startsWith(prefix) && text.endsWith('\n'), 'missing native resource report');
  assert.equal(text.split('\n').length, 2, 'unexpected native diagnostics');
  const record = JSON.parse(text.slice(prefix.length, -1));
  const fields = ['elapsedNanoseconds', 'userMicroseconds', 'systemMicroseconds',
    'peakResidentBytes', 'exitCode', 'signal', 'timedOut'];
  assert.deepEqual(Object.keys(record).sort(), fields.sort(), 'invalid resource fields');
  for (const field of fields.filter(field => field !== 'timedOut')) {
    assert.ok(Number.isSafeInteger(record[field]) && record[field] >= 0, `invalid resource ${field}`);
  }
  assert.ok(record.peakResidentBytes > 0, 'missing peak resident measurement');
  assert.ok(record.exitCode <= 255 && record.signal <= 127, 'invalid resource termination');
  assert.equal(typeof record.timedOut, 'boolean');
  return record;
}
