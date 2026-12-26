import assert from 'node:assert/strict';
import test from 'node:test';
import { checkEmission } from './compiler-execution.mjs';

function artifact(records) {
  return Buffer.from(['oox-bytecode 1', 'module main.oox', ...records, 'entry main', 'fn main', 'end'].join('\n'));
}

test('check literal bytes before execution, including the exact signed maximum', () => {
  checkEmission('S01', artifact(['constant string "雪\\n\\r"']));
  assert.throws(() => checkEmission('S01', artifact(['constant string "雪\\n"'])), /constants/);
  checkEmission('S03', artifact(['constant number 9223372036854775807']));
  assert.throws(() => checkEmission('S03', artifact(['constant number 9223372036854775806'])), /constants/);
  assert.throws(() => checkEmission('S03', artifact(['constant number 9223372036854775807', 'capability filesystem'])),
    /requires a grant/);
});

test('distinguish an unknown escape from an escaped backslash and JSON-only escapes', () => {
  const values = ['constant string "aq"', 'constant string "a\\\\q"', 'constant string "bf/u0041雪"'];
  checkEmission('S18', artifact(values));
  assert.throws(() => checkEmission('S18', artifact(['constant string "a\\q"', ...values.slice(1)])), /constants/);
  assert.throws(() => checkEmission('S18', artifact([...values.slice(0, 2), 'constant string "bf/A雪"'])), /constants/);
});

test('distinguish diamond discovery from definition order and reject repeated shared definitions', () => {
  const discovery = ['import a.oox', 'import lib.oox', 'import b.oox'];
  const definitions = ['fn shared', 'fn left', 'fn right'];
  checkEmission('S12', artifact([...discovery, ...definitions]));
  const swapped = [...discovery].reverse();
  checkEmission('S12', artifact([...swapped, 'fn shared', 'fn right', 'fn left']), true);
  assert.throws(() => checkEmission('S12', artifact([...swapped, ...definitions]), true), /definitions/);
  assert.throws(() => checkEmission('S12', artifact([...discovery, ...definitions, 'fn shared'])), /definitions/);
  assert.throws(() => checkEmission('S12', artifact([...swapped, ...definitions])), /discovery/);
});

test('verify the protocol selector and arity, even if the program prints the expected string', () => {
  checkEmission('T17', artifact(['msg set:', 'send_local c set: 1']));
  assert.throws(() => checkEmission('T17', artifact(['msg set:', 'send_local c set: 10'])), /missing send_local/);
});
