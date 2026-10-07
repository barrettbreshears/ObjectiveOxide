export function responseCorpus() {
  const lines = [];
  const output = [];
  let index = 0;
  const emit = (source, expected) => { lines.push(source); output.push(...expected.map(String)); };
  const encode = (status, reason, body, head = false, fields = '') =>
    `HTTP/1.1 ${status} ${reason}\r\n${status < 200 || status === 204 || status === 304 ? '' : `Content-Length: ${Buffer.byteLength(body)}\r\n`}${fields}Connection: close\r\n\r\n${head ? '' : body}`;
  const reasons = [[100, 'Continue'], [101, 'Switching Protocols'], [103, 'Early Hints'], [200, 'OK'], [201, 'Created'], [202, 'Accepted'], [204, 'No Content'], [205, 'Reset Content'], [206, 'Partial Content'], [301, 'Moved Permanently'], [302, 'Found'], [303, 'See Other'], [304, 'Not Modified'], [307, 'Temporary Redirect'], [308, 'Permanent Redirect'], [400, 'Bad Request'], [401, 'Unauthorized'], [403, 'Forbidden'], [404, 'Not Found'], [405, 'Method Not Allowed'], [409, 'Conflict'], [413, 'Content Too Large'], [422, 'Unprocessable Content'], [429, 'Too Many Requests'], [500, 'Internal Server Error'], [501, 'Not Implemented'], [503, 'Service Unavailable'], [504, 'Gateway Timeout']];
  const bodyless = status => status < 200 || [204, 205, 304].includes(status);
  for (const [status, reason] of reasons) {
    for (const head of [false, true]) {
      const f = `response${index++}`;
      const body = bodyless(status) ? '' : 'ok';
      emit(`let ${f} = HttpResponseFraming body: 8 headers: 0 head: 128; println([${f} encode: ${status} body: ${JSON.stringify(body)} head: ${head}]); println(${f}.error);`, [encode(status, reason, body, head), '']);
    }
  }
  for (const point of [0, 127, 128, 233, 2047, 2048, 8364, 65535, 65536, 128512, 1114111]) {
    const body = String.fromCodePoint(point);
    const bytes = Buffer.byteLength(body);
    for (const head of [false, true]) {
      for (const limit of [bytes, bytes - 1]) {
        const f = `response${index++}`;
        emit(`let ${f} = HttpResponseFraming body: ${limit} headers: 0 head: 128; println([${f} encode: 200 body: String.fromCodepoint(${point}) head: ${head}]); println(${f}.error);`, limit === bytes ? [encode(200, 'OK', body, head), ''] : ['', 'response body too large']);
      }
    }
  }
  for (const name of ['Content-Length', 'tRaNsFeR-EnCoDiNg', 'CONNECTION', 'Trailer', 'Upgrade', '', 'X Bad', 'X:', 'X\r\nInjected', 'X\u0000', 'X\u007f', 'X\u00e9']) {
    const f = `response${index++}`;
    const error = ['content-length', 'transfer-encoding', 'connection', 'trailer', 'upgrade'].includes(name.toLowerCase()) ? 'response framing header is reserved' : 'invalid response header';
    emit(`let ${f} = HttpResponseFraming body: 8 headers: 2 head: 256; println([${f} field: "X" value: "ok"]); println([${f} field: ${JSON.stringify(name)} value: "0"]); println(${f}.headers); println(${f}.fields); println([${f} field: "Y" value: "ok"]); println([${f} encode: 200 body: "ok" head: false]); println(${f}.error);`, ['', error, 1, 'X: ok\r\n', error, '', error]);
  }
  const controls = [...Array(32).keys(), 127, 128, 233].filter(point => point !== 9);
  for (const point of controls) {
    const f = `response${index++}`;
    emit(`let ${f} = HttpResponseFraming body: 0 headers: 1 head: 128; println([${f} field: "X" value: String.fromCodepoint(${point})]); println(${f}.headers); println(${f}.fields); println([${f} encode: 200 body: "" head: false]); println(${f}.error);`, ['invalid response header', 0, '', '', 'invalid response header']);
  }
  const wire = encode(200, 'OK', 'ok', false, 'X: \tvalue \r\n');
  const headSize = Buffer.byteLength(wire) - 2;
  for (const limit of [headSize, headSize - 1, 5]) {
    const f = `response${index++}`;
    emit(`let ${f} = HttpResponseFraming body: 2 headers: 1 head: ${limit}; println([${f} field: "X" value: "\\tvalue "]); println([${f} encode: 200 body: "ok" head: false]); println(${f}.error);`, limit === headSize ? ['', wire, ''] : [limit === 5 ? 'response headers too large' : '', '', 'response headers too large']);
  }
  emit('let responseCount = HttpResponseFraming body: 0 headers: 1 head: 128; println([responseCount field: "Set-Cookie" value: "a=b"]); println([responseCount field: "X" value: "ok"]); println(responseCount.headers); println(responseCount.fields);', ['', 'response header count exceeded', 1, 'Set-Cookie: a=b\r\n']);
  const reasonMap = new Map(reasons);
  lines.push('let allStatus = 100; while Number.isPositive(Number.subtract(600, allStatus)) { let allResponse = HttpResponseFraming body: 0 headers: 0 head: 128; println([allResponse encode: allStatus body: "" head: false]); println(allResponse.error); allStatus = Number.add(allStatus, 1); }');
  for (let status = 100; status <= 599; status++) output.push(encode(status, reasonMap.get(status) ?? '', ''), '');
  for (const status of [0, 99, 600, 999]) {
    const f = `response${index++}`;
    emit(`let ${f} = HttpResponseFraming body: 8 headers: 0 head: 128; println([${f} encode: ${status} body: "" head: false]); println(${f}.error); println([${f} encode: 200 body: "ok" head: false]);`, ['', 'response status must be 100 through 599', '']);
  }
  for (const profile of ['body: Number.subtract(0, 1) headers: 0 head: 128', 'body: 0 headers: Number.subtract(0, 1) head: 128', 'body: 0 headers: 0 head: 0']) {
    const f = `response${index++}`;
    emit(`let ${f} = HttpResponseFraming ${profile}; println([${f} encode: 200 body: "" head: false]); println([${f} field: "X" value: "ok"]); println(${f}.error);`, ['', 'invalid HTTP response profile', 'invalid HTTP response profile']);
  }
  emit('let response204 = HttpResponseFraming body: 8 headers: 0 head: 128; println([response204 encode: 204 body: "x" head: false]); println(response204.error); println([response204 encode: 204 body: "" head: true]);', ['', '204 response must be empty', '']);
  for (const status of [100, 199, 205, 304]) {
    for (const head of [false, true]) {
      const f = `response${index++}`;
      emit(`let ${f} = HttpResponseFraming body: 8 headers: 0 head: 128; println([${f} encode: ${status} body: "x" head: ${head}]); println(${f}.error); println([${f} encode: ${status} body: "" head: ${head}]);`, ['', `${status} response must be empty`, '']);
    }
  }
  emit('let responseRepeat = HttpResponseFraming body: 2 headers: 2 head: 128; println([responseRepeat field: "Set-Cookie" value: "a=b"]); println([responseRepeat field: "Set-Cookie" value: "c=d"]); println([responseRepeat encode: 200 body: "ok" head: true]); println([responseRepeat encode: 200 body: "ok" head: false]);', ['', '', encode(200, 'OK', 'ok', true, 'Set-Cookie: a=b\r\nSet-Cookie: c=d\r\n'), encode(200, 'OK', 'ok', false, 'Set-Cookie: a=b\r\nSet-Cookie: c=d\r\n')]);
  return { source: lines.join('\n'), output, coverage: { supportedStatusCases: reasons.length * 2, completeStatusRange: 500, bodylessRejectionCases: 9, utf8AndNulBoundaryCases: 44, rejectedResponseHeaderNames: 12, rejectedResponseHeaderValues: controls.length, responseHeadBoundaryCases: 3, unsupportedResponseStatuses: 4, invalidResponseProfiles: 3 } };
}
