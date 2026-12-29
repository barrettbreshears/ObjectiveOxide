import assert from 'node:assert/strict';
import test from 'node:test';
import { checkEmission } from './compiler-execution.mjs';

function artifact(records, main = []) {
  return Buffer.from(['oox-bytecode 1', 'module main.oox', ...records, 'entry main', 'fn main', ...main, 'end'].join('\n'));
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

test('require the typed Result return and read its success payload', () => {
  const good = ['fn good', 'signature {"parameters":"","result":"Result<String, String>"}',
    'call Result.ok 1', 'return_value', 'end'];
  const main = ['call good 0', 'store_local result', 'load_local result', 'send valueOr: 1', 'call println 1'];
  checkEmission('T01', artifact(good, main));
  const untyped = good.map(line => line.replace('Result<String, String>', 'Result'));
  assert.throws(() => checkEmission('T01', artifact(untyped, main)), /missing signature/);
  assert.throws(() => checkEmission('T01', artifact(good, main.slice(0, 3))), /missing send valueOr/);
});

test('pass both local Results to the consumer and read each branch', () => {
  const show = ['fn show', 'signature {"parameters":"Result<Number, String>","result":"()"}',
    'load_local result', 'send isOk 0', 'send valueOr: 1', 'call println 1', 'send errorOr: 1', 'call println 1', 'end'];
  const value = ['call Result.ok 1', 'store_local value', 'load_local value', 'call show 1'];
  const failure = ['call Result.err 1', 'store_local failure', 'load_local failure', 'call show 1'];
  const main = [...value, ...failure];
  checkEmission('T23', artifact(show, main));
  assert.throws(() => checkEmission('T23', artifact(show, [...value, ...value])), /missing call Result.err/);
  const successOnly = show.map(line => line.replace('errorOr', 'valueOr'));
  assert.throws(() => checkEmission('T23', artifact(successOnly, main)), /missing send errorOr/);
});

test('verify the protocol selector and arity, even if the program prints the expected string', () => {
  checkEmission('T17', artifact(['msg set:', 'send_local c set: 1']));
  assert.throws(() => checkEmission('T17', artifact(['msg set:', 'send_local c set: 10'])), /missing send_local/);
});

test('both shared parameters must be read and receive the same owner', () => {
  const shared = ['fn f', 'signature {"parameters":"&String\\n&String","result":"()"}',
    'load_local a', 'call println 1', 'pop', 'load_local b', 'call println 1', 'pop', 'end'];
  const call = ['load_local x', 'load_local x', 'call f 2'];
  checkEmission('B07', artifact(shared, call));
  assert.throws(() => checkEmission('B07', artifact(shared, ['load_local y', ...call.slice(1)])), /missing load_local x/);
  const readFirstTwice = shared.map(line => line === 'load_local b' ? 'load_local a' : line);
  assert.throws(() => checkEmission('B07', artifact(readFirstTwice, call)), /missing load_local b/);
});

test('both exclusive borrows must precede the final owner read', () => {
  const signature = 'signature {"parameters":"&mut String","result":"()"}';
  const call = ['load_local x', 'call f 1', 'pop'];
  const f = ['fn f', signature, 'end'];
  const sequential = [...call, ...call, 'load_local x'];
  checkEmission('B20', artifact(f, sequential));
  assert.throws(() => checkEmission('B20', artifact(f, [...call, 'load_local x'])), /missing load_local/);
  assert.throws(() => checkEmission('B20', artifact(f.map(line => line.replace('&mut ', '&')), sequential)), /missing signature/);
});

test('the loop helper must emit a return and the caller must invoke it', () => {
  checkEmission('B23', artifact(['fn finish', 'return_unit', 'end'], ['call finish 0']));
  assert.throws(() => checkEmission('B23', artifact(['fn finish', 'end'], ['call finish 0'])), /missing return_unit/);
  assert.throws(() => checkEmission('B23', artifact(['fn finish', 'return_unit', 'end'])), /missing call finish/);
});
