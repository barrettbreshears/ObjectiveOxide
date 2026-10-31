import assert from 'node:assert/strict';
import test from 'node:test';
import { checkedNativeSmokeResult } from './native-smoke-result.mjs';

const success = () => ({
  status: 0, signal: null, stdout: Buffer.from('oox-bytecode 1\n'), stderr: Buffer.alloc(0),
});

test('native smoke result preserves exact successful bytes and inputs', () => {
  const args = Object.freeze(['--config', 'compiler.mode', 'bytecode']);
  const result = Object.freeze(success());
  assert.equal(checkedNativeSmokeResult('/native', args, result), result.stdout);
  assert.deepEqual(args, ['--config', 'compiler.mode', 'bytecode']);
});

test('native smoke spawn failure retains original error identity and argv snapshot', () => {
  const cause = Object.assign(new Error('timed out'), { code: 'ETIMEDOUT' });
  const args = ['--config', 'compiler.input', 'oox-package-linked.oox'];
  let caught;
  try { checkedNativeSmokeResult('/native', args, { ...success(), error: cause }); }
  catch (error) { caught = error; }
  assert.equal(caught.cause, cause);
  assert.equal(caught.errorCode, 'ETIMEDOUT');
  assert.match(caught.message, /oox-package-linked\.oox/);
  args.push('changed');
  assert.deepEqual(caught.args, ['--config', 'compiler.input', 'oox-package-linked.oox']);
});

test('native smoke nonzero exit identifies failing operation and preserves diagnostics', () => {
  assert.throws(() => checkedNativeSmokeResult('/compiler', ['lower', 'input.ooxbc'], {
    ...success(), status: 1, stderr: Buffer.from('native-error: instruction budget exceeded'),
  }), error => {
    assert.equal(error.command, '/compiler');
    assert.equal(error.status, 1);
    assert.deepEqual(error.args, ['lower', 'input.ooxbc']);
    assert.match(error.message, /instruction budget exceeded/);
    assert.match(error.message, /input\.ooxbc/);
    assert.ok(error.cause instanceof assert.AssertionError);
    return true;
  });
});

test('native smoke signal termination cannot become a successful result', () => {
  assert.throws(() => checkedNativeSmokeResult('/native', [], {
    ...success(), status: null, signal: 'SIGTERM',
  }), error => error.status === null && error.signal === 'SIGTERM');
});

test('native smoke rejects stderr on an otherwise successful child', () => {
  assert.throws(() => checkedNativeSmokeResult('/native', [], {
    ...success(), stderr: Buffer.from('warning'),
  }), /warning/);
});

test('native smoke rejects a missing stdout buffer', () => {
  assert.throws(() => checkedNativeSmokeResult('/native', [], {
    ...success(), stdout: null,
  }), /stdout must be a Buffer/);
});

test('native smoke rejects a missing stderr buffer', () => {
  assert.throws(() => checkedNativeSmokeResult('/native', [], {
    ...success(), stderr: null,
  }), /stderr must be a Buffer/);
});

test('native smoke operation context escapes argument line breaks', () => {
  assert.throws(() => checkedNativeSmokeResult('/path with spaces', ['one\ntwo', ''], {
    ...success(), status: 1, stderr: Buffer.from('failed'),
  }), error => {
    assert.ok(error.message.includes('one\\ntwo'));
    assert.deepEqual(error.args, ['one\ntwo', '']);
    return true;
  });
});
