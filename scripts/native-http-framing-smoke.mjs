import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { verifyCompilerImage } from './native-compiler-image.mjs';
import { responseCorpus } from './native-http-response-corpus.mjs';
import { routerCorpus } from './native-http-router-corpus.mjs';
import { utf8BodyCorpus } from './native-body-utf8-corpus.mjs';
import { headerCorpus } from './native-http-header-corpus.mjs';
import { mediaCorpus } from './native-http-media-corpus.mjs';

export function framingCorpus() {
  const lines = ['import "http-request-framing.oox"; fn main() {'];
  const expected = [];
  let index = 0;
  const emit = (source, output) => { lines.push(source); expected.push(...output.map(String)); };
  const head = 'POST /ask?q=one HTTP/1.1\r\nHost: localhost\r\nContent-Length: 2\r\nContent-Length: 002\r\n\r\n';
  const request = `${head}ab`;
  // Loop in the tested language so every split is covered without enlarging the program per split.
  emit(`let prefix = ""; let suffix = ${JSON.stringify(request)}; let splits = ${request.length + 1};
    while Number.isPositive(splits) {
      let f = HttpRequestFraming body: 2 headers: 3 head: ${head.length} line: 64;
      println([f feed: prefix]); println([f feed: suffix]); println([f finish]);
      println(f.method); println(f.target); println(f.fields); println(f.host);
      println(f.headBytes); println(f.bodyBytes); println(f.complete);
      println([f.body json]);
      prefix = String.concat(prefix, String.firstChar(suffix)); suffix = String.afterFirstChar(suffix);
      splits = Number.subtract(splits, 1);
    }`, []);
  for (let split = 0; split <= request.length; split++) {
    expected.push('', '', '', 'POST', '/ask?q=one', 'Host: localhost\r\nContent-Length: 2\r\nContent-Length: 002\r\n', 'localhost', String(head.length), '2', 'true', '[97,98]');
  }
  emit(`let partial = ""; let rest = ${JSON.stringify(request)}; let prefixes = ${request.length};
    while Number.isPositive(prefixes) {
      let f = HttpRequestFraming body: 2 headers: 3 head: ${head.length} line: 64;
      println([f feed: partial]); println([f finish]); println([f byte: 97]); println(f.complete);
      println([f.body json]);
      partial = String.concat(partial, String.firstChar(rest)); rest = String.afterFirstChar(rest);
      prefixes = Number.subtract(prefixes, 1);
    }`, []);
  for (let end = 0; end < request.length; end++) {
    const error = end < head.length ? 'incomplete request headers' : 'incomplete request body';
    expected.push('', error, error, 'false', end > head.length ? '[97]' : '[]');
  }
  const malformed = [
    ['GET / HTTP/1.1\n', 'invalid HTTP line ending'],
    ['GET / HTTP/1.1\rx', 'invalid HTTP line ending'],
    ['GET\t/ HTTP/1.1\r\n', 'malformed request line'],
    ['GET  / HTTP/1.1\r\n', 'malformed request line'],
    ['GET / HTTP/1.0\r\n', 'unsupported HTTP version'],
    ['GET / HTTP/1.1\r\nMissingColon\r\n', 'malformed request header'],
    ['GET / HTTP/1.1\r\n X: value\r\n', 'invalid request header'],
    ['GET / HTTP/1.1\r\nX : value\r\n', 'invalid request header'],
    ['GET / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n', 'transfer-encoding is not supported'],
    ['GET / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n', 'conflicting content-length headers', 1, 'Content-Length: 1\r\n'],
    ['GET / HTTP/1.1\r\n\r\n', 'missing Host header'],
    ['GET / HTTP/1.1\r\nHost: user@host\r\n', 'invalid Host header'],
    ['GET / HTTP/1.1\r\nHost: x\r\nhOsT: x\r\n', 'duplicate Host header', 1, 'Host: x\r\n'],
    ['GET / HTTP/1.1\r\nHost: x\r\nHOST: y\r\n', 'duplicate Host header', 1, 'Host: x\r\n'],
  ];
  for (const [input, error, count = 0, fields = ''] of malformed) {
    const f = `f${index++}`;
    emit(`let ${f} = HttpRequestFraming body: 8 headers: 4 head: 256 line: 128;
      println([${f} feed: ${JSON.stringify(input)}]); println(${f}.framing.headers); println(${f}.fields);
      println([${f} byte: 97]); println([${f} finish]); println(${f}.complete);`,
    [error, count, fields, error, error, false]);
  }
  const binaryHead = 'POST / HTTP/1.1\r\nHost: x\r\nContent-Length: 256\r\n\r\n';
  emit(`let binary = HttpRequestFraming body: 256 headers: 2 head: ${binaryHead.length} line: 64;
    println([binary feed: ${JSON.stringify(binaryHead)}]); let octet = 0; let octets = 256;
    while Number.isPositive(octets) { [binary byte: octet]; octet = Number.add(octet, 1); octets = Number.subtract(octets, 1); }
    println([binary finish]); println(binary.bodyBytes); println(binary.complete);
    println([binary.body json]);
    println([binary byte: 0]); println(binary.bodyBytes); println(binary.body.count);`, ['', '', 256, true, JSON.stringify(Array.from({ length: 256 }, (_, i) => i)), 'unexpected bytes after request', 256, 256]);
  const smallHead = 'GET / HTTP/1.1\r\nHost:x\r\n\r\n';
  for (const [headLimit, lineLimit, error, bytes] of [[smallHead.length, 14, '', smallHead.length], [smallHead.length - 1, 14, 'request headers too large', smallHead.length - 1], [128, 13, 'request line budget exceeded', 13]]) {
    const f = `f${index++}`;
    emit(`let ${f} = HttpRequestFraming body: 0 headers: 1 head: ${headLimit} line: ${lineLimit}; println([${f} feed: ${JSON.stringify(smallHead)}]); println(${f}.headBytes);`, [error, bytes]);
  }
  for (const [byte, error] of [['Number.subtract(0, 1)', 'invalid HTTP byte'], ['256', 'invalid HTTP byte'], ['0', 'invalid HTTP header byte'], ['127', 'unsupported HTTP header byte'], ['128', 'unsupported HTTP header byte'], ['255', 'unsupported HTTP header byte']]) {
    const f = `f${index++}`;
    emit(`let ${f} = HttpRequestFraming body: 0 headers: 1 head: 128 line: 64; println([${f} byte: ${byte}]); println(${f}.headBytes);`, [error, 0]);
  }
  for (const profile of ['body: Number.subtract(0, 1) headers: 1 head: 128 line: 64', 'body: 0 headers: 0 head: 128 line: 64', 'body: 0 headers: 1 head: 0 line: 64', 'body: 0 headers: 1 head: 128 line: 0']) {
    const f = `f${index++}`;
    emit(`let ${f} = HttpRequestFraming ${profile}; println([${f} byte: 71]); println([${f} finish]); println(${f}.headBytes);`, ['invalid HTTP parser profile', 'invalid HTTP parser profile', 0]);
  }
  const validHosts = ['', ':', ':80', 'example.com', 'Example.com:443', 'example.com:', 'example.com:999999999999999999999', 'a%20b', 'a,b', "a!$&'()*+,;=b", '[::]', '[::1]:', '[2001:db8::1]:80', '[::ffff:192.0.2.1]', '[vF.a:b]'];
  const invalidHosts = ['a b', 'a\tb', 'user@host', 'host/path', 'host?query', 'host#fragment', 'a%', 'a%0', 'a%gg', 'host:+80', 'host:abc', '::1', '[]', '[::', '[::]x', '[1::2::3]', '[:::]', '[1:2:3:4:5:6:7]', '[1:2:3:4:5:6:7:8:9]', '[1:2:3:4:5:6:7:8::]', '[::ffff:192.0.2.256]', '[::ffff:192.00.2.1]', '[fe80::1%25eth0]', '[v.a]', '[v1.]', '[v1.a%20b]'];
  emit('let host = HttpHost characters: 128;', []);
  for (const input of validHosts) emit(`println([host parse: ${JSON.stringify(input)}]); println(host.value);`, ['', input]);
  for (const input of invalidHosts) emit(`println([host parse: ${JSON.stringify(input)}]); println(host.value);`, ['invalid Host header', '']);
  emit('println([host parse: "recovered"]); println(host.value);', ['', 'recovered']);
  emit('let bounded = HttpHost characters: 4; println([bounded parse: " x  "]); println([bounded parse: " x   "]); println(bounded.value); println([bounded parse: "ok"]); println(bounded.value);', ['', 'Host character budget exceeded', '', '', 'ok']);
  for (const [point, width] of [[0, 0], [97, 1], [233, 2], [8364, 3], [128512, 4]]) {
    const value = point ? `String.fromCodepoint(${point})` : '""';
    for (const delta of [4, 3]) {
      const f = `b${index++}`;
      emit(`let ${f} = HttpBodyFraming body: 0 headers: 1 bytes: ${width + delta}; println([${f} field: "X" value: ${value}]); println(${f}.headers); println(${f}.bytes);`, delta === 4 ? ['', 1, width + delta] : ['request headers too large', 0, 0]);
    }
  }
  for (const value of ['', '+5', '-1', '5,5', '5 5', '9223372036854775808', '99999999999999999999']) {
    const f = `b${index++}`;
    const error = value.length > 18 ? 'request body too large' : 'invalid content-length';
    emit(`let ${f} = HttpBodyFraming body: 9223372036854775807 headers: 4 bytes: 256; println([${f} field: "Content-Length" value: ${JSON.stringify(value)}]); println(${f}.headers); println(${f}.bytes); println(${f}.length); println([${f} field: "X" value: "ok"]);`, [error, 0, 0, 0, error]);
  }
  for (const length of ['0', '1', '1024', '65536', '9223372036854775807']) {
    const f = `b${index++}`;
    emit(`let ${f} = HttpBodyFraming body: 9223372036854775807 headers: 2 bytes: 256; println([${f} field: "cOnTeNt-LeNgTh" value: "000${length}"]); println([${f} field: "Content-Length" value: "${length}"]); println(${f}.length);`, ['', '', length]);
  }
  const controlPoints = [...Array(32).keys(), 127].filter(point => point !== 9);
  for (const point of controlPoints) {
    const f = `b${index++}`;
    emit(`let ${f} = HttpBodyFraming body: 0 headers: 1 bytes: 128; println([${f} field: "X" value: String.fromCodepoint(${point})]); println(${f}.headers); println(${f}.bytes); println([${f} field: "X" value: "ok"]);`, ['invalid request header', 0, 0, 'invalid request header']);
  }
  for (const [body, value, error] of [[0, '0', ''], [0, '1', 'request body too large'], [1024, '1024', ''], [1024, '1025', 'request body too large']]) {
    const f = `b${index++}`;
    emit(`let ${f} = HttpBodyFraming body: ${body} headers: 1 bytes: 128; println([${f} field: "Content-Length" value: "${value}"]);`, [error]);
  }
  emit('let count = HttpBodyFraming body: 0 headers: 1 bytes: 128; println([count field: "X" value: ""]); println([count field: "Y" value: ""]); println(count.headers); println(count.bytes);', ['', 'request header count exceeded', 1, 4]);
  emit('let emptyHost = HttpRequestFraming body: 0 headers: 1 head: 128 line: 64; println([emptyHost feed: "GET / HTTP/1.1\\r\\nHost:\\r\\n\\r\\n"]); println(emptyHost.hasHost); println(emptyHost.complete);', ['', true, true]);
  lines.push('}');
  return { source: lines.join('\n'), output: `${expected.join('\n')}\n`, coverage: {
    chunkBoundaries: request.length + 1, truncatedPrefixes: request.length, binaryBodyOctets: 256,
    malformedRequests: malformed.length, hostAuthorities: validHosts.length + invalidHosts.length,
    utf8BudgetCases: 10, invalidLengths: 7, supportedLengths: 5, rejectedHeaderControls: controlPoints.length,
  } };
}

export function verifyNativeHttpFraming(imageDirectory) {
  const original = resolve(imageDirectory);
  const manifest = verifyCompilerImage(original);
  assert.ok([2, 3].includes(manifest.formatVersion), 'HTTP verification requires the installed native command interface');
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-http-'));
  const digest = data => createHash('sha256').update(data).digest('hex');
  const run = (command, args, env = {}) => {
    const result = spawnSync(command, args, { cwd: scratch, env, timeout: 240000, maxBuffer: 16 * 1024 * 1024 });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stderr.length, 0, result.stderr.toString());
    return result.stdout;
  };
  try {
    const image = join(scratch, 'relocated compiler');
    cpSync(original, image, { recursive: true });
    verifyCompilerImage(image);
    const sourceHashes = {};
    const grants = [];
    for (const name of ['http-request-framing.oox', 'http-body-framing.oox', 'http-host.oox', 'http-response-framing.oox', 'http-router.oox', 'http-header-fields.oox', 'http-media-type.oox']) {
      const content = readFileSync(new URL(`../runtime/${name}`, import.meta.url));
      const path = join(scratch, name);
      writeFileSync(path, content);
      sourceHashes[name] = digest(content);
      grants.push('--source', name, path);
    }
    const launcher = join(image, manifest.commandEntrypoint);
    const responses = responseCorpus();
    const router = routerCorpus();
    const corpora = [framingCorpus(), { source: `import "http-response-framing.oox"; fn main() {\n${responses.source}\n}`, output: `${responses.output.join('\n')}\n`, coverage: responses.coverage }, { source: `import "http-router.oox"; fn main() {\n${router.source}\n}`, output: `${router.output.join('\n')}\n`, coverage: router.coverage }, utf8BodyCorpus(), headerCorpus()];
    const reports = [];
    corpora.push(mediaCorpus());
    const sanitizerEnvironment = { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'print_stacktrace=1:halt_on_error=1' };
    for (const [index, corpus] of corpora.entries()) {
      const source = join(scratch, `HTTP framing corpus ${index}.oox`);
      writeFileSync(source, corpus.source);
      const ir = run(launcher, ['bytecode', source, '--resource-profile', 'compiler', ...grants]);
      const irPath = join(scratch, 'HTTP corpus.ooxbc');
      writeFileSync(irPath, ir);
      const c = run(launcher, ['lower', irPath, '--resource-profile', 'compiler']);
      const cPath = join(scratch, 'HTTP corpus.c');
      writeFileSync(cPath, c);
      const build = join(scratch, 'HTTP native build');
      assert.deepEqual(run(launcher, ['build', source, build, '--resource-profile', 'compiler', ...grants]), Buffer.alloc(0));
      const output = Buffer.from(corpus.output);
      assert.deepEqual(run(join(build, 'program'), []), output, 'native HTTP policy differs from the explicit corpus oracle');
      const sanitized = join(scratch, 'HTTP sanitized');
      run('/usr/bin/cc', ['-std=c11', '-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', '-fno-omit-frame-pointer', cPath, '-o', sanitized], process.env);
      // Sanitizer diagnostics need a symbolizer path; ordinary application execution remains empty-env.
      assert.deepEqual(run(sanitized, [], sanitizerEnvironment), output, 'sanitized HTTP execution differs');
      reports.push({ corpusSha256: digest(corpus.source), irSha256: digest(ir), cSha256: digest(c), outputSha256: digest(output), coverage: corpus.coverage });
      rmSync(build, { recursive: true, force: true });
    }
    return { mediaType: reports[5], platform: process.platform, architecture: process.arch, manifestSha256: digest(readFileSync(join(image, 'manifest.json'))),
      sourceHashes, ...reports[0], responseFraming: reports[1], routing: reports[2], bodyUtf8: reports[3], headerFields: reports[4], relocated: true, environment: 'empty',
      sanitizerEnvironment, nativeBuildVerified: true, addressAndUndefinedSanitizersVerified: true, rustLauncherInvoked: false,
      liveListenerVerified: false, physicalResourceAcceptance: false };
  } finally { rmSync(scratch, { recursive: true, force: true }); }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  assert.equal(process.argv.length, 3, 'usage: node native-http-framing-smoke.mjs <native-image-directory>');
  process.stdout.write(`${JSON.stringify(verifyNativeHttpFraming(process.argv[2]), null, 2)}\n`);
}
