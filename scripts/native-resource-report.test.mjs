import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseResourceReport } from './native-resource-report.mjs';

const record = { elapsedNanoseconds: 10, userMicroseconds: 1, systemMicroseconds: 1,
  peakResidentBytes: 1024, exitCode: 0, signal: 0, timedOut: false };
const encode = value => `native-resource ${JSON.stringify(value)}\n`;

test('resource reports preserve valid Buffer/string captures without mutation', () => {
  const text = encode(record), bytes = Buffer.from(text), before = Buffer.from(bytes);
  assert.deepEqual(parseResourceReport(text), record);
  assert.deepEqual(parseResourceReport(bytes), record);
  assert.deepEqual(bytes, before);
});

test('every resource field rejects literal and escaped-equivalent duplicate keys', () => {
  const clean = JSON.stringify(record);
  for (const key of Object.keys(record)) {
    const field = JSON.stringify(key);
    const alias = `"\\u${key.charCodeAt(0).toString(16).padStart(4, '0')}${key.slice(1)}"`;
    for (const shadow of [field, alias]) {
      const json = clean.replace(`${field}:`, `${shadow}:null,${field}:`);
      assert.deepEqual(JSON.parse(json), record);
      const text = `native-resource ${json}\n`, bytes = Buffer.from(text);
      for (const capture of [text, bytes]) {
        assert.throws(() => parseResourceReport(capture), /duplicate JSON object key/);
      }
      assert.equal(bytes.toString(), text);
    }
  }
  assert.deepEqual(parseResourceReport(encode(record)), record);
});

test('resource reports refuse invalid encoding, BOM and noncapture types', () => {
  const text = encode(record);
  for (const capture of [Buffer.from([255]), Buffer.concat([Buffer.from('native-resource {"'), Buffer.from([255]), Buffer.from('":0}\n')]),
    Buffer.concat([Buffer.from([239, 187, 191]), Buffer.from(text)]), '\ud800', null, {}, 1, Buffer.alloc(0)]) {
    assert.throws(() => parseResourceReport(capture));
  }
});

test('resource reports accept exactly 4 KiB and refuse one byte beyond before parsing', () => {
  const text = encode(record);
  const padded = text.slice(0, -1) + ' '.repeat(4096 - Buffer.byteLength(text)) + '\n';
  assert.equal(Buffer.byteLength(padded), 4096);
  for (const capture of [padded, Buffer.from(padded)]) assert.deepEqual(parseResourceReport(capture), record);
  for (const capture of [padded + ' ', Buffer.from(padded + ' ')]) {
    assert.throws(() => parseResourceReport(capture), /invalid native resource capture size\/type/);
  }
});
