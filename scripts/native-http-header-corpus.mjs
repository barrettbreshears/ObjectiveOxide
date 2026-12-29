import { fixtureString } from './oox-fixture-string.mjs';

export function headerVectors() {
  const vectors = [];
  const add = (raw, name, values = [], error = '') => vectors.push({ raw, name, values, error });
  add('', 'X');
  add('X:\r\n', 'x', ['']);
  add('X: \t \t\r\n', 'x', ['']);
  add('X: one\r\nx:two\r\n', 'X', ['one', 'two']);
  add('X:\r\nx:two\r\nX:\r\n', 'x', ['', 'two', '']);
  add('X: a, b\r\n', 'x', ['a, b']);
  add('X: \t a \t b\t \r\n', 'x', ['a \t b']);
  add('Content-Type: Text/Plain; Charset="UTF-8"\r\n', 'CONTENT-TYPE', ['Text/Plain; Charset="UTF-8"']);
  add('X:A:b\\c"d\r\n', 'x', ['A:b\\c"d']);
  add('Other:x\r\nX:a\r\nOther:y\r\nx:b\r\n', 'x', ['a', 'b']);
  add('Other:x\r\n', 'x');
  add("!#$%&'*+-.^_`|~:token\r\n", "!#$%&'*+-.^_`|~", ['token']);
  for (const name of ['', ' X', 'X ', 'X:', 'X\t', 'X\r\n', '\u00e9']) add('X:v\r\n', name, [], 'invalid HTTP header query');
  for (const raw of ['X:v\n', 'X:v\r', 'X:v\rx', 'X:v', 'X', 'MissingColon\r\n', ':v\r\n', ' X:v\r\n', 'X :v\r\n', 'X:v\r\n\r\n', 'X:v\r\nBad\r\n', 'X:v\r\nY:\u0000\r\n', 'Y:\u007f\r\n', 'Y:\u00e9\r\n']) add(raw, 'x', [], 'invalid stored HTTP fields');
  return vectors;
}

export function headerCorpus() {
  const source = ['import "http-header-fields.oox"; fn main() {'];
  const output = [];
  const vectors = headerVectors();
  for (const [index, vector] of vectors.entries()) {
    source.push(`let fields${index} = HttpHeaderFields raw: ${fixtureString(vector.raw)};
      let values${index} = [fields${index} values: ${fixtureString(vector.name)}];
      println([values${index} json]); println(values${index}.count); println(values${index}.error);
      let one${index} = [fields${index} one: ${fixtureString(vector.name)}];
      let json${index} = Json.object(); [json${index} setString: "value" value: one${index}.value];
      println([json${index} encode]); println(one${index}.count); println(one${index}.error);
      println(String.equals(fields${index}.raw, ${fixtureString(vector.raw)}));`);
    output.push(JSON.stringify(vector.values), String(vector.values.length), vector.error,
      JSON.stringify({ value: vector.values.length === 1 ? vector.values[0] : '' }),
      String(vector.values.length), vector.error || (vector.values.length > 1 ? 'ambiguous HTTP header' : ''), 'true');
  }
  source.push(`let fields = HttpHeaderFields raw: "X:v\\r\\n"; let point = 0; let matches = true;
    while Number.isPositive(Number.subtract(256, point)) {
      let name = String.fromCodepoint(point); let values = [fields values: name];
      if [fields.syntax contains: "!#$%&'*+-.^_\u0060|~0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ" character: name] {
        if String.isEmpty(values.error) { } else { matches = false; }
      } else {
        if String.equals(values.error, "invalid HTTP header query") { } else { matches = false; }
      }
      point = Number.add(point, 1);
    }
    println(matches); let raw = "X:old\\r\\n"; let detached = HttpHeaderFields raw: raw;
    raw = "X:new\\r\\n"; let old = [detached values: "x"]; detached.raw = raw;
    let fresh = [detached values: "x"]; println(String.equals([old at: 0], "old"));
    println(String.equals([fresh at: 0], "new")); println(String.isEmpty([old at: Number.subtract(0, 1)]));
    println(String.isEmpty([old at: 1])); }`);
  output.push('true', 'true', 'true', 'true', 'true');
  return { source: source.join('\n'), output: output.join('\n') + '\n', coverage: { vectors: vectors.length, queryCodepoints: 256, detachedQueries: true } };
}
