import assert from 'node:assert/strict';
import { test } from 'node:test';
import { parseUniqueJson } from './unique-json.mjs';

test('retains standard JSON values, whitespace, escapes and independent object scopes', () => {
  for (const text of ['null', 'true', '123e-2', '"key: { [ \\\""',
    ' { "key" : 1, "nested": [{"key":2},{"key":3}], "other": {"key":4} } ',
    '{"__proto__":1,"constructor":2,"\\u0061":3,"text":"{ \\\"a\\\":1 }"}',
    '[[],{},[{}],"[]{}",false]']) {
    assert.deepEqual(parseUniqueJson(text), JSON.parse(text));
  }
});

test('rejects duplicate decoded keys at every object scope without echoing keys or values', () => {
  for (const text of ['{"a":1,"a":2}', '{"a":1,"\\u0061":2}',
    '{"outer":{"a":1,"a":2}}', '[{"a":1,"a":2}]',
    '{"a":[],"a":{}}', '{"__proto__":1,"__proto__":2}',
    '{"\\ud83d\\ude00":1,"\u{1f600}":2}', '{"\\ud800":1,"\\ud800":2}',
    '{"credential-sentinel":0,"credential-sentinel":1}']) {
    assert.throws(() => parseUniqueJson(text), error => error.message === 'duplicate JSON object key');
  }
});

test('leaves malformed grammar and trailing documents refused by the standard parser', () => {
  for (const text of ['', '{', '[1,]', '{"a":1,}', '{"a":1}{}', '{"a":"\\x"}', 'NaN']) {
    assert.throws(() => parseUniqueJson(text), SyntaxError);
  }
  for (const value of [null, {}, 1, Buffer.from('{}')]) {
    assert.throws(() => parseUniqueJson(value), TypeError);
  }
});
