import assert from 'node:assert/strict';
import test from 'node:test';
import { utf8BodyCorpus, utf8BodyVectors } from './native-body-utf8-corpus.mjs';

test('UTF-8 body vectors agree with a strict independent decoder', () => {
  for (const vector of utf8BodyVectors()) {
    const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
    const bytes = Uint8Array.from(vector.bytes);
    if (vector.error) {
      assert.throws(() => decoder.decode(bytes));
      assert.equal(vector.value, '');
    } else {
      assert.equal(decoder.decode(bytes), vector.value);
      assert.equal(vector.offset, -1);
    }
  }
});

test('UTF-8 native corpus is deterministic and bounded', () => {
  const corpus = utf8BodyCorpus();
  assert.deepEqual(corpus, utf8BodyCorpus());
  assert.ok(Buffer.byteLength(corpus.source) < 40000);
  assert.ok(Buffer.byteLength(corpus.output) < 65536);
  assert.equal(corpus.coverage.singleOctets, 256);
  assert.equal(corpus.coverage.validVectors, 13);
  assert.equal(corpus.coverage.vectors, 37);
});
