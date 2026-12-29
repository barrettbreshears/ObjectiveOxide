import assert from 'node:assert/strict';
import test from 'node:test';
import { framingCorpus } from './native-http-framing-smoke.mjs';
import { responseCorpus } from './native-http-response-corpus.mjs';
import { routerCorpus } from './native-http-router-corpus.mjs';
import { headerCorpus } from './native-http-header-corpus.mjs';
import { mediaCorpus } from './native-http-media-corpus.mjs';
import { fixtureString } from './oox-fixture-string.mjs';

test('HTTP fixtures distinguish control octets from literal escape spellings', () => {
  assert.equal(fixtureString('\\u0000'), '"\\\\u0000"');
  assert.equal(fixtureString('\t\r\n"雪'), '"\\t\\r\\n\\"雪"');
  for (const point of [0, 8, 12, 31]) {
    assert.equal(fixtureString('X' + String.fromCodePoint(point) + 'Y'),
      `String.concat(String.concat("X", String.fromCodepoint(${point})), "Y")`);
  }
  for (const { source } of [responseCorpus(), headerCorpus(), mediaCorpus()]) {
    assert.doesNotMatch(source, /\\u0000/);
    assert.match(source, /String\.fromCodepoint\(0\)/);
  }
});

test('native HTTP corpus is deterministic and stays bounded', () => {
  const corpus = framingCorpus();
  assert.deepEqual(corpus, framingCorpus());
  assert.ok(Buffer.byteLength(corpus.source) < 40000);
  assert.ok(Buffer.byteLength(corpus.output) < 65536);
  assert.ok(corpus.source.startsWith('import "http-request-framing.oox";'));
});

test('response corpus remains independently bounded and deterministic', () => {
  const corpus = responseCorpus();
  assert.deepEqual(corpus, responseCorpus());
  assert.ok(Buffer.byteLength(corpus.source) < 40000);
  assert.ok(Buffer.byteLength(corpus.output.join('\n')) < 65536);
  assert.equal(corpus.coverage.utf8AndNulBoundaryCases, 44);
  assert.equal(corpus.coverage.rejectedResponseHeaderValues, 34);
  assert.equal(corpus.coverage.completeStatusRange, 500);
});

test('response oracle distinguishes octets, HEAD and bodyless statuses', () => {
  const { output } = responseCorpus();
  assert.ok(output.includes('HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\n' + String.fromCodePoint(128512)));
  assert.ok(output.includes('HTTP/1.1 200 OK\r\nContent-Length: 1\r\nConnection: close\r\n\r\n\u0000'));
  assert.ok(output.includes('HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n'));
  assert.ok(output.includes('HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n'));
  assert.ok(output.includes('HTTP/1.1 303 See Other\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok'));
  assert.ok(output.includes('HTTP/1.1 422 Unprocessable Content\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok'));
  assert.ok(output.includes('HTTP/1.1 599 \r\nContent-Length: 0\r\nConnection: close\r\n\r\n'));
  assert.ok(output.includes('HTTP/1.1 304 Not Modified\r\nConnection: close\r\n\r\n'));
  for (const error of ['response body too large', 'invalid response header', 'response framing header is reserved', 'response headers too large', 'response status must be 100 through 599', '204 response must be empty', '205 response must be empty', '304 response must be empty', 'invalid HTTP response profile']) assert.ok(output.includes(error));
});

test('routing corpus is independently bounded and covers request isolation', () => {
  const corpus = routerCorpus();
  assert.deepEqual(corpus, routerCorpus());
  assert.ok(Buffer.byteLength(corpus.source) < 40000);
  assert.ok(Buffer.byteLength(corpus.output.join('\n')) < 65536);
  assert.equal(corpus.coverage.lookupCases, 80);
  assert.equal(corpus.coverage.invalidTargets, 16);
  assert.equal(corpus.coverage.invalidRegistrations, 14);
  assert.ok(corpus.source.includes('afterSnapshot.params setString: "id" value: "mutated"'));
  for (const value of ['405', '501', 'GET, HEAD, PUT, OPTIONS', 'explicit', 'before', 'mutated', 'request target too large', 'route byte budget exceeded', 'route count exceeded', 'duplicate route', 'duplicate route parameter']) assert.ok(corpus.output.includes(value));
});

test('native HTTP corpus covers full splits, truncations and octets', () => {
  const { source, coverage } = framingCorpus();
  assert.equal(coverage.chunkBoundaries, coverage.truncatedPrefixes + 1);
  assert.equal(coverage.binaryBodyOctets, 256);
  assert.ok(source.includes(`let splits = ${coverage.chunkBoundaries};`));
  assert.ok(source.includes(`let prefixes = ${coverage.truncatedPrefixes};`));
  assert.ok(source.includes('let octets = 256;'));
  assert.ok(source.includes('println([f.body json]);'));
  assert.ok(source.includes('println([binary.body json]);'));
  assert.ok(framingCorpus().output.includes(JSON.stringify(Array.from({ length: 256 }, (_, i) => i))));
});

test('native HTTP oracle includes sticky failures and transactional limits', () => {
  const { output, coverage } = framingCorpus();
  assert.equal(coverage.rejectedHeaderControls, 32);
  assert.equal(coverage.hostAuthorities, 41);
  for (const error of ['incomplete request headers', 'incomplete request body', 'duplicate Host header',
    'conflicting content-length headers', 'request headers too large', 'invalid request header',
    'invalid HTTP parser profile', 'unexpected bytes after request']) {
    assert.ok(output.includes(error), error);
  }
  assert.ok(output.includes('invalid request header\n0\n0\ninvalid request header\n'));
  assert.ok(output.includes('Host character budget exceeded\n\n\nok\n'));
});
