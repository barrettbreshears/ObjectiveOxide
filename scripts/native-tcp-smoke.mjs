import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { createConnection, createServer } from 'node:net';
import { spawn, spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';

export const responses = {
  ok: 'HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok',
  missing: 'HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n',
  bad: 'HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n',
};

export function routingWireCases() {
  const response = (code, reason, body = '', allow = '', head = false) =>
    `HTTP/1.1 ${code} ${reason}\r\n${code === 204 ? '' : `Content-Length: ${Buffer.byteLength(body)}\r\n`}${allow ? `Allow: ${allow}\r\n` : ''}Connection: close\r\n\r\n${head ? '' : body}`;
  const rootAllow = 'GET, HEAD, POST, OPTIONS';
  const itemAllow = 'GET, HEAD, OPTIONS';
  return [
    ['GET', '/?query=value', responses.ok],
    ['GET', '/public/a%2Fb?q=one+two', response(200, 'OK', 'a/b|one two|token').replace('Connection: close', 'Content-Type: text/html; charset=utf-8\r\nConnection: close'), '', ['Cookie:session=token']],
    ['HEAD', '/public/site?q=x', response(200, 'OK', 'site|x|', '', true).replace('Connection: close', 'Content-Type: text/html; charset=utf-8\r\nConnection: close')],
    ['GET', '/items/a%2Fb?x=1', response(200, 'OK', 'a%2Fb')],
    ['HEAD', '/items/123?q=one', response(200, 'OK', '123', '', true)],
    ['GET', '/items/', responses.missing],
    ['PUT', '/', response(405, 'Method Not Allowed', '', rootAllow)],
    ['POST', '/items/id', response(405, 'Method Not Allowed', '', itemAllow)],
    ['OPTIONS', '/', response(204, 'No Content', '', rootAllow)],
    ['OPTIONS', '/items/id', response(204, 'No Content', '', itemAllow)],
    ['TRACE', '/', response(501, 'Not Implemented')],
    ['get', '/', response(501, 'Not Implemented')],
    ['GET', 'http://localhost/', responses.bad],
    ['GET', '/#fragment', responses.bad],
    ['GET', '/?x=%gg', responses.bad],
    ['GET', '//', responses.missing],
    ['GET', '/items/%00', response(200, 'OK', '%00')],
    ['GET', '/items/%0d%0a', response(200, 'OK', '%0d%0a')],
    ['POST', '/inspect/key?hello=world', response(201, 'Created', 'POST|/inspect/key|hello=world|x|3|key').replace('Connection: close', 'X-App: native\r\nConnection: close'), 'abc'],
    ['GET', '/inspect/key', response(405, 'Method Not Allowed', '', 'POST, OPTIONS')],
    ['OPTIONS', '/inspect/key', response(204, 'No Content', '', 'POST, OPTIONS')],
    ['POST', '/octets', response(200, 'OK', JSON.stringify(Array.from({ length: 256 }, (_, i) => i))), Buffer.from(Array.from({ length: 256 }, (_, i) => i))],
    ['POST', '/utf8', response(200, 'OK', 'a\u0000\u00e9\u{1f600}\ufeff\u{10ffff}'), Buffer.from('a\u0000\u00e9\u{1f600}\ufeff\u{10ffff}')],
    ...[[192, 128], [237, 160, 128], [244, 144, 128, 128], [255], [226, 40, 161]].map(bytes =>
      ['POST', '/utf8', response(400, 'Bad Request', 'invalid UTF-8 body'), Buffer.from(bytes)]),
    ['POST', '/utf8', response(400, 'Bad Request', 'incomplete UTF-8 body'), Buffer.from([240, 144, 128])],
    ['GET', '/headers', response(200, 'OK', '0|||[]')],
    ['GET', '/headers', response(200, 'OK', '1||Text/Plain; Charset="UTF-8"|[]'), '', ['cOnTeNt-TyPe:\t Text/Plain; Charset="UTF-8"\t ']],
    ['GET', '/headers', response(400, 'Bad Request', '2|ambiguous HTTP header||[]'), '', ['Content-Type:text/plain', 'CONTENT-TYPE:text/html']],
    ['GET', '/headers', response(200, 'OK', '0|||["a, b","c \\t d"]'), '', ['X-Field: a, b', 'x-FIELD:\tc \t d\t ']],
    ['GET', '/headers', response(200, 'OK', '0|||["",""]'), '', ['X-Field:', 'x-field:\t ']],
    ['GET', '/media', response(200, 'OK', '|||missing Content-Type')],
    ['GET', '/media', response(200, 'OK', 'text/plain||UTF-8|'), '', ['Content-Type:Text/Plain; Charset="UTF-8"']],
    ['GET', '/media', response(400, 'Bad Request', '|duplicate Content-Type parameter||duplicate Content-Type parameter'), '', ['Content-Type:text/plain;charset=utf-8;CHARSET=utf-8']],
    ['GET', '/media', response(400, 'Bad Request', '|ambiguous HTTP header||ambiguous HTTP header'), '', ['Content-Type:text/plain', 'Content-Type:text/plain']],
    ['GET', '/media', response(200, 'OK', 'text/plain||latin1|unsupported Content-Type charset'), '', ['Content-Type:text/plain;charset=latin1']],
    ['POST', '/form', response(200, 'OK', '\u00e9&=+ '), 'text=%c3%a9%26%3d%2b+', ['Content-Type:application/x-www-form-urlencoded']],
    ['POST', '/form', response(200, 'OK', '\u00e9'), 'text=\u00e9', ['Content-Type:application/x-www-form-urlencoded']],
    ['POST', '/form', response(200, 'OK', ''), 'text=', ['Content-Type:application/x-www-form-urlencoded']],
    ['POST', '/form', response(400, 'Bad Request', 'ambiguous HTTP form field'), 'text=a&text=b', ['Content-Type:application/x-www-form-urlencoded']],
    ['POST', '/form', response(400, 'Bad Request', 'invalid HTTP form escape'), 'text=%GG', ['Content-Type:application/x-www-form-urlencoded']],
    ['POST', '/form', response(400, 'Bad Request', 'invalid UTF-8 body'), 'text=%C0%AF', ['Content-Type:application/x-www-form-urlencoded']],
    ['POST', '/form', response(400, 'Bad Request', 'unsupported Content-Type charset'), 'text=a', ['Content-Type:application/x-www-form-urlencoded;charset=latin1']],
    ['POST', '/form', response(400, 'Bad Request', 'unsupported HTTP form media type'), 'text=a', ['Content-Type:text/plain']],
    ['POST', '/form', response(400, 'Bad Request', 'missing Content-Type'), 'text=a'],
    ['POST', '/legacy-form', response(200, 'OK', 'first'), 'text=first&text=second'],
    ['POST', '/legacy-form', response(200, 'OK', '%GG%2%'), 'text=%GG%2%'],
    ['POST', '/legacy-form', response(200, 'OK', '\ufffd'), 'text=%E2%82'],
    ['POST', '/legacy-form', response(200, 'OK', '\ufffd\ufffd\ufffd'), 'text=%ED%A0%80'],
    ['POST', '/legacy-form', response(200, 'OK', '\u00e9'), 'text=\u00e9'],
    ['POST', '/legacy-form', response(200, 'OK', '\ufffdA'), Buffer.concat([Buffer.from('text='), Buffer.from([240, 144, 128, 65])])],
    ['POST', '/legacy-form', response(200, 'OK', 'a'), 'text=a', ['Content-Type:application/x-www-form-urlencoded;charset=latin1']],
    ['POST', '/legacy-form', response(200, 'OK', 'a'), 'text=a', ['Content-Type:text/plain']],
    ['POST', '/legacy-form', response(200, 'OK', 'a'), 'text=a', ['Content-Type:text/plain', 'Content-Type:text/html']],
    ['POST', '/legacy-form', response(200, 'OK', ''), 'text='],
    ['POST', '/legacy-form', response(200, 'OK', ''), 'other=x'],
    ['POST', '/legacy-form?text=query', response(200, 'OK', '')],
    ['POST', '/legacy-form', response(200, 'OK', 'value'), '%74ext=value'],
    ['POST', '/legacy-form', response(200, 'OK', '\u0000\r\n'), 'text=%00%0d%0a'],
    ['POST', '/legacy-form', response(200, 'OK', '%\u20ac'), 'text=%\u20ac'],
    ['POST', '/legacy-form', response(200, 'OK', 'value'), 'ignored&text=value'],
    ['POST', '/legacy-form', response(200, 'OK', 'a=b c'), 'text=a=b+c'],
    ['POST', '/legacy-form', response(200, 'OK', '\ufeff'), 'text=%EF%BB%BF'],
    ['POST', '/legacy-form', response(200, 'OK', '\ufffd\ufffd'), Buffer.concat([Buffer.from('text='), Buffer.from([195]), Buffer.from('%A9')])],
    ['POST', '/legacy-field', response(200, 'OK', '0||'), 'other=x'],
    ['POST', '/legacy-field', response(200, 'OK', '1||'), 'text='],
    ['POST', '/legacy-field', response(200, 'OK', '1||abc'), 'text=abc'],
    ['POST', '/legacy-field', response(200, 'OK', '0|HTTP URL byte limit|'), 'text=abcd'],
  ].map(([method, target, response, body = '', headers = []]) => {
    const head = `${method} ${target} HTTP/1.1\r\nHost:x\r\n${body.length ? `Content-Length:${Buffer.byteLength(body)}\r\n` : ''}${headers.map(field => field + '\r\n').join('')}\r\n`;
    return { method, target, request: Buffer.isBuffer(body) ? Buffer.concat([Buffer.from(head), body]) : head + body, response };
  });
}

export function repeatedHttpSource(source, count) {
  assert.ok(Number.isSafeInteger(count) && count > 0);
  assert.equal(source.lastIndexOf('fn '), source.indexOf('fn main()'), 'fixture main must be the final function');
  const accept = '    let connection = Tcp.accept();';
  assert.equal(source.split(accept).length, 2);
  assert.match(source, /\n}\s*$/);
  return source.replace(accept, `    let remaining = ${count};\n    while Number.isPositive(remaining) {\n${accept}`)
    .replace(/\n}\s*$/, '\n    remaining = Number.subtract(remaining, 1);\n    }\n}\n');
}

export function serverHttpSource(source, count, idle = 1) {
  assert.ok(Number.isSafeInteger(count) && count >= 0);
  assert.ok(Number.isSafeInteger(idle) && idle >= 0);
  assert.equal(source.lastIndexOf('fn '), source.indexOf('fn main()'), 'fixture main must be the final function');
  const accept = '    let connection = Tcp.accept();';
  assert.equal(source.split(accept).length, 2);
  assert.ok(source.startsWith('import "http-transport.oox";'));
  return source.slice(0, source.indexOf(accept)).replace('import "http-transport.oox";', 'import "http-server.oox";') +
    `    let server = HttpServer application: application transport: transport;\n    let result = [server run: ${count} idle: ${idle}];\n    println(result.accepted);\n    println(result.written);\n    println(result.failed);\n    println(result.timeouts);\n    println(result.error);\n    println(result.reason);\n}\n`;
}

export function observeAcceptedConnection(source) {
  const boundary = 'tcp_connection_deadline=tcp_now()+tcp_timeout;return val(1,tcp_generation);';
  assert.equal(source.split(boundary).length, 2, 'unique accepted-connection boundary required');
  return source.replace(boundary, 'tcp_connection_deadline=tcp_now()+tcp_timeout;fputs("accepted\\n",stderr);fflush(stderr);return val(1,tcp_generation);');
}

export function rejectionShutdownHttpSource(source) {
  const server = serverHttpSource(source, 0, 0);
  const marker = '    println(result.timeouts);';
  assert.equal(server.split(marker).length, 2);
  return server.replace(marker, marker + '\n    println(result.discardedBytes);\n    println(result.discardTimeouts);\n    println(result.discardLimits);\n    println(result.lastDiscardReason);\n    println(result.lastError);');
}

async function verifyRejectionShutdown(program, cwd, signal, env = {}) {
  const server = await startServer(program, cwd, 800, env, ['--resource-profile', 'service']);
  let socket, responseTimer, tailTimer;
  try {
    socket = await connect(server.port);
    const expected = Buffer.from('HTTP/1.1 413 Content Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n');
    const chunks = [];
    const delivered = new Promise((resolve, reject) => {
      responseTimer = setTimeout(() => reject(new Error('rejection was not delivered before cleanup deadline')), 500);
      socket.on('data', data => {
        chunks.push(data);
        if (Buffer.concat(chunks).length >= expected.length) {
          clearTimeout(responseTimer);
          resolve();
        }
      });
      socket.once('error', reject);
      socket.once('end', () => socket.end());
    });
    socket.write('POST / HTTP/1.1\r\nHost:x\r\nContent-Length:1025\r\n\r\n');
    await delivered;
    assert.deepEqual(Buffer.concat(chunks), expected);
    const signaledAt = Date.now();
    assert.equal(server.child.kill(signal), true);
    tailTimer = setTimeout(() => socket.write('xxxxxxxx'), 20);
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    assert.ok(Date.now() - signaledAt < 2000, 'shutdown exceeded existing exchange deadline');
    assert.deepEqual(Buffer.concat(chunks), expected);
    assert.equal(result.stdout.split('\n').slice(1).join('\n'),
      '1\n1\n0\n0\n10\n1\n0\nread timeout\nrequest body too large\n\nstopped\n');
  } finally {
    clearTimeout(responseTimer);
    clearTimeout(tailTimer);
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

async function verifyServiceShutdown(program, cwd, signal, { drain = false, service = true, env = {} } = {}) {
  const server = await startServer(program, cwd, 5000, env, service ? ['--resource-profile', 'service'] : []);
  let socket, acknowledgementTimer;
  try {
    let response = Promise.resolve(Buffer.alloc(0));
    if (drain) {
      const accepted = new Promise((resolve, reject) => {
        let text = '';
        const observe = data => {
          text += data;
          if (text.includes('accepted\n')) {
            clearTimeout(acknowledgementTimer);
            server.child.stderr.off('data', observe);
            resolve();
          }
        };
        server.child.stderr.on('data', observe);
        acknowledgementTimer = setTimeout(() => reject(new Error('accept observation timed out')), 3000);
      });
      socket = await connect(server.port);
      response = new Promise((resolve, reject) => {
        const chunks = [];
        socket.on('data', data => chunks.push(data));
        socket.once('error', reject);
        socket.once('end', () => socket.end());
        socket.once('close', () => resolve(Buffer.concat(chunks)));
      });
      socket.write('POST / HTTP/1.1\r\nHost:x\r\nContent-Length:3\r\n\r\na');
      await accepted;
    }
    assert.equal(server.child.kill(signal), true);
    if (drain) socket.end('bc');
    const bytes = await response;
    const result = await server.closed;
    if (service) {
      assert.equal(result.signal, null);
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.stderr, drain ? 'accepted\n' : '');
      assert.deepEqual(bytes, drain ? Buffer.from(responses.ok) : Buffer.alloc(0));
      const count = drain ? 1 : 0;
      assert.equal(result.stdout.split('\n').slice(1).join('\n'), `${count}\n${count}\n0\n0\n\nstopped\n`);
    } else {
      assert.equal(result.signal, signal);
      assert.equal(result.status, null);
    }
    const rebound = createServer();
    await new Promise((resolve, reject) => { rebound.once('error', reject); rebound.listen(server.port, '127.0.0.1', resolve); });
    await new Promise((resolve, reject) => rebound.close(error => error ? reject(error) : resolve()));
  } finally {
    clearTimeout(acknowledgementTimer);
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGKILL');
    await server.closed;
  }
}

async function verifyRepeatedHttp(program, cwd, cases, env = {}, service = false, serverLoop = false, finishOnIdle = false, afterReady = () => {}) {
  const server = await startServer(program, cwd, 2000, env, service ? ['--resource-profile', 'service'] : []);
  let socket;
  try {
    await afterReady();
    for (const fixture of cases) {
      socket = await connect(server.port);
      const parts = [];
      const received = new Promise((resolve, reject) => {
        socket.on('data', data => parts.push(data));
        socket.once('error', reject);
        socket.once('end', () => socket.end());
        socket.once('close', resolve);
      });
      socket.end(fixture.request);
      await received;
      assert.deepEqual(Buffer.concat(parts), Buffer.from(fixture.response), `${fixture.method} ${fixture.target}`);
      socket = undefined;
    }
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    if (serverLoop) {
      assert.equal(result.stdout.split('\n').slice(1).join('\n'), `${cases.length}\n${cases.length}\n0\n${finishOnIdle ? 1 : 0}\n\n${finishOnIdle ? 'idle limit' : 'request limit'}\n`);
    } else {
      assert.equal(result.stdout.split('\n').filter(line => line === 'closed').length, cases.length);
      assert.equal(result.stdout.split('\n').filter(line => line === 'true').length, cases.length);
    }
    assert.ok(!result.stdout.includes('timeout'), result.stdout);
  } finally {
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

function run(command, args, cwd, env = {}) {
  const result = spawnSync(command, args, { cwd, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stderr.length, 0, result.stderr.toString());
  return result.stdout;
}

async function startServer(program, cwd, deadline = 1000, env = {}, grants = []) {
  const [command, ...prefix] = Array.isArray(program) ? program : [program];
  const child = spawn(command, [...prefix, ...grants, '--listen', '127.0.0.1:0', String(deadline)], { cwd, env });
  let stdout = '', stderr = '';
  const closed = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', (status, signal) => resolve({ status, signal, get stdout() { return stdout; }, get stderr() { return stderr; } }));
  });
  let timer = setTimeout(() => child.kill('SIGTERM'), 240000);
  closed.then(() => clearTimeout(timer), () => clearTimeout(timer));
  child.stdout.on('data', data => { stdout += data.toString(); });
  child.stderr.on('data', data => { stderr += data.toString(); });
  const port = await new Promise((resolve, reject) => {
    const inspect = () => {
      const line = stdout.split('\n')[0];
      if (!stdout.includes('\n')) return;
      if (!/^\d+$/.test(line) || Number(line) < 1 || Number(line) > 65535) {
        reject(new Error(`invalid native listener port: ${stdout}, ${stderr}`));
      } else resolve(Number(line));
    };
    child.stdout.on('data', inspect);
    closed.then(() => reject(new Error(`native listener exited before port: ${stdout}, ${stderr}`)), reject);
  });
  clearTimeout(timer);
  timer = setTimeout(() => child.kill('SIGTERM'), 15000);
  return { child, port, closed };
}

async function connect(port) {
  const socket = createConnection({ host: '127.0.0.1', port, allowHalfOpen: true });
  await new Promise((resolve, reject) => { socket.once('connect', resolve); socket.once('error', reject); });
  return socket;
}

async function resetAcknowledgedPeer(port) {
  const socket = await connect(port);
  try {
    await new Promise((resolve, reject) => {
      let received = Buffer.alloc(0);
      socket.on('data', data => {
        received = Buffer.concat([received, data]);
        if (received.length < 5) return;
        try { assert.equal(received.subarray(0, 5).toString(), 'ready'); }
        catch (error) { reject(error); return; }
        socket.resetAndDestroy();
        resolve();
      });
      socket.once('error', reject);
      socket.once('end', () => reject(new Error('peer ended before acknowledgement')));
    });
  } finally { socket.destroy(); }
}

async function verifyRecovery(program, cwd, expectedOutput, env = {}, request = '') {
  const server = await startServer(program, cwd, 2000, env);
  let second;
  try {
    await resetAcknowledgedPeer(server.port);
    second = await connect(server.port);
    const parts = [];
    const received = new Promise((resolve, reject) => {
      second.on('data', data => parts.push(data));
      second.once('error', reject);
      second.once('end', () => second.end());
      second.once('close', resolve);
    });
    if (request) second.write(request);
    await received;
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    assert.equal(Buffer.concat(parts).toString(), request ? responses.ok : 'ok');
    assert.equal(result.stdout.split('\n').slice(1).join('\n'), expectedOutput);
  } finally {
    second?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

export function checkSlowClientEvidence({ elapsedMs, writes, responseBytes }) {
  assert.equal(responseBytes, 0, 'incomplete request must not produce a response');
  assert.ok(Number.isFinite(elapsedMs) && elapsedMs >= 900 && elapsedMs <= 2500,
    'connection deadline was premature or renewed by incoming bytes');
  assert.ok(Array.isArray(writes) && writes.length >= 3, 'missing trickle evidence');
  let previous = 0;
  for (const time of writes) {
    assert.ok(Number.isFinite(time) && time >= previous && time <= elapsedMs);
    assert.ok(time - previous <= 500, 'trickle stalled before the deadline');
    previous = time;
  }
  assert.ok(elapsedMs - previous <= 500, 'trickle stopped before connection closure');
}

export function checkQueuedClientEvidence({ queuedAtMs, slowClosedMs, healthyClosedMs }) {
  for (const time of [queuedAtMs, slowClosedMs, healthyClosedMs]) assert.ok(Number.isFinite(time) && time >= 0);
  assert.ok(queuedAtMs + 100 <= slowClosedMs, 'healthy client did not overlap the slow request');
  assert.ok(healthyClosedMs >= queuedAtMs && healthyClosedMs <= slowClosedMs + 1500,
    'queued healthy client did not recover within the bounded observation window');
}

async function verifyServerTimeoutRecovery(program, cwd, request, service, trickle = false, env = {}, queued = false) {
  assert.ok(!queued || trickle);
  const server = await startServer(program, cwd, 1000, env, service ? ['--resource-profile', 'service'] : []);
  let socket, healthySocket, healthyResult, interval, watchdog, queuedAtMs, healthyClosedMs;
  try {
    socket = await connect(server.port);
    const first = [];
    const writes = [];
    const started = performance.now();
    const exchangeHealthy = async () => {
      healthySocket = await connect(server.port);
      queuedAtMs = performance.now() - started;
      const second = [];
      await new Promise((resolve, reject) => {
        healthySocket.setTimeout(3000, () => healthySocket.destroy(new Error('healthy client recovery timeout')));
        healthySocket.on('data', data => second.push(data));
        healthySocket.once('error', reject);
        healthySocket.once('end', () => healthySocket.end());
        healthySocket.once('close', resolve);
        healthySocket.end(request);
      });
      healthyClosedMs = performance.now() - started;
      return Buffer.concat(second);
    };
    await new Promise((resolve, reject) => {
      socket.on('data', data => first.push(data));
      socket.once('error', reject);
      socket.once('end', () => { clearInterval(interval); socket.end(); });
      socket.once('close', resolve);
      if (trickle) {
        const write = () => {
          writes.push(performance.now() - started);
          socket.write(writes.length === 1 ? 'GET / HTTP/1.1\r\nHost:' : 'x');
        };
        write();
        // Attach rejection admission immediately: this exchange may finish before the slow peer.
        if (queued) healthyResult = exchangeHealthy().then(output => ({ output }), error => ({ error }));
        interval = setInterval(write, 100);
        watchdog = setTimeout(() => socket.destroy(new Error('slow-client deadline exceeded')), 3000);
      }
    });
    clearInterval(interval);
    clearTimeout(watchdog);
    const slowClosedMs = performance.now() - started;
    if (trickle) checkSlowClientEvidence({ elapsedMs: slowClosedMs,
      writes, responseBytes: Buffer.concat(first).length });
    assert.equal(Buffer.concat(first).length, 0);
    let second;
    if (queued) {
      const result = await healthyResult;
      if ('error' in result) throw result.error;
      second = result.output;
      checkQueuedClientEvidence({ queuedAtMs, slowClosedMs, healthyClosedMs });
    } else second = await exchangeHealthy();
    assert.deepEqual(second, Buffer.from(responses.ok));
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    assert.equal(result.stdout.split('\n').slice(1).join('\n'), '2\n1\n1\n0\n\nrequest limit\n');
    if (queued) return { serviceProfile: service, queuedAtMs, slowClosedMs, healthyClosedMs };
  } finally {
    clearInterval(interval);
    clearTimeout(watchdog);
    socket?.destroy();
    healthySocket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    if (healthyResult) await healthyResult;
    await server.closed;
  }
}

export function serveWireCases() {
  const body = '{"status":"ok"}';
  const home = 'Objective Oxide native server\n';
  const echo = 'a/b|one two';
  const echoHead = 'site|x';
  return [
    ['GET', '/', `HTTP/1.1 200 OK\r\nContent-Length: ${home.length}\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n${home}`],
    ['GET', '/health', `HTTP/1.1 200 OK\r\nContent-Length: ${body.length}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n${body}`],
    ['HEAD', '/health', `HTTP/1.1 200 OK\r\nContent-Length: ${body.length}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n`],
    ['GET', '/missing', responses.missing],
    ['GET', '/echo/a%2Fb?q=one+two', `HTTP/1.1 200 OK\r\nContent-Length: ${echo.length}\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n${echo}`],
    ['HEAD', '/echo/site?q=x', `HTTP/1.1 200 OK\r\nContent-Length: ${echoHead.length}\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n`],
  ];
}

async function verifyServeCommand(launcher, source, compilerOptions, cwd, signal) {
  return verifyServeProgram([launcher, 'serve', source, ...compilerOptions, '--'], cwd, signal,
    signal === 'SIGINT' ? 130 : 143);
}

async function verifyServeProgram(program, cwd, signal, expectedStatus) {
  const server = await startServer(program, cwd);
  let socket;
  try {
    const cases = serveWireCases();
    const responses = [];
    for (const [method, path, expected] of cases) {
      socket = await connect(server.port);
      const parts = [];
      const received = new Promise((resolve, reject) => {
        socket.on('data', data => parts.push(data));
        socket.once('error', reject);
        socket.once('end', () => socket.end());
        socket.once('close', resolve);
      });
      socket.end(`${method} ${path} HTTP/1.1\r\nHost:localhost\r\n\r\n`);
      await received;
      const bytes = Buffer.concat(parts);
      assert.deepEqual(bytes, Buffer.from(expected));
      responses.push(bytes);
      socket = undefined;
    }
    server.child.kill(signal);
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, expectedStatus, result.stderr);
    assert.equal(result.stderr, '');
    assert.equal(result.stdout.split('\n').slice(1).join('\n'), `stopped\n${cases.length}\n${cases.length}\n0\n`);
    const rebound = createServer();
    await new Promise((resolve, reject) => { rebound.once('error', reject); rebound.listen(server.port, '127.0.0.1', resolve); });
    await new Promise((resolve, reject) => rebound.close(error => error ? reject(error) : resolve()));
    return Buffer.concat(responses);
  } finally {
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

// Run the audit's actual linked binary. Both grants are loopback-only and
// request an ephemeral port. The regular smoke tests use the same wire bytes.
export async function verifyNativeApplicationHttp(entry, executable, cwd) {
  if (entry === 'runtime/native-server.oox') {
    // The service returns normally after draining. The launcher translates
    // that exit to a signal status only for its own callers.
    return verifyServeProgram([executable, '--resource-profile', 'service'], cwd, 'SIGTERM', 0);
  }
  assert.equal(entry, 'runtime/native-http-transport-driver.oox');
  const { stdout, bytes } = await exchange(executable, cwd,
    ['GET / HTTP/1.1\r\nHost: localhost\r\n\r\n'], responses.ok, { capture: true });
  assert.match(stdout, /^\d+\ntrue\n0\nclosed\n$/);
  return bytes;
}

async function exchange(program, cwd, chunks, response, { deadline = 1000, halfClose = false, idle = false, env = {}, grants = [], capture = false } = {}) {
  const server = await startServer(program, cwd, deadline, env, grants);
  let socket;
  try {
    socket = await connect(server.port);
    const parts = [];
    let socketError;
    const received = new Promise(resolve => {
      socket.on('data', data => parts.push(data));
      socket.once('error', error => { socketError = error; });
      socket.once('end', () => socket.end());
      socket.once('close', resolve);
    });
    for (const chunk of chunks) {
      socket.write(chunk);
      await new Promise(resolve => setTimeout(resolve, 2));
    }
    if (halfClose) socket.end();
    await received;
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    const bytes = Buffer.concat(parts);
    assert.deepEqual(bytes, Buffer.from(response));
    if (socketError) assert.equal(socketError.code, 'ECONNRESET', socketError.message);
    assert.ok(result.stdout.endsWith(idle ? 'read timeout\n0\nclosed\n' : 'closed\n'), result.stdout);
    return capture ? { stdout: result.stdout, bytes } : result.stdout;
  } finally {
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

async function verifyByteBudget(fixture, cwd, env = {}) {
  const server = await startServer(fixture.program, cwd, 2000, env, fixture.grants);
  let socket;
  try {
    for (const [input, expected] of fixture.clients) {
      socket = await connect(server.port);
      const parts = [];
      const received = new Promise((resolve, reject) => {
        socket.on('data', data => parts.push(data));
        socket.once('error', reject);
        socket.once('end', () => socket.end());
        socket.once('close', resolve);
      });
      if (input) socket.write(input);
      await received;
      assert.equal(Buffer.concat(parts).toString(), expected);
    }
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stderr, '');
    assert.equal(result.stdout.split('\n').slice(1).join('\n'), fixture.output);
  } finally {
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

async function verifyCumulativeOutput(program, cwd, env = {}, service = false) {
  const server = await startServer(program, cwd, 5000, env, [...(service ? ['--resource-profile', 'service'] : []), '--connection-bytes', '2', '8388608']);
  let socket;
  try {
    for (const expected of [8388608, 8388608, service ? 1 : 0]) {
      socket = await connect(server.port);
      let bytes = 0;
      const received = new Promise((resolve, reject) => {
        socket.on('data', data => {
          bytes += data.length;
          if (!data.every(byte => byte === 120)) reject(new Error('unexpected cumulative-output byte'));
        });
        socket.once('error', reject);
        socket.once('end', () => socket.end());
        socket.once('close', resolve);
      });
      await received;
      assert.equal(bytes, expected);
    }
    const result = await server.closed;
    assert.equal(result.signal, null);
    assert.equal(result.status, service ? 0 : 1);
    assert.equal(result.stderr, service ? '' : 'native-error: TCP output byte limit exceeded\n');
    assert.equal(result.stdout.split('\n').slice(1).join('\n'), 'true\ntrue\n');
  } finally {
    socket?.destroy();
    if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
    await server.closed;
  }
}

export async function verifyNativeTcp(imageDirectory) {
  const original = resolve(imageDirectory);
  verifyCompilerImage(original);
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-tcp-'));
  const hash = value => createHash('sha256').update(value).digest('hex');
  try {
    const image = join(scratch, 'relocated native compiler');
    cpSync(original, image, { recursive: true });
    const manifest = verifyCompilerImage(image);
    const binary = join(image, manifest.entrypoint);
    const launcher = join(image, manifest.commandEntrypoint);
    const sourceHashes = {};
    const grants = [];
    for (const name of ['runtime/native-http-transport-driver.oox', 'runtime/http-transport.oox', 'runtime/http-application.oox', 'runtime/http-request-framing.oox', 'runtime/http-body-framing.oox', 'runtime/http-host.oox', 'runtime/http-response-framing.oox', 'runtime/http-router.oox', 'runtime/http-header-fields.oox', 'runtime/http-media-type.oox', 'runtime/http-server.oox', 'runtime/http-server-driver.oox', 'runtime/http-form.oox', 'runtime/http-url-encoding.oox', 'runtime/http-legacy-url.oox', 'runtime/http-request-form-driver.oox', 'runtime/http-public-response.oox', 'runtime/http-public-request.oox', 'runtime/json-string-codec.oox']) {
      const content = readFileSync(new URL(`../${name}`, import.meta.url));
      const path = join(scratch, name.replaceAll('/', '__'));
      writeFileSync(path, content);
      sourceHashes[name] = hash(content);
      grants.push('--source', name, path);
    }
    const compile = (logical, sources, name) => {
      const ir = run(binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
        '--config', 'compiler.input', logical, ...sources], scratch);
      assert.ok(ir.toString().startsWith('oox-bytecode 1\n'), ir.toString());
      const irPath = join(scratch, `${name}.ooxbc`);
      writeFileSync(irPath, ir);
      const c = run(launcher, ['lower', irPath, '--resource-profile', 'compiler'], scratch);
      const cPath = join(scratch, `${name}.c`);
      const program = join(scratch, name);
      writeFileSync(cPath, c);
      run('/usr/bin/cc', ['-std=c11', '-O2', cPath, '-o', program], scratch, process.env);
      return { program, cPath, ir, c };
    };
    const assetGrants = [];
    for (const name of ['runtime/http-text-asset.oox', 'runtime/http-text-asset-driver.oox', 'runtime/source-files.oox', 'runtime/source-path.oox', 'runtime/string-settings.oox']) {
      const content = readFileSync(new URL(`../${name}`, import.meta.url));
      const path = join(scratch, name.replaceAll('/', '__'));
      writeFileSync(path, content);
      sourceHashes[name] = hash(content);
      assetGrants.push('--source', name, path);
    }
    const assetPath = join(scratch, 'granted text asset.txt');
    const assetContent = readFileSync(new URL('../media/http-text-asset.txt', import.meta.url));
    writeFileSync(assetPath, assetContent);
    sourceHashes['media/http-text-asset.txt'] = hash(assetContent);
    const assetRuntime = ['--source', 'media/http-text-asset.txt', assetPath];
    const utf8AssetPath = join(scratch, 'granted UTF-8 asset.txt');
    const utf8AssetContent = readFileSync(new URL('../media/http-text-asset-utf8.txt', import.meta.url));
    assert.equal(utf8AssetContent.length, 7);
    assert.equal([...utf8AssetContent.toString()].length, 3);
    writeFileSync(utf8AssetPath, utf8AssetContent);
    sourceHashes['media/http-text-asset-utf8.txt'] = hash(utf8AssetContent);
    assetRuntime.push('--source', 'media/http-text-asset-utf8.txt', utf8AssetPath);
    mkdirSync(join(scratch, 'media'));
    writeFileSync(join(scratch, 'media/absent.txt'), 'ungranted local secret');
    const assetDriver = compile('runtime/http-text-asset-driver.oox', [...grants, ...assetGrants], 'text asset conformance');
    const assetExpected = readFileSync(new URL('../harnesses/runtime-http-text-asset.ooxh', import.meta.url), 'utf8')
      .split('\n').filter(line => line.startsWith('expect-output '))
      .map(line => JSON.parse(line.slice('expect-output '.length))).join('\n') + '\n';
    assert.equal(run(assetDriver.program, assetRuntime, scratch).toString(), assetExpected);
    const assetSanitized = join(scratch, 'text asset conformance sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', assetDriver.cPath, '-o', assetSanitized], scratch, process.env);
    assert.equal(run(assetSanitized, assetRuntime, scratch, { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }).toString(), assetExpected);
    const assetServerSource = `import "http-server.oox";
import "http-text-asset.oox";
fn asset(request: &HttpApplicationRequest) -> Response {
 let response = httpResponseGrantedText("media/http-text-asset.txt", "text/plain; charset=utf-8", 7);
 return [response withHeader: "X-Content-Type-Options" value: "nosniff"];
}
fn missingAsset(request: &HttpApplicationRequest) -> Response { return httpResponseGrantedText("media/absent.txt", "text/plain; charset=utf-8", 7); }
fn unsafeAsset(request: &HttpApplicationRequest) -> Response { return httpResponseGrantedText("../secret", "text/plain", 7); }
fn oversizedAsset(request: &HttpApplicationRequest) -> Response { return httpResponseGrantedText("media/http-text-asset.txt", "text/plain", 6); }
fn duplicateAssetType(request: &HttpApplicationRequest) -> Response {
 let response = httpResponseGrantedText("media/http-text-asset.txt", "text/plain", 7);
 return [response withHeader: "cOnTeNt-TyPe" value: "text/html"];
}
fn utf8Asset(request: &HttpApplicationRequest) -> Response {
 let response = httpResponseGrantedText("media/http-text-asset-utf8.txt", "text/plain; charset=utf-8", 7);
 return [response withHeader: "X-Content-Type-Options" value: "nosniff"];
}
fn oversizedUtf8Asset(request: &HttpApplicationRequest) -> Response { return httpResponseGrantedText("media/http-text-asset-utf8.txt", "text/plain", 6); }
fn main() {
 let router = HttpRouter routes: 7 target: 128 handler: 32 bytes: 256;
 [router bind: "GET" path: "/asset" callback: asset];
 [router bind: "GET" path: "/missing" callback: missingAsset];
 [router bind: "GET" path: "/unsafe" callback: unsafeAsset];
 [router bind: "GET" path: "/oversized" callback: oversizedAsset];
 [router bind: "GET" path: "/duplicate-type" callback: duplicateAssetType];
 [router bind: "GET" path: "/utf8" callback: utf8Asset];
 [router bind: "GET" path: "/utf8-oversized" callback: oversizedUtf8Asset];
 let application = HttpApplication router: router body: 7 headers: 2 head: 256;
 let transport = HttpTransport body: 0 headers: 2 head: 256 line: 128;
 let server = HttpServer application: application transport: transport;
 println(Tcp.port());
 let result = [server run: 12 idle: 1];
 println(result.accepted); println(result.written); println(result.failed);
 println(result.timeouts); println(result.error); println(result.reason);
}
`;
    const assetServerPath = join(scratch, 'text asset server.oox');
    writeFileSync(assetServerPath, assetServerSource);
    const assetServer = compile('runtime/text-asset-server.oox', ['--source', 'runtime/text-asset-server.oox', assetServerPath, ...grants, ...assetGrants], 'text asset server');
    const assetHead = 'HTTP/1.1 200 OK\r\nContent-Length: 7\r\nContent-Type: text/plain; charset=utf-8\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n';
    const assetFailure = 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n';
    const assetCases = [['GET', '/asset', assetHead + assetContent.toString()], ['HEAD', '/asset', assetHead],
      ['GET', '/missing', 'HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\n'],
      ['GET', '/unsafe', assetFailure], ['GET', '/oversized', assetFailure],
      ['GET', '/duplicate-type', assetFailure], ['HEAD', '/duplicate-type', assetFailure],
      ['GET', '/utf8', assetHead + utf8AssetContent.toString()], ['HEAD', '/utf8', assetHead],
      ['GET', '/utf8-oversized', assetFailure], ['GET', '/utf8', assetHead + utf8AssetContent.toString()],
      ['GET', '/asset', assetHead + assetContent.toString()]];
    const assetWireCases = assetCases.map(([method, target, response]) => ({ method, target, response,
      request: `${method} ${target} HTTP/1.1\r\nHost:x\r\n\r\n` }));
    const changedAsset = Buffer.from('other!\n');
    const changeGrantedFiles = () => {
      writeFileSync(assetPath, changedAsset);
      rmSync(utf8AssetPath);
    };
    await verifyRepeatedHttp([assetServer.program, ...assetRuntime], scratch, assetWireCases, {}, false, true, false, changeGrantedFiles);
    writeFileSync(assetPath, assetContent);
    writeFileSync(utf8AssetPath, utf8AssetContent);
    const assetServerSanitized = join(scratch, 'text asset server sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', assetServer.cPath, '-o', assetServerSanitized], scratch, process.env);
    await verifyRepeatedHttp([assetServerSanitized, ...assetRuntime], scratch, assetWireCases,
      { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }, false, true, false, changeGrantedFiles);
    writeFileSync(utf8AssetPath, utf8AssetContent);
    const refreshedAssetCases = assetWireCases.map(fixture => fixture.method === 'GET' && fixture.target === '/asset'
      ? { ...fixture, response: assetHead + changedAsset.toString() } : fixture);
    await verifyRepeatedHttp([assetServer.program, ...assetRuntime], scratch, refreshedAssetCases, {}, false, true);
    const compiled = compile('runtime/native-http-transport-driver.oox', grants, 'HTTP transport');
    const oversizedResponse = 'HTTP/1.1 413 Content Too Large\r\nContent-Length: 0\r\nConnection: close\r\n\r\n';
    const oversizedRequests = ['1025', '00001025', '999999999999999999999999']
      .map(length => `POST / HTTP/1.1\r\nHost:x\r\nContent-Length:${length}\r\n\r\n`);
    oversizedRequests.push('POST / HTTP/1.1\r\nHost:x\r\nContent-Length:1025\r\n\r\n' + 'x'.repeat(64));
    const drainDriver = readFileSync(grants[2], 'utf8').replace('        println(result.bodyBytes);',
      '        println(result.discardedBytes);\n        println(result.discardReason);\n        println(result.bodyBytes);');
    assert.ok(drainDriver.includes('println(result.discardReason);'));
    const drainPath = join(scratch, 'rejection drain.oox');
    writeFileSync(drainPath, drainDriver);
    const drainFixture = compile('runtime/rejection-drain.oox', ['--source', 'runtime/rejection-drain.oox', drainPath, ...grants.slice(3)], 'rejection drain');
    const drainSanitized = join(scratch, 'rejection drain sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', drainFixture.cPath, '-o', drainSanitized], scratch, process.env);
    const rejectedPrefix = 'POST / HTTP/1.1\r\nHost:x\r\nContent-Length:1025\r\n';
    const drainCases = [
      { request: rejectedPrefix + '\r\n' + 'x'.repeat(64), bytes: 66, reason: 'eof', halfClose: true },
      { request: rejectedPrefix + '\r\n', bytes: 2, reason: 'read timeout', deadline: 200 },
      { request: rejectedPrefix + '\r\n' + 'x'.repeat(300), bytes: 256, reason: 'discard limit', halfClose: true },
      { request: rejectedPrefix + '\r\n' + 'x'.repeat(8), bytes: 3, reason: 'connection byte limit', halfClose: true,
        grants: ['--connection-bytes', String(Buffer.byteLength(rejectedPrefix) + 3), '1000'] },
      { request: rejectedPrefix + '\r\n', bytes: 0, reason: '', halfClose: true, response: '', error: 'response write failed',
        grants: ['--connection-bytes', '1000', '1'] },
      { request: 'GET / HTTP/1.1\r\nHost:x\r\n\r\n', bytes: 0, reason: '', response: responses.ok, error: 'true' },
    ];
    for (const [program, env] of [[drainFixture.program, {}], [drainSanitized, { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }]]) {
      for (const fixture of drainCases) {
        const output = await exchange(program, scratch, [fixture.request], fixture.response ?? oversizedResponse,
          { env, halfClose: fixture.halfClose, deadline: fixture.deadline ?? 1000, grants: fixture.grants ?? [] });
        assert.ok(output.endsWith(`${fixture.error ?? 'request body too large'}\n${fixture.bytes}\n${fixture.reason}\n0\nclosed\n`), output);
      }
    }
    for (const request of oversizedRequests) {
      const output = await exchange(compiled.program, scratch, [request], oversizedResponse);
      assert.ok(output.endsWith('request body too large\n0\nclosed\n'), output);
    }
    const expectationResponse = 'HTTP/1.1 417 Expectation Failed\r\nContent-Length: 0\r\nConnection: close\r\n\r\n';
    const expectationRequests = ['Expect: 100-continue', 'eXpEcT: future', 'Expect:', 'Expect: 100-continue\r\nExpect: future']
      .map(field => `POST / HTTP/1.1\r\nHost:x\r\nContent-Length:3\r\n${field}\r\n\r\n`);
    for (const request of expectationRequests) {
      const output = await exchange(compiled.program, scratch, [request], expectationResponse);
      assert.ok(output.includes('unsupported HTTP expectation\n'), output);
    }
    const returnedDriver = readFileSync(new URL('../runtime/http-returned-response-driver.oox', import.meta.url), 'utf8');
    sourceHashes['runtime/http-returned-response-driver.oox'] = hash(returnedDriver);
    const pageHead = 'HTTP/1.1 200 OK\r\nContent-Length: 13\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n';
    const returnedCases = [
      ['GET', '/page/site', pageHead + '<h1>site</h1>'],
      ['GET', '/invalid', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['HEAD', '/invalid', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/borrowed-invalid', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/too-large', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/loose-body', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['HEAD', '/loose-body', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/loose-headers', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/loose-head', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/raw-length', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/raw-count', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/raw-incomplete', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/raw-valid', 'HTTP/1.1 200 OK\r\nContent-Length: 0\r\nSet-Cookie: a=b\r\nSet-Cookie: c=d\r\nX-Value:  a:b\t\r\nConnection: close\r\n\r\n'],
      ...['/duplicate-location', '/raw-location'].flatMap(target => ['GET', 'HEAD'].map(method =>
        [method, target, 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'])),
      ['GET', '/interim/100', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/interim/101', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['HEAD', '/interim/103', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/interim/199', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/borrowed-interim', 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n'],
      ['GET', '/page/site', pageHead + '<h1>site</h1>'],
      ['HEAD', '/page/site', pageHead],
      ['GET', '/redirect', 'HTTP/1.1 303 See Other\r\nContent-Length: 0\r\nContent-Type: text/plain; charset=utf-8\r\nLocation: /home\r\nSet-Cookie: session=one; Path=/; HttpOnly; Secure; SameSite=Lax\r\nConnection: close\r\n\r\n'],
      ['OPTIONS', '/page/site', 'HTTP/1.1 204 No Content\r\nAllow: GET, HEAD, OPTIONS\r\nConnection: close\r\n\r\n'],
    ].map(([method, target, response]) => ({ method, target, response,
      request: `${method} ${target} HTTP/1.1\r\nHost:x\r\n\r\n` }));
    returnedCases.splice(returnedCases.findIndex(fixture => fixture.target === '/interim/100'), 0,
      { method: 'POST', target: '/page/site', request: 'POST /page/site HTTP/1.1\r\nHost:x\r\nContent-Length:1\r\n\r\nx', response: oversizedResponse },
      { method: 'GET', target: '/page/site', request: 'GET /page/site HTTP/1.1\r\nHost:x\r\n\r\n', response: pageHead + '<h1>site</h1>' },
    );
    returnedCases.push(
      { method: 'GET', target: '/', request: 'GET / HTTP/1.1\r\n\r\n', response: responses.bad },
      { method: 'GET', target: '/page/site', request: 'GET /page/site HTTP/1.1\r\nHost:x\r\n\r\n', response: pageHead + '<h1>site</h1>' },
    );
    const returnedSource = 'import "http-server.oox";\n' + returnedDriver.slice(0, returnedDriver.indexOf('fn main()')) + `
fn main() {
    println(Tcp.port());
    let application = HttpApplication router: returnedRouter() body: 64 headers: 4 head: 512;
    let transport = HttpTransport body: 0 headers: 2 head: 256 line: 128;
    let server = HttpServer application: application transport: transport;
    let result = [server run: ${returnedCases.length - 2} idle: 1];
    if String.equals(result.lastError, "informational response cannot complete HTTP exchange") {

    } else {
        Runtime.fail("response encoding diagnostic was lost");
    }
    let rejection = [server run: 2 idle: 1];
    if String.equals(Number.toString(result.discardedBytes), "3") {

    } else {
        Runtime.fail("server discarded byte aggregate was lost");
    }
    if String.equals(Number.toString(rejection.discardedBytes), "0") {

    } else {
        Runtime.fail("server discard accounting leaked across runs");
    }
    if String.equals(result.lastDiscardReason, "eof") {

    } else {
        Runtime.fail("server discard reason was lost after a healthy request");
    }
    if String.equals(rejection.lastError, "missing Host header") {

    } else {
        Runtime.fail("request rejection diagnostic was lost after a healthy request");
    }
    println(Number.add(result.accepted, rejection.accepted));
    println(Number.add(result.written, rejection.written));
    println(Number.add(result.failed, rejection.failed));
    println(Number.add(result.timeouts, rejection.timeouts));
    println(String.concat(result.error, rejection.error)); println(rejection.reason);
}
`;
    const returnedInput = join(scratch, 'returned-server.oox');
    writeFileSync(returnedInput, returnedSource);
    const returnedServer = compile('runtime/returned-server.oox',
      ['--source', 'runtime/returned-server.oox', returnedInput, ...grants], 'returned response server');
    await verifyRepeatedHttp(returnedServer.program, scratch, returnedCases, {}, false, true);
    const returnedSanitized = join(scratch, 'returned response server sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', returnedServer.cPath, '-o', returnedSanitized], scratch, process.env);
    await verifyRepeatedHttp(returnedSanitized, scratch, returnedCases,
      { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }, false, true);
    const recoveryDriver = readFileSync(new URL('../runtime/http-handler-recovery-driver.oox', import.meta.url), 'utf8');
    const recoveryCases = [];
    const recoveryFailureWire = 'HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n';
    const recoveryHealthyWire = 'HTTP/1.1 200 OK\r\nContent-Length: 7\r\nContent-Type: text/plain; charset=utf-8\r\nConnection: close\r\n\r\nhealthy';
    for (const method of ['GET', 'HEAD']) {
      for (const target of ['/returned', '/public', '/borrowed', '/factory']) {
        recoveryCases.push({ method, target, request: `${method} ${target} HTTP/1.1\r\nHost:x\r\n\r\n`, response: recoveryFailureWire });
        recoveryCases.push({ method: 'GET', target: '/healthy', request: 'GET /healthy HTTP/1.1\r\nHost:x\r\n\r\n', response: recoveryHealthyWire });
      }
    }
    const handlerRecoverySource = recoveryDriver.slice(0, recoveryDriver.indexOf('fn main()')) + `
fn main() {
    println(Tcp.port());
    let application = HttpApplication router: recoveryRouter() body: 64 headers: 4 head: 512;
    let transport = HttpTransport body: 0 headers: 2 head: 256 line: 128;
    let server = HttpServer application: application transport: transport;
    let first = [server run: 8 idle: 1];
    let second = [server run: 8 idle: 1];
    if String.equals(Number.toString(first.handlerFailures), "4") {
    } else { Runtime.fail("first handler failure count lost"); }
    if String.equals(Number.toString(second.handlerFailures), "4") {
    } else { Runtime.fail("handler failure accounting leaked between runs"); }
    if String.equals(first.lastError, "HTTP handler failed") {
    } else { Runtime.fail("first handler failure diagnostic lost"); }
    if String.equals(second.lastError, "HTTP handler failed") {
    } else { Runtime.fail("handler failure diagnostic lost after healthy request"); }
    println(Number.add(first.accepted, second.accepted));
    println(Number.add(first.written, second.written));
    println(Number.add(first.failed, second.failed));
    println(Number.add(first.timeouts, second.timeouts));
    println(String.concat(first.error, second.error)); println(second.reason);
}
`;
    const recoveryInput = join(scratch, 'handler-recovery-server.oox');
    writeFileSync(recoveryInput, handlerRecoverySource);
    const recoveryServer = compile('runtime/handler-recovery-server.oox',
      ['--source', 'runtime/handler-recovery-server.oox', recoveryInput, ...grants], 'handler recovery server');
    await verifyRepeatedHttp(recoveryServer.program, scratch, recoveryCases, {}, false, true);
    const recoverySanitized = join(scratch, 'handler recovery server sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', recoveryServer.cPath, '-o', recoverySanitized], scratch, process.env);
    await verifyRepeatedHttp(recoverySanitized, scratch, recoveryCases,
      { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }, false, true);
    const formAdmission = compile('runtime/http-request-form-driver.oox', grants, 'HTTP request form admission');
    const formHarness = readFileSync(new URL('../harnesses/runtime-http-request-form.ooxh', import.meta.url), 'utf8');
    const formExpected = Buffer.from(formHarness.split('\n').filter(line => line.startsWith('expect-output ')).map(line => JSON.parse(line.slice('expect-output '.length)) + '\n').join(''));
    assert.deepEqual(run(formAdmission.program, [], scratch), formExpected);
    const formSanitized = join(scratch, 'HTTP request form admission sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', formAdmission.cPath, '-o', formSanitized], scratch, process.env);
    assert.deepEqual(run(formSanitized, [], scratch, { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }), formExpected);
    const serverAdmission = compile('runtime/http-server-driver.oox', grants, 'HTTP server admission');
    const serverExpected = readFileSync(new URL('../harnesses/runtime-http-server.ooxh', import.meta.url), 'utf8')
      .split('\n').filter(line => line.startsWith('expect-output '))
      .map(line => JSON.parse(line.slice('expect-output '.length))).join('\n') + '\n';
    for (const profile of ['default', 'service']) {
      assert.equal(run(serverAdmission.program, ['--resource-profile', profile, '--listen', '127.0.0.1:0', '100'], scratch).toString(),
        serverExpected);
    }
    const serverAdmissionSanitized = join(scratch, 'HTTP server admission sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', serverAdmission.cPath, '-o', serverAdmissionSanitized], scratch, process.env);
    for (const profile of ['default', 'service']) {
      assert.equal(run(serverAdmissionSanitized, ['--resource-profile', profile, '--listen', '127.0.0.1:0', '100'], scratch,
        { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }).toString(), serverExpected);
    }
    assert.ok(compiled.ir.toString().includes('call Function.invokeAsElse 5\n'));
    assert.ok(compiled.ir.toString().includes('call Function.invokeAsElse 4\n'));
    assert.ok(!compiled.ir.toString().includes('send_local callback invokeBorrowed:with: 2\n'));
    for (const name of ['health', 'item', 'inspect']) assert.ok(compiled.ir.toString().includes(`push_function ${name}\n`));
    const get = 'GET / HTTP/1.1\r\nHost: localhost\r\n\r\n';
    const rootSource = grants[2];
    const aliases = grants.slice(3).map((value, index) => index % 3 === 1 ? value.slice('runtime/'.length) : value);
    const admittedSource = readFileSync(rootSource, 'utf8');
    const rejectedSource = admittedSource.replace('fn inspect(request: &HttpApplicationRequest', 'fn inspect(request: HttpApplicationRequest');
    assert.notEqual(rejectedSource, admittedSource);
    const rejectedPath = join(scratch, 'invalid-handler.oox');
    writeFileSync(rejectedPath, rejectedSource);
    const rejectedHandler = compile('runtime/invalid-handler.oox', ['--source', 'runtime/invalid-handler.oox', rejectedPath, ...grants.slice(3)], 'invalid handler');
    assert.equal(run(rejectedHandler.program, ['--listen', '127.0.0.1:0', '100'], scratch).toString(), 'invalid HTTP handler signature\n');
    const apiGrants = [];
    for (const name of ['http-api.oox', 'http-api-driver.oox']) {
      const content = readFileSync(new URL(`../runtime/${name}`, import.meta.url));
      const path = join(scratch, name);
      writeFileSync(path, content);
      sourceHashes[`runtime/${name}`] = hash(content);
      apiGrants.push('--source', name, path);
    }
    const apiDriver = compile('http-api-driver.oox', [...aliases, ...apiGrants], 'public API admission');
    const apiExpected = 'true\n'.repeat(12);
    assert.equal(run(apiDriver.program, ['--listen', '127.0.0.1:0', '100'], scratch).toString(), apiExpected);
    const apiSanitized = join(scratch, 'public API admission sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', apiDriver.cPath, '-o', apiSanitized], scratch, process.env);
    assert.equal(run(apiSanitized, ['--listen', '127.0.0.1:0', '100'], scratch,
      { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }).toString(), apiExpected);
    const portMismatchPath = join(scratch, 'API port mismatch.oox');
    writeFileSync(portMismatchPath, 'import "http-api.oox"; fn main() { let app = Api.new(); let result = [app listen: 1]; println(result.error); println(result.reason); println(result.accepted); }');
    const portMismatch = compile('api-port.oox', ['--source', 'api-port.oox', portMismatchPath, ...aliases, ...apiGrants], 'API port mismatch');
    const portMismatchExpected = 'HTTP port does not match listener grant\nadmission\n0\n';
    assert.equal(run(portMismatch.program, ['--listen', '127.0.0.1:0', '100'], scratch).toString(), portMismatchExpected);
    const portMismatchSanitized = join(scratch, 'API port mismatch sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', portMismatch.cPath, '-o', portMismatchSanitized], scratch, process.env);
    assert.equal(run(portMismatchSanitized, ['--listen', '127.0.0.1:0', '100'], scratch,
      { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' }).toString(), portMismatchExpected);
    for (const declaration of ['', 'fn httpApiNew(value: String) -> Api { return Api; }', 'fn httpApiNew() -> String { return "wrong"; }']) {
      const rejectedApiPath = join(scratch, 'rejected API provider.oox');
      writeFileSync(rejectedApiPath, `class Api {} ${declaration} fn main() { Api.new(); }`);
      const rejectedApi = run(binary, ['--resource-profile', 'compiler', '--config', 'compiler.mode', 'bytecode',
        '--config', 'compiler.input', 'rejected-api.oox', '--source', 'rejected-api.oox', rejectedApiPath], scratch).toString();
      assert.ok(rejectedApi.startsWith('compiler-error\n'), rejectedApi);
      assert.ok(rejectedApi.includes(declaration ? 'Api factory provider signature mismatch' : 'Api factory provider missing function'), rejectedApi);
    }
    const compilerOptions = ['--resource-profile', 'compiler', ...aliases, ...apiGrants];
    if (manifest.formatVersion >= 3) {
      const serveSource = join(scratch, 'native-server.oox');
      const serveContent = readFileSync(new URL('../runtime/native-server.oox', import.meta.url));
      sourceHashes['runtime/native-server.oox'] = hash(serveContent);
      writeFileSync(serveSource, serveContent);
      for (const signal of ['SIGINT', 'SIGTERM']) await verifyServeCommand(launcher, serveSource, compilerOptions, scratch, signal);
      for (const [name, content, diagnostic] of [
        ['non-server', 'fn main() { println("must not run"); }', 'service profile requires server capability'],
        ['legacy-api', 'fn main() { let app = Api.new(); [app listen: 3000]; }', 'native provider adapter unavailable'],
      ]) {
        const path = join(scratch, `${name}.oox`);
        writeFileSync(path, content);
        const denied = spawnSync(launcher, ['serve', path, '--', '--listen', '127.0.0.1:0', '100'],
          { cwd: scratch, env: {}, timeout: 240000 });
        assert.ifError(denied.error);
        assert.equal(denied.signal, null);
        assert.equal(denied.status, 1);
        assert.equal(denied.stdout.length, 0);
        assert.equal(denied.stderr.toString(), `native-error: ${diagnostic}\n`);
      }
    }
    const installedBuild = join(scratch, 'installed TCP build');
    assert.deepEqual(run(launcher, ['build', rootSource, installedBuild, ...compilerOptions], scratch), Buffer.alloc(0));
    await exchange(join(installedBuild, 'program'), scratch, [get], responses.ok);
    await exchange([launcher, 'run', rootSource, ...compilerOptions, '--'], scratch, [get], responses.ok);
    await exchange(compiled.program, scratch, [get], responses.ok);
    await exchange(compiled.program, scratch, [...Buffer.from(get)].map(byte => Buffer.from([byte])), responses.ok);
    await exchange(compiled.program, scratch, ['GET /missing HTTP/1.1\r\nHost:x\r\n\r\n'], responses.missing);
    const headRequest = 'HEAD / HTTP/1.1\r\nHost:x\r\n\r\n';
    const headResponse = responses.ok.slice(0, -2);
    await exchange(compiled.program, scratch, [headRequest], headResponse);
    const routeCases = routingWireCases();
    for (const fixture of routeCases) await exchange(compiled.program, scratch, [fixture.request], fixture.response);
    const responseSource = 'import "http-response-framing.oox"; fn main() { println(Tcp.port()); let connection = Tcp.accept(); if Number.isPositive(connection) { let response = HttpResponseFraming body: 6 headers: 1 head: 128; [response field: "Content-Type" value: "application/octet-stream"]; let body = String.concat(String.fromCodepoint(233), String.concat(String.fromCodepoint(0), String.fromCodepoint(8364))); println(Tcp.write(connection, [response encode: 200 body: body head: false])); Tcp.close(connection); println("closed"); } }';
    const responsePath = join(scratch, 'response-wire.oox');
    writeFileSync(responsePath, responseSource);
    const responseWire = compile('response-wire.oox', ['--source', 'response-wire.oox', responsePath, ...aliases], 'response wire');
    const responseBytes = Buffer.concat([Buffer.from('HTTP/1.1 200 OK\r\nContent-Length: 6\r\nContent-Type: application/octet-stream\r\nConnection: close\r\n\r\n'), Buffer.from([0xc3, 0xa9, 0, 0xe2, 0x82, 0xac])]);
    await exchange(responseWire.program, scratch, [], responseBytes);
    const binaryHead = 'POST / HTTP/1.1\r\nHost:x\r\nContent-Length:256\r\nContent-Length:00256\r\n\r\n';
    const binaryOutput = await exchange(compiled.program, scratch, [binaryHead, Buffer.from([...Array(256).keys()])], responses.ok);
    assert.ok(binaryOutput.endsWith('true\n256\nclosed\n'), binaryOutput);
    let rejected = 0;
    for (const request of ['GET / HTTP/1.1\n', 'GET / HTTP/1.0\r\n', 'GET / HTTP/1.1\r\n\r\n',
      'GET / HTTP/1.1\r\nHost:user@host\r\n', 'GET / HTTP/1.1\r\nHost:x\r\nhOsT:x\r\n',
      'POST / HTTP/1.1\r\nHost:x\r\nContent-Length:1\r\nContent-Length:2\r\n',
      'POST / HTTP/1.1\r\nTransfer-Encoding:chunked\r\n',
      'POST / HTTP/1.1\r\nContent-Length:invalid\r\n', `GET /${'x'.repeat(129)} HTTP/1.1\r\n`]) {
      await exchange(compiled.program, scratch, [request], responses.bad);
      rejected++;
    }
    await exchange(compiled.program, scratch, ['GET / HTTP/1.1\r'], responses.bad, { halfClose: true });
    await exchange(compiled.program, scratch, ['POST / HTTP/1.1\r\nHost:x\r\nContent-Length:2\r\n\r\na'], responses.bad, { halfClose: true });
    await exchange(compiled.program, scratch, [], '', { deadline: 100, idle: true });
    const acceptTimeout = await startServer(compiled.program, scratch, 100);
    const timeoutResult = await acceptTimeout.closed;
    assert.equal(timeoutResult.status, 0, timeoutResult.stderr);
    assert.equal(timeoutResult.stderr, '');
    assert.ok(timeoutResult.stdout.endsWith('accept timeout\n'));
    const invalidGrants = [[], ['--listen', 'localhost:0', '100'], ['--listen', '127.0.0.1:65536', '100'],
      ['--listen', '127.0.0.1:0', '0'], ['--listen', '127.0.0.1:0', '60001'],
      ['--listen', '127.0.0.1:0', '+100'], ['--listen', '127.0.0.1:0', '100', '--listen', '127.0.0.1:0', '100']];
    for (const limits of [['0', '1'], ['1', '0'], ['16777217', '1'], ['1', '16777217'],
      ['-1', '1'], ['1', '+1'], ['000000001', '1'], ['x', '1']]) {
      invalidGrants.push(['--connection-bytes', ...limits, '--listen', '127.0.0.1:0', '100']);
    }
    invalidGrants.push(['--listen', '127.0.0.1:0', '100', '--connection-bytes', '1']);
    invalidGrants.push(['--connection-bytes', '1', '1', '--connection-bytes', '1', '1', '--listen', '127.0.0.1:0', '100']);
    for (const args of invalidGrants) {
      const result = spawnSync(compiled.program, args, { cwd: scratch, env: {}, timeout: 10000 });
      assert.ifError(result.error);
      assert.equal(result.signal, null);
      assert.equal(result.status, 1);
      assert.equal(result.stdout.length, 0);
      assert.ok(result.stderr.toString().includes('native-error:'), result.stderr.toString());
    }
    const compileSnippet = (name, source) => {
      const path = join(scratch, `${name}.oox`);
      writeFileSync(path, source);
      return compile(`${name}.oox`, ['--source', `${name}.oox`, path], name).program;
    };
    const noServer = compileSnippet('no-server', 'fn main() { println("no listener"); }');
    const denied = spawnSync(noServer, ['--listen', '127.0.0.1:0', '100'], { cwd: scratch, env: {}, timeout: 10000 });
    assert.ifError(denied.error);
    assert.equal(denied.status, 1);
    assert.equal(denied.stdout.length, 0);
    assert.ok(denied.stderr.toString().includes('server capability not declared'));
    const deniedBytes = spawnSync(noServer, ['--connection-bytes', '1', '1'], { cwd: scratch, env: {}, timeout: 10000 });
    assert.ifError(deniedBytes.error);
    assert.equal(deniedBytes.status, 1);
    assert.equal(deniedBytes.stdout.length, 0);
    assert.ok(deniedBytes.stderr.toString().includes('server capability not declared'));
    const budgetDefinitions = [
      { name: 'input-budget', body: `let first = Tcp.accept(); println(Tcp.readByte(first)); println(Tcp.readByte(first));
        println(Tcp.readByte(first)); println(Tcp.readByte(first)); println(Tcp.write(first, "")); Tcp.close(first);
        let second = Tcp.accept(); println(Tcp.readByte(second)); println(Tcp.readByte(second));
        println(Tcp.write(second, "ok")); Tcp.close(second); println("closed");`,
        clients: [['ab', ''], ['de', 'ok']], output: '97\n98\n-4\n-4\nfalse\n100\n101\ntrue\nclosed\n' },
      { name: 'output-exact-budget', body: `let first = Tcp.accept(); println(Tcp.write(first, "abc"));
        println(Tcp.write(first, "def")); println(Tcp.write(first, "")); println(Tcp.write(first, "x"));
        println(Tcp.readByte(first)); println(Tcp.write(first, "")); Tcp.close(first);
        let second = Tcp.accept(); println(Tcp.write(second, "ok")); Tcp.close(second); println("closed");`,
        clients: [['', 'abcdef'], ['', 'ok']], output: 'true\ntrue\ntrue\nfalse\n-4\nfalse\ntrue\nclosed\n' },
      { name: 'output-preflight-budget', body: `let first = Tcp.accept(); println(Tcp.write(first, "abc"));
        println(Tcp.write(first, "defg")); println(Tcp.readByte(first)); Tcp.close(first);
        let second = Tcp.accept(); println(Tcp.write(second, "ok")); Tcp.close(second); println("closed");`,
        clients: [['', 'abc'], ['', 'ok']], output: 'true\nfalse\n-4\ntrue\nclosed\n' },
    ];
    const budgetFixtures = budgetDefinitions.map(fixture => {
      const source = `fn main() { println(Tcp.port()); ${fixture.body} }`;
      const path = join(scratch, `${fixture.name}.oox`);
      writeFileSync(path, source);
      return { ...fixture, ...compile(`${fixture.name}.oox`, ['--source', `${fixture.name}.oox`, path], fixture.name),
        grants: ['--connection-bytes', '2', '6'] };
    });
    for (const fixture of budgetFixtures) await verifyByteBudget(fixture, scratch);
    const cumulativePath = join(scratch, 'cumulative-output.oox');
    writeFileSync(cumulativePath, `fn main() { println(Tcp.port()); let payload = "${'x'.repeat(64)}"; let remaining = 17;
      while Number.isPositive(remaining) { payload = String.concat(payload, payload); remaining = Number.subtract(remaining, 1); }
      remaining = 2;
      while Number.isPositive(remaining) { let handle = Tcp.accept(); println(Tcp.write(handle, payload));
        Tcp.close(handle); remaining = Number.subtract(remaining, 1); }
      let third = Tcp.accept(); Tcp.write(third, "x"); }`);
    const cumulative = compile('cumulative-output.oox', ['--source', 'cumulative-output.oox', cumulativePath], 'cumulative-output');
    await verifyCumulativeOutput(cumulative.program, scratch);
    await verifyCumulativeOutput(cumulative.program, scratch, {}, true);
    await exchange(compiled.program, scratch, [get], '', { grants: ['--connection-bytes', '00000001', '00001000'] });
    const deniedResponse = await exchange(compiled.program, scratch, [get], '', { grants: ['--connection-bytes', '1000', '1'] });
    assert.ok(deniedResponse.endsWith('response write failed\n0\nclosed\n'), deniedResponse);
    await exchange(compiled.program, scratch, [get], responses.ok,
      { grants: ['--connection-bytes', '16777216', '16777216'] });
    await exchange([launcher, 'run', rootSource, ...compilerOptions, '--'], scratch, [get], '',
      { grants: ['--connection-bytes', '1', '1000'] });
    // The acknowledgement proves acceptance before RST; a second client shares this exact listener/process.
    const driverSource = readFileSync(rootSource, 'utf8');
    const repeatedCases = Array.from({ length: 4 }, () => routeCases).flat();
    const repeatedSource = repeatedHttpSource(driverSource, repeatedCases.length);
    const repeatedPath = join(scratch, 'HTTP repeated.oox');
    writeFileSync(repeatedPath, repeatedSource);
    const repeated = compile('runtime/repeated.oox', ['--source', 'runtime/repeated.oox', repeatedPath, ...grants.slice(3)], 'HTTP repeated');
    await verifyRepeatedHttp(repeated.program, scratch, repeatedCases);
    await verifyRepeatedHttp(repeated.program, scratch, repeatedCases, {}, true);
    const serverSource = serverHttpSource(driverSource, repeatedCases.length);
    const serverPath = join(scratch, 'HTTP server.oox');
    writeFileSync(serverPath, serverSource);
    const lifecycle = compile('runtime/server.oox', ['--source', 'runtime/server.oox', serverPath, ...grants.slice(3)], 'HTTP server');
    for (const service of [false, true]) await verifyRepeatedHttp(lifecycle.program, scratch, repeatedCases, {}, service, true);
    const shutdownSource = serverHttpSource(driverSource, 0, 0);
    const shutdownPath = join(scratch, 'HTTP shutdown.oox');
    writeFileSync(shutdownPath, shutdownSource);
    const shutdown = compile('runtime/shutdown.oox', ['--source', 'runtime/shutdown.oox', shutdownPath, ...grants.slice(3)], 'HTTP shutdown');
    const rejectionShutdownSource = rejectionShutdownHttpSource(driverSource);
    const rejectionShutdownPath = join(scratch, 'HTTP rejection shutdown.oox');
    writeFileSync(rejectionShutdownPath, rejectionShutdownSource);
    const rejectionShutdown = compile('runtime/rejection-shutdown.oox', ['--source', 'runtime/rejection-shutdown.oox', rejectionShutdownPath, ...grants.slice(3)], 'HTTP rejection shutdown');
    const rejectionShutdownSanitized = join(scratch, 'HTTP rejection shutdown sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', rejectionShutdown.cPath, '-o', rejectionShutdownSanitized], scratch, process.env);
    for (const signal of ['SIGINT', 'SIGTERM']) {
      await verifyRejectionShutdown(rejectionShutdown.program, scratch, signal);
      await verifyRejectionShutdown(rejectionShutdownSanitized, scratch, signal,
        { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' });
    }
    const drainingC = observeAcceptedConnection(shutdown.c.toString());
    const drainingPath = join(scratch, 'HTTP draining.c');
    const draining = join(scratch, 'HTTP draining');
    writeFileSync(drainingPath, drainingC);
    run('/usr/bin/cc', ['-std=c11', '-O2', drainingPath, '-o', draining], scratch, process.env);
    for (const signal of ['SIGINT', 'SIGTERM']) {
      await verifyServiceShutdown(shutdown.program, scratch, signal);
      await verifyServiceShutdown(draining, scratch, signal, { drain: true });
      await verifyServiceShutdown(shutdown.program, scratch, signal, { service: false });
    }
    const unlimitedPath = join(scratch, 'HTTP unlimited.oox');
    writeFileSync(unlimitedPath, serverHttpSource(driverSource, 0, 1));
    const unlimitedLifecycle = compile('runtime/unlimited.oox', ['--source', 'runtime/unlimited.oox', unlimitedPath, ...grants.slice(3)], 'HTTP unlimited');
    for (const service of [false, true]) await verifyRepeatedHttp(unlimitedLifecycle.program, scratch, repeatedCases, {}, service, true, true);
    const idlePath = join(scratch, 'HTTP idle.oox');
    writeFileSync(idlePath, serverHttpSource(driverSource, 0, 2));
    const idleLifecycle = compile('runtime/idle.oox', ['--source', 'runtime/idle.oox', idlePath, ...grants.slice(3)], 'HTTP idle');
    for (const service of [false, true]) {
      const idleServer = await startServer(idleLifecycle.program, scratch, 100, {}, service ? ['--resource-profile', 'service'] : []);
      const result = await idleServer.closed;
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.signal, null);
      assert.equal(result.stderr, '');
      assert.equal(result.stdout.split('\n').slice(1).join('\n'), '0\n0\n0\n2\n\nidle limit\n');
    }
    const serverRecoveryPath = join(scratch, 'HTTP server recovery.oox');
    writeFileSync(serverRecoveryPath, serverHttpSource(driverSource, 2));
    const lifecycleRecovery = compile('runtime/server-recovery.oox', ['--source', 'runtime/server-recovery.oox', serverRecoveryPath, ...grants.slice(3)], 'HTTP server recovery');
    for (const service of [false, true]) await verifyServerTimeoutRecovery(lifecycleRecovery.program, scratch, get, service);
    const slowClientSanitized = join(scratch, 'HTTP slow client sanitized');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', lifecycleRecovery.cPath, '-o', slowClientSanitized], scratch, process.env);
    const queuedSlowClientEvidence = [];
    for (const service of [false, true]) {
      await verifyServerTimeoutRecovery(lifecycleRecovery.program, scratch, get, service, true);
      await verifyServerTimeoutRecovery(slowClientSanitized, scratch, get, service, true,
        { UBSAN_OPTIONS: 'halt_on_error=1', ASAN_OPTIONS: 'symbolize=0' });
      queuedSlowClientEvidence.push({ sanitized: false,
        ...await verifyServerTimeoutRecovery(lifecycleRecovery.program, scratch, get, service, true, {}, true) });
      queuedSlowClientEvidence.push({ sanitized: true,
        ...await verifyServerTimeoutRecovery(slowClientSanitized, scratch, get, service, true,
          { UBSAN_OPTIONS: 'halt_on_error=1', ASAN_OPTIONS: 'symbolize=0' }, true) });
    }
    const recoverySource = driverSource.replace('    let connection = Tcp.accept();',
      `    let remaining = 2;
    while Number.isPositive(remaining) {
    let connection = Tcp.accept();
    if String.equals(Number.toString(remaining), "2") { Tcp.write(connection, "ready"); }`)
      .replace('println(result.error);', 'println(result.error); println(Tcp.readByte(connection)); println(Tcp.write(connection, ""));')
      .replace(/\n}\s*$/, '\n    remaining = Number.subtract(remaining, 1);\n    }\n}\n');
    assert.notEqual(recoverySource, driverSource);
    const recoveryPath = join(scratch, 'HTTP recovery.oox');
    writeFileSync(recoveryPath, recoverySource);
    const recovery = compile('runtime/recovery.oox', ['--source', 'runtime/recovery.oox', recoveryPath, ...grants.slice(3)], 'HTTP recovery');
    await verifyRecovery(recovery.program, scratch, 'peer failed\n-3\nfalse\n0\nclosed\ntrue\n0\nclosed\n', {}, get);
    const writeRecoveryPath = join(scratch, 'write-recovery.oox');
    writeFileSync(writeRecoveryPath, `fn main() { println(Tcp.port()); let first = Tcp.accept();
      Tcp.write(first, "ready"); let payload = "${'x'.repeat(64)}"; let remaining = 10;
      while Number.isPositive(remaining) { payload = String.concat(payload, payload); remaining = Number.subtract(remaining, 1); }
      let writing = true;
      while writing { writing = Tcp.write(first, payload); }
      println(writing); println(Tcp.readByte(first)); println(Tcp.write(first, "")); Tcp.close(first);
      let second = Tcp.accept(); println(Number.subtract(second, first));
      println(Tcp.write(second, "ok")); Tcp.close(second); println("closed"); }`);
    const writeRecovery = compile('write-recovery.oox', ['--source', 'write-recovery.oox', writeRecoveryPath], 'write-recovery');
    await verifyRecovery(writeRecovery.program, scratch, 'false\n-3\nfalse\n1\ntrue\nclosed\n');
    const handleCases = [
      ['connection-limit', 'let first = Tcp.accept(); Tcp.accept();', 'TCP connection limit exceeded', false],
      ['double-close', 'let first = Tcp.accept(); Tcp.close(first); Tcp.close(first);', 'invalid TCP handle', false],
      ['stale-handle', 'let first = Tcp.accept(); Tcp.close(first); let second = Tcp.accept(); Tcp.readByte(first);', 'invalid TCP handle', true],
    ];
    for (const [name, body, error, secondConnection] of handleCases) {
      const program = compileSnippet(name, `fn main() { println(Tcp.port()); ${body} }`);
      for (const service of [false, true]) {
        const server = await startServer(program, scratch, 1000, {}, service ? ['--resource-profile', 'service'] : []);
        let first, second;
        try {
          first = await connect(server.port);
          first.on('error', () => {});
          first.on('end', () => first.end());
          if (secondConnection) {
            await new Promise(resolve => first.once('close', resolve));
            second = await connect(server.port);
            second.on('error', () => {});
            second.on('end', () => second.end());
          }
          const result = await server.closed;
          assert.equal(result.signal, null);
          assert.equal(result.status, 1);
          assert.ok(result.stderr.includes(error), result.stderr);
        } finally {
          first?.destroy(); second?.destroy();
          if (server.child.exitCode === null && server.child.signalCode === null) server.child.kill('SIGTERM');
          await server.closed;
        }
      }
    }
    const writeTimeout = compileSnippet('write-timeout', `fn main() { println(Tcp.port()); let handle = Tcp.accept();
      let payload = "${'x'.repeat(64)}"; let remaining = 16;
      while Number.isPositive(remaining) { payload = String.concat(payload, payload); remaining = Number.subtract(remaining, 1); }
      println(Tcp.write(handle, payload)); Tcp.close(handle); println("closed"); }`);
    const writer = await startServer(writeTimeout, scratch, 500);
    let stalled;
    try {
      stalled = await connect(writer.port);
      stalled.pause();
      stalled.on('error', () => {});
      const result = await writer.closed;
      assert.equal(result.signal, null);
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.stderr, '');
      assert.ok(result.stdout.endsWith('false\nclosed\n'), result.stdout);
      let receivedBytes = 0;
      const drained = new Promise(resolve => {
        stalled.on('data', data => { receivedBytes += data.length; });
        stalled.once('end', () => stalled.end());
        stalled.once('close', resolve);
      });
      stalled.resume();
      await drained;
      assert.ok(receivedBytes > 0 && receivedBytes < 4194304, `expected a partial send before timeout, got ${receivedBytes}`);
    } finally {
      stalled?.destroy();
      if (writer.child.exitCode === null && writer.child.signalCode === null) writer.child.kill('SIGTERM');
      await writer.closed;
    }
    // Rebind the exact address after normal exit to check listener cleanup, not just port reporting.
    const cleanup = await startServer(compiled.program, scratch, 50);
    await cleanup.closed;
    const rebound = createServer();
    await new Promise((resolve, reject) => { rebound.once('error', reject); rebound.listen(cleanup.port, '127.0.0.1', resolve); });
    await new Promise(resolve => rebound.close(resolve));
    const sanitized = join(scratch, 'HTTP sanitized transport');
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
      '-fno-omit-frame-pointer', compiled.cPath, '-o', sanitized], scratch, process.env);
    const sanitizerEnvironment = { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'print_stacktrace=1:halt_on_error=1' };
    const repeatedSanitized = `${repeated.program}-sanitized`;
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
      '-fno-omit-frame-pointer', repeated.cPath, '-o', repeatedSanitized], scratch, process.env);
    await verifyRepeatedHttp(repeatedSanitized, scratch, repeatedCases, sanitizerEnvironment);
    await verifyRepeatedHttp(repeatedSanitized, scratch, repeatedCases, sanitizerEnvironment, true);
    const lifecycleSanitized = `${lifecycle.program}-sanitized`;
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-omit-frame-pointer', lifecycle.cPath, '-o', lifecycleSanitized], scratch, process.env);
    for (const service of [false, true]) await verifyRepeatedHttp(lifecycleSanitized, scratch, repeatedCases, sanitizerEnvironment, service, true);
    const drainingSanitized = `${draining}-sanitized`;
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-omit-frame-pointer', drainingPath, '-o', drainingSanitized], scratch, process.env);
    for (const signal of ['SIGINT', 'SIGTERM']) await verifyServiceShutdown(drainingSanitized, scratch, signal, { drain: true, env: sanitizerEnvironment });
    const rejectedSanitized = `${rejectedHandler.program}-sanitized`;
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
      '-fno-omit-frame-pointer', rejectedHandler.cPath, '-o', rejectedSanitized], scratch, process.env);
    assert.equal(run(rejectedSanitized, ['--listen', '127.0.0.1:0', '100'], scratch, sanitizerEnvironment).toString(), 'invalid HTTP handler signature\n');
    await exchange(sanitized, scratch, [binaryHead, Buffer.from([...Array(256).keys()])], responses.ok, { env: sanitizerEnvironment });
    await exchange(sanitized, scratch, [headRequest], headResponse, { env: sanitizerEnvironment });
    for (const request of expectationRequests) {
      const output = await exchange(sanitized, scratch, [request], expectationResponse, { env: sanitizerEnvironment });
      assert.ok(output.includes('unsupported HTTP expectation\n'), output);
    }
    for (const request of oversizedRequests) {
      const output = await exchange(sanitized, scratch, [request], oversizedResponse, { env: sanitizerEnvironment });
      assert.ok(output.endsWith('request body too large\n0\nclosed\n'), output);
    }
    const sanitizedDeniedResponse = await exchange(sanitized, scratch, [get], '',
      { env: sanitizerEnvironment, grants: ['--connection-bytes', '1000', '1'] });
    assert.ok(sanitizedDeniedResponse.endsWith('response write failed\n0\nclosed\n'), sanitizedDeniedResponse);
    for (const fixture of routeCases) await exchange(sanitized, scratch, [fixture.request], fixture.response, { env: sanitizerEnvironment });
    const sanitizedResponse = `${responseWire.program}-sanitized`;
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
      '-fno-omit-frame-pointer', responseWire.cPath, '-o', sanitizedResponse], scratch, process.env);
    await exchange(sanitizedResponse, scratch, [], responseBytes, { env: sanitizerEnvironment });
    for (const [fixture, output, request] of [
      [recovery, 'peer failed\n-3\nfalse\n0\nclosed\ntrue\n0\nclosed\n', get],
      [writeRecovery, 'false\n-3\nfalse\n1\ntrue\nclosed\n', ''],
    ]) {
      const program = `${fixture.program}-sanitized`;
      run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
        '-fno-omit-frame-pointer', fixture.cPath, '-o', program], scratch, process.env);
      await verifyRecovery(program, scratch, output, sanitizerEnvironment, request);
    }
    for (const fixture of budgetFixtures) {
      const program = `${fixture.program}-sanitized`;
      run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
        '-fno-omit-frame-pointer', fixture.cPath, '-o', program], scratch, process.env);
      await verifyByteBudget({ ...fixture, program }, scratch, sanitizerEnvironment);
    }
    const cumulativeSanitized = `${cumulative.program}-sanitized`;
    run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all',
      '-fno-omit-frame-pointer', cumulative.cPath, '-o', cumulativeSanitized], scratch, process.env);
    await verifyCumulativeOutput(cumulativeSanitized, scratch, sanitizerEnvironment);
    await verifyCumulativeOutput(cumulativeSanitized, scratch, sanitizerEnvironment, true);
    return { platform: process.platform, architecture: process.arch, manifestSha256: hash(readFileSync(join(image, 'manifest.json'))),
      sourceHashes, irSha256: hash(compiled.ir), cSha256: hash(compiled.c), relocated: true, environment: 'empty', sanitizerEnvironment,
      wireTransactionsVerified: 20 + routeCases.length, wireRequestCasesVerified: 19 + routeCases.length, emptyReadDeadlineCases: 1,
      languageOwnedRoutingVerified: true, routingWireCases: routeCases.length, sanitizerRoutingWireCases: routeCases.length,
      languageOwnedCallableHandlersVerified: true,
      publicApiAdmissionAssertions: 12, publicApiAdmissionSanitizerVerified: true,
      publicApiPortGrantMismatchRejected: true, publicApiFactoryRejections: 3,
      installedServePublicApiVerified: manifest.formatVersion >= 3,
      sameProcessHttpRequestsVerified: repeatedCases.length, sanitizerSameProcessHttpRequestsVerified: repeatedCases.length,
      repeatedHttpFixtureHashes: { source: hash(repeatedSource), c: hash(repeated.c) },
      transportWriteFailureResultVerified: true, sanitizerTransportWriteFailureResultVerified: true,
      retainedBodyOctetsVerified: 256, sanitizerRetainedBodyOctetsVerified: 256,
      strictUtf8BodyCasesVerified: 7, sanitizerStrictUtf8BodyCasesVerified: 7,
      headerQueryCasesVerified: 5, sanitizerHeaderQueryCasesVerified: 5,
      contentTypeCasesVerified: 5, sanitizerContentTypeCasesVerified: 5,
      formWireCasesVerified: 9, sanitizerFormWireCasesVerified: 9,
      legacyFormWireCasesVerified: 23, sanitizerLegacyFormWireCasesVerified: 23,
      requestFormAdmissionVerified: true, sanitizerRequestFormAdmissionVerified: true,
      requestFormAdmissionHarnessSha256: hash(formHarness),
      handlerAdmissionBeforeAcceptVerified: true, sanitizerHandlerAdmissionBeforeAcceptVerified: true,
      rejectedHandlerFixtureHashes: { source: hash(rejectedSource), c: hash(rejectedHandler.c) },
      languageOwnedResponseEncoderVerified: true, headResponseVerified: true, sanitizerHeadResponseVerified: true,
      responseUtf8AndNulWireVerified: true, sanitizerResponseUtf8AndNulWireVerified: true,
      responseWireFixtureHashes: { source: hash(responseSource), c: hash(responseWire.c), bytes: hash(responseBytes) },
      installedBuildVerified: true, isolatedRunListenerGrantVerified: true,
      installedServeSignalsVerified: manifest.formatVersion >= 3 ? ['SIGINT', 'SIGTERM'] : [],
      installedServeServiceProfileVerified: manifest.formatVersion >= 3,
      installedServeUnsupportedApplicationsRejected: manifest.formatVersion >= 3,
      malformedRequestsRejected: rejected, binaryBodyOctets: 256, invalidGrantsRejected: invalidGrants.length,
      readDeadlineVerified: true, acceptDeadlineVerified: true, writeDeadlineVerified: true, checkedHandleCases: handleCases.length,
      undeclaredListenerRejected: true, listenerCleanupVerified: true, sanitizerWireExecutionVerified: true,
      peerResetRecoveryCases: 2, sanitizerPeerResetRecoveryCases: 2, stickyPeerFailureVerified: true,
      recoveryFixtureHashes: { httpSource: hash(recoverySource), httpC: hash(recovery.c), writeC: hash(writeRecovery.c) },
      connectionByteBudgetCases: budgetFixtures.length, sanitizerConnectionByteBudgetCases: budgetFixtures.length,
      installedRunByteGrantVerified: true, byteBudgetFixtureHashes: Object.fromEntries(budgetFixtures.map(f => [f.name, hash(f.c)])),
      connectionByteGrantBoundariesVerified: true,
      cumulativeOutputCeilingVerified: true, sanitizerCumulativeOutputCeilingVerified: true,
      cumulativeOutputBytesVerified: 16777216, cumulativeOutputFixtureC: hash(cumulative.c),
      serviceRequestEpochOutputBytesVerified: 16777217,
      sanitizerServiceRequestEpochOutputBytesVerified: 16777217,
      serviceSameProcessHttpRequestsVerified: repeatedCases.length,
      sanitizerServiceSameProcessHttpRequestsVerified: repeatedCases.length,
      serviceCheckedHandleCases: handleCases.length,
      languageOwnedServerLoopRequestsVerified: repeatedCases.length,
      sanitizerLanguageOwnedServerLoopRequestsVerified: repeatedCases.length,
      languageOwnedServerProfilesVerified: ['default', 'service'],
      serverIdleLimitVerified: true, serverReadTimeoutRecoveryVerified: true,
      slowClientAbsoluteDeadlineRecoveryCases: 4,
      slowClientDefaultAndServiceProfilesVerified: true,
      slowClientSanitizerVerified: true,
      queuedSlowClientEvidence,
      queuedSlowClientRecoveryCases: queuedSlowClientEvidence.length,
      serverUnlimitedRequestsVerified: repeatedCases.length,
      serverNativeAdmissionVerified: true,
      serviceShutdownSignalsVerified: ['SIGINT', 'SIGTERM'],
      serviceActiveExchangeDrainVerified: true, sanitizerServiceActiveExchangeDrainVerified: true,
      serviceStoppedListenerRebindVerified: true, defaultSignalExitVerified: true,
      shutdownFixtureHashes: { source: hash(shutdownSource), c: hash(shutdown.c), observedC: hash(drainingC) },
      serverFixtureHashes: { source: hash(serverSource), c: hash(lifecycle.c) },
      returnedResponseWireRequests: returnedCases.length,
      handlerFailureAndFollowingWireRequests: recoveryCases.length,
      handlerFailureAndFollowingSanitizerVerified: true,
      handlerFailureAccountingAndRunIsolationVerified: true,
      handlerFailureDiagnosticsRedacted: true,
      handlerRecoveryFixtureHashes: { source: hash(handlerRecoverySource), c: hash(recoveryServer.c) },
      duplicateResponseLocationRejected: true,
      returnedResponseSanitizerVerified: true,
      invalidResponseFallbackAndFollowingRequestVerified: true,
      applicationResponseCeilingsVerified: true,
      rawResponseFieldsRevalidated: true,
      singleFinalResponseStatusVerified: true,
      requestRejectionDiagnosticAndFollowingRequestVerified: true,
      oversizedRequestBodyAdmissionCases: oversizedRequests.length,
      oversizedRequestBodySanitizerVerified: true,
      boundedQueuedRejectionDrainVerified: true,
      rejectionDiscardAccountingCases: drainCases.length,
      rejectionDiscardAccountingSanitizerVerified: true,
      serverDiscardAggregationAndRunIsolationVerified: true,
      grantedTextAssetWireCases: assetWireCases.length,
      utf8TextAssetByteBoundaryVerified: true,
      grantedTextAssetStartupSnapshotVerified: true,
      ungrantedExistingTextAssetDenied: true,
      restartedTextAssetSnapshotRefreshed: true,
      grantedTextAssetSanitizerVerified: true,
      returnedResponseCustomHeadersVerified: true,
      duplicateResponseContentTypeRejected: true,
      serviceShutdownDuringRejectionDiscardCases: 4,
      rejectionDeliveredBeforeCleanupDeadlineVerified: true,
      expectationRejectionWithoutBodyCases: expectationRequests.length,
      expectationRejectionSanitizerVerified: true,
      returnedResponseFixtureHashes: { source: hash(returnedSource), c: hash(returnedServer.c) },
      rustLauncherInvoked: false, productionListenerMigrated: false, physicalResourceAcceptance: false };
  } finally { rmSync(scratch, { recursive: true, force: true }); }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.equal(process.argv.length, 3, 'usage: node native-tcp-smoke.mjs <native-image-directory>');
  process.stdout.write(`${JSON.stringify(await verifyNativeTcp(process.argv[2]), null, 2)}\n`);
}
