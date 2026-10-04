import assert from 'node:assert/strict';
import test from 'node:test';
import { responses, routingWireCases } from './native-tcp-smoke.mjs';

test('transport response oracle has exact CRLF framing and byte lengths', () => {
  for (const response of Object.values(responses)) {
    const [head, body] = response.split('\r\n\r\n');
    assert.ok(head.startsWith('HTTP/1.1 '));
    assert.ok(head.includes('Connection: close'));
    assert.equal(Number(head.match(/Content-Length: (\d+)/)[1]), Buffer.byteLength(body));
    assert.ok(!head.replaceAll('\r\n', '').includes('\n'));
  }
});

test('routing wire oracle distinguishes methods, query paths and raw parameters', () => {
  const cases = routingWireCases();
  assert.deepEqual(cases, routingWireCases());
  assert.equal(cases.length, 16);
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
});
