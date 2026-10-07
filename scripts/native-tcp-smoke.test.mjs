import assert from 'node:assert/strict';
import test from 'node:test';
import { responses, routingWireCases, repeatedHttpSource, serverHttpSource, observeAcceptedConnection } from './native-tcp-smoke.mjs';

test('signal drain observation only adds a marker at the accepted connection boundary', () => {
  const source = 'prefix tcp_connection_deadline=tcp_now()+tcp_timeout;return val(1,tcp_generation); suffix';
  const observed = observeAcceptedConnection(source);
  assert.ok(observed.includes('fputs("accepted\\n",stderr);fflush(stderr);'));
  assert.ok(observed.endsWith('return val(1,tcp_generation); suffix'));
  assert.throws(() => observeAcceptedConnection('missing'));
  assert.throws(() => observeAcceptedConnection(source + source));
});

test('HTTP server fixture delegates lifecycle to the language-owned server', () => {
  const source = 'import "http-transport.oox";\nfn main() {\n    let application = 1;\n    let transport = 2;\n    println(Tcp.port());\n    let connection = Tcp.accept();\n    Tcp.close(connection);\n}\n';
  const result = serverHttpSource(source, 148);
  assert.ok(result.startsWith('import "http-server.oox";'));
  assert.ok(result.includes('[server run: 148 idle: 1]'));
  assert.ok(!result.includes('Tcp.accept()'));
  assert.ok(!result.includes('Tcp.close('));
  assert.ok(serverHttpSource(source, 0, 0).includes('[server run: 0 idle: 0]'));
  for (const limit of [-1, 1.5, Infinity]) assert.throws(() => serverHttpSource(source, limit));
  assert.throws(() => serverHttpSource(source, 1, -1));
  assert.throws(() => serverHttpSource('fn main() {}', 1));
});

test('repeated HTTP fixture retains initialization outside the connection loop', () => {
  const source = 'fn main() {\n    let router = 1;\n    println(Tcp.port());\n    let connection = Tcp.accept();\n    Tcp.close(connection);\n}\n';
  const repeated = repeatedHttpSource(source, 128);
  assert.ok(repeated.indexOf('let router') < repeated.indexOf('while Number.isPositive'));
  assert.equal(repeated.split('Tcp.port()').length, 2);
  assert.equal(repeated.split('Tcp.accept()').length, 2);
  assert.ok(repeated.includes('let remaining = 128;'));
  assert.ok(repeated.includes('remaining = Number.subtract(remaining, 1);'));
  for (const count of [0, -1, 1.5, Infinity]) assert.throws(() => repeatedHttpSource(source, count));
  assert.throws(() => repeatedHttpSource('fn main() {}', 1));
  assert.throws(() => repeatedHttpSource(source + '\nfn trailing() {}\n', 1));
  assert.throws(() => repeatedHttpSource(source.replace('    Tcp.close(connection);', '    let connection = Tcp.accept();'), 1));
});

test('transport response oracle has exact CRLF framing and byte lengths', () => {
  for (const response of Object.values(responses)) {
    const [head, body] = response.split('\r\n\r\n');
    assert.ok(head.startsWith('HTTP/1.1 '));
    assert.ok(head.includes('Connection: close'));
    assert.equal(Number(head.match(/Content-Length: (\d+)/)[1]), Buffer.byteLength(body));
    assert.ok(!head.replaceAll('\r\n', '').includes('\n'));
  }
});

test('legacy form wire cases preserve compatibility separately from strict forms', () => {
  const cases = routingWireCases();
  const legacy = cases.filter(f => f.target.startsWith('/legacy-'));
  assert.equal(legacy.length, 23);
  assert.ok(legacy.every(f => f.response.startsWith('HTTP/1.1 200 OK')));
  assert.ok(legacy.some(f => typeof f.request === 'string' && f.request.endsWith('text=first&text=second') && f.response.endsWith('first')));
  assert.ok(legacy.some(f => typeof f.request === 'string' && f.request.includes('Content-Type:text/html') && f.response.endsWith('a')));
  assert.ok(legacy.some(f => f.target === '/legacy-form?text=query' && f.response.endsWith('\r\n\r\n')));
  assert.ok(legacy.some(f => f.response.endsWith('0|HTTP URL byte limit|')));
  const binary = legacy.find(f => Buffer.isBuffer(f.request));
  assert.deepEqual([...binary.request.subarray(binary.request.indexOf('\r\n\r\n') + 4)], [...Buffer.from('text='), 240, 144, 128, 65]);
  assert.ok(binary.response.endsWith('\ufffdA'));
  const order = legacy.filter(f => Buffer.isBuffer(f.request))[1];
  assert.ok(order.request.subarray(order.request.indexOf('\r\n\r\n') + 4).equals(Buffer.concat([Buffer.from('text='), Buffer.from([195]), Buffer.from('%A9')])));
  assert.ok(order.response.endsWith('\ufffd\ufffd'));
  assert.ok(cases.filter(f => f.target === '/form').some(f => f.response.includes('ambiguous HTTP form field')));
});

test('routing wire oracle distinguishes methods, query paths and raw parameters', () => {
  const cases = routingWireCases();
  assert.deepEqual(cases, routingWireCases());
  assert.equal(cases.length, 69);
  for (const fixture of cases) {
    const [head, body] = fixture.response.split('\r\n\r\n');
    if (fixture.method === 'HEAD') {
      assert.equal(body, '');
      assert.ok(head.includes('Content-Length: 3'));
    } else if (head.startsWith('HTTP/1.1 204 ')) {
      assert.equal(body, '');
      assert.ok(!head.includes('Content-Length'));
      assert.ok(head.includes('Allow: '));
    } else {
      assert.equal(Number(head.match(/Content-Length: (\d+)/)[1]), Buffer.byteLength(body));
    }
    if (head.startsWith('HTTP/1.1 405 ')) assert.ok(head.includes('Allow: '));
  }
  assert.ok(cases.find(f => f.target === '/?query=value').response.endsWith('\r\n\r\nok'));
  assert.ok(cases.find(f => f.target === '/items/a%2Fb?x=1').response.endsWith('\r\n\r\na%2Fb'));
  assert.ok(cases.find(f => f.target === '/items/%0d%0a').response.endsWith('\r\n\r\n%0d%0a'));
  const inspected = cases.find(f => f.method === 'POST' && f.target.startsWith('/inspect/'));
  assert.ok(inspected.request.endsWith('Content-Length:3\r\n\r\nabc'));
  assert.ok(inspected.response.includes('X-App: native\r\n'));
  assert.ok(inspected.response.endsWith('\r\n\r\nPOST|/inspect/key|hello=world|x|3|key'));
  const octets = cases.find(f => f.target === '/octets');
  assert.ok(Buffer.isBuffer(octets.request));
  const separator = octets.request.indexOf('\r\n\r\n') + 4;
  assert.deepEqual([...octets.request.subarray(separator)], Array.from({ length: 256 }, (_, i) => i));
  assert.deepEqual(JSON.parse(octets.response.split('\r\n\r\n')[1]), Array.from({ length: 256 }, (_, i) => i));
  const textCases = cases.filter(f => f.target === '/utf8');
  assert.equal(textCases.length, 7);
  for (const fixture of textCases) {
    const offset = fixture.request.indexOf('\r\n\r\n') + 4;
    const payload = fixture.request.subarray(offset);
    const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
    if (fixture.response.startsWith('HTTP/1.1 200 ')) {
      assert.equal(decoder.decode(payload), fixture.response.split('\r\n\r\n')[1]);
    } else {
      assert.throws(() => decoder.decode(payload));
      assert.ok(fixture.response.startsWith('HTTP/1.1 400 '));
    }
  }
  const headers = cases.filter(f => f.target === '/headers');
  assert.equal(headers.length, 5);
  assert.ok(headers.some(f => f.response.includes('2|ambiguous HTTP header||[]')));
  assert.ok(headers.some(f => f.response.endsWith('["",""]')));
  assert.ok(headers.some(f => f.request.includes('x-FIELD:\tc \t d\t ')));
  const media = cases.filter(f => f.target === '/media');
  assert.equal(media.length, 5);
  assert.ok(media.some(f => f.response.includes('missing Content-Type')));
  assert.ok(media.some(f => f.response.includes('duplicate Content-Type parameter')));
  assert.ok(media.some(f => f.response.includes('unsupported Content-Type charset')));
});
