import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { instrument, replaceOnce } from './native-self-profile.mjs';

test('diagnostic instrumentation changes only explicit resource anchors', () => {
  const source = readFileSync(new URL('../build/native-compiler.c', import.meta.url), 'utf8');
  const diagnostic = instrument(source);
  assert.ok(diagnostic.includes('#define DEFAULT_INSTRUCTION_LIMIT 1000000000'));
  assert.ok(diagnostic.includes('arena[16777216]'));
  assert.ok(diagnostic.includes('#define DEFAULT_OUTPUT_LIMIT 8388608'));
  assert.ok(diagnostic.includes('output_bytes>output_limit-v.length-1'));
  assert.ok(diagnostic.includes('arena request=%zu live=%zu'));
  assert.ok(diagnostic.includes('now.tv_sec-started.tv_sec>180'));
  assert.ok(diagnostic.includes('if(n>8388608)die("string byte limit exceeded")'));
  assert.equal(instrument(source, true),
    replaceOnce(diagnostic, 'arena[16777216]', 'arena[67108864]'));
  assert.ok(source.includes('#define DEFAULT_INSTRUCTION_LIMIT 50000000'));
});

test('unknown or ambiguous generated layouts fail closed', () => {
  assert.throws(() => replaceOnce('missing', 'anchor', 'replacement'));
  assert.throws(() => replaceOnce('anchor anchor', 'anchor', 'replacement'));
  assert.throws(() => instrument('unrecognized C'));
});
