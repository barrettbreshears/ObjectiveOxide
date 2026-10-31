import assert from 'node:assert/strict';

export function checkedNativeSmokeResult(command, args, result) {
  try {
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.ok(Buffer.isBuffer(result.stdout), 'native child stdout must be a Buffer');
    assert.ok(Buffer.isBuffer(result.stderr), 'native child stderr must be a Buffer');
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stderr.length, 0, result.stderr.toString());
    return result.stdout;
  } catch (cause) {
    const error = new Error(
      `native smoke child ${JSON.stringify({ command, args })} failed: ${cause.message}`,
      { cause: result.error ?? cause },
    );
    Object.assign(error, {
      command, args: [...args], status: result.status ?? null,
      signal: result.signal ?? null, errorCode: result.error?.code ?? null,
    });
    throw error;
  }
}
