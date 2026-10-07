import assert from 'node:assert/strict';
import { MIMEType } from 'node:util';
import test from 'node:test';
import { mediaVectors, mediaCorpus } from './native-http-media-corpus.mjs';

test('accepted media corpus agrees with the independent Node MIME parser', () => {
  for (const vector of mediaVectors().filter(v => !v.error)) {
    const parsed = new MIMEType(vector.raw);
    assert.equal(parsed.essence, vector.essence);
    assert.deepEqual(Object.fromEntries(parsed.params), vector.parameters);
  }
});

test('media corpus covers atomic failure and exact resource boundaries deterministically', () => {
  const vectors = mediaVectors();
  for (const v of vectors.filter(v => v.error)) {
    assert.equal(v.essence, '');
    assert.deepEqual(v.parameters, {});
    assert.equal(v.utf8Error, v.error);
  }
  const corpus = mediaCorpus();
  assert.deepEqual(corpus, mediaCorpus());
  assert.equal(corpus.coverage.quotedCodepoints, 256);
  assert.ok(vectors.some(v => v.raw.length === 1024 && !v.error));
  assert.ok(vectors.some(v => v.raw.length === 1025 && v.error));
  assert.ok(Buffer.byteLength(corpus.source) < 40000);
  assert.ok(Buffer.byteLength(corpus.output) < 65536);
});
