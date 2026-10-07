export function utf8BodyVectors() {
  const valid = ['', '\u0000\u007f', ...[128, 2047, 2048, 55295, 57344, 65535, 65536, 1114111, 65279].map(point => String.fromCodePoint(point)),
    'a\u00e9\u0000\u{1f600}\r\n', 'e\u0301'];
  const vectors = valid.map(text => ({ bytes: [...Buffer.from(text)], value: text, error: '', offset: -1 }));
  for (const [bytes, offset] of [
    [[128], 0], [[191], 0], [[192, 128], 0], [[193, 191], 0], [[254], 0], [[255], 0],
    [[194, 0], 1], [[194, 127], 1], [[194, 192], 1], [[224, 159, 191], 2],
    [[237, 160, 128], 2], [[237, 191, 191], 2], [[240, 143, 191, 191], 3],
    [[244, 144, 128, 128], 3], [[245, 128, 128, 128], 0], [[226, 40, 161], 1],
    [[97, 194, 0], 2], [[97, 237, 160, 128], 3],
  ]) vectors.push({ bytes, value: '', error: 'invalid UTF-8 body', offset });
  for (const bytes of [[194], [224], [224, 160], [240], [240, 144], [240, 144, 128]]) {
    vectors.push({ bytes, value: '', error: 'incomplete UTF-8 body', offset: bytes.length });
  }
  return vectors;
}

export function utf8BodyCorpus() {
  const source = ['import "http-request-framing.oox"; fn main() {'];
  const output = [];
  const vectors = utf8BodyVectors();
  for (const [index, vector] of vectors.entries()) {
    source.push(`let body${index} = HttpBodyOctets limit: 64;`);
    for (const octet of vector.bytes) source.push(`[body${index} append: ${octet}];`);
    source.push(`let decoded${index} = [body${index} utf8]; let json${index} = Json.object();
      [json${index} setString: "value" value: decoded${index}.value];
      println([json${index} encode]); println(decoded${index}.error); println(decoded${index}.offset);
      println(String.isEmpty(body${index}.error));`);
    output.push(JSON.stringify({ value: vector.value }), vector.error, String(vector.offset), 'true');
  }
  source.push(`let lead = 0; let matches = true;
    while Number.isPositive(Number.subtract(256, lead)) {
      let body = HttpBodyOctets limit: 1; [body append: lead]; let decoded = [body utf8];
      if Number.isPositive(Number.subtract(128, lead)) {
        if String.equals(decoded.value, String.fromCodepoint(lead)) { } else { matches = false; }
        if String.isEmpty(decoded.error) { } else { matches = false; }
      } else {
        if [body between: lead lower: 194 upper: 244] {
          if String.equals(decoded.error, "incomplete UTF-8 body") { } else { matches = false; }
        } else {
          if String.equals(decoded.error, "invalid UTF-8 body") { } else { matches = false; }
        }
        if String.isEmpty(decoded.value) { } else { matches = false; }
      }
      lead = Number.add(lead, 1);
    }
    println(matches); }`);
  output.push('true');
  return { source: source.join('\n'), output: output.join('\n') + '\n', coverage: { vectors: vectors.length, singleOctets: 256, validVectors: vectors.filter(v => !v.error).length } };
}
