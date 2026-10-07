import assert from 'node:assert/strict';
import { test } from 'node:test';
import { headerCorpus, headerVectors } from './native-http-header-corpus.mjs';

test('header oracle preserves field order and OWS without comma splitting', () => {
  const token = /^[!#$%&'*+\-.^_`|~0-9A-Za-z]+$/;
  for (const { raw, name, values, error } of headerVectors()) {
    if (!token.test(name)) {
      assert.equal(error, 'invalid HTTP header query');
      continue;
    }
    if (error) continue;
    const actual = raw ? raw.slice(0, -2).split('\r\n')
      .map(line => [line.slice(0, line.indexOf(':')), line.slice(line.indexOf(':') + 1)])
      .filter(([field]) => field.toLowerCase() === name.toLowerCase())
      .map(([, value]) => value.replace(/^[ \t]+|[ \t]+$/g, '')) : [];
    assert.deepEqual(actual, values);
  }
});

test('header corpus is deterministic and bounded', () => {
  assert.deepEqual(headerCorpus(), headerCorpus());
  const corpus = headerCorpus();
  assert.ok(corpus.coverage.vectors >= 30);
  assert.equal(corpus.coverage.queryCodepoints, 256);
  assert.ok(Buffer.byteLength(corpus.source) < 40000);
  assert.ok(Buffer.byteLength(corpus.output) < 64000);
});
