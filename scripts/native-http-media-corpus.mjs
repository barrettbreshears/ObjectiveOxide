import { fixtureString } from './oox-fixture-string.mjs';

const invalid = 'invalid Content-Type';
const result = (raw, essence = '', parameters = {}, error = '', utf8Error = error) =>
  ({ raw, essence, parameters, error, utf8Error });

export function mediaVectors() {
  return [
    result('Text/Plain', 'text/plain'),
    result('\tTEXT/PLAIN \t', 'text/plain'),
    result('application/json;charset=UTF-8', 'application/json', { charset: 'UTF-8' }),
    result('text/plain;charset="utf-8"', 'text/plain', { charset: 'utf-8' }),
    result('text/plain;; ;', 'text/plain'),
    result('multipart/form-data;boundary="a; b\\"c\\\\d"', 'multipart/form-data', { boundary: 'a; b"c\\d' }),
    result('text/plain;x=""', 'text/plain', { x: '' }),
    result('text/plain;x="A\tB"', 'text/plain', { x: 'A\tB' }),
    result('text/plain;x="A\\ B"', 'text/plain', { x: 'A B' }),
    result('text/plain;charset=latin1', 'text/plain', { charset: 'latin1' }, '', 'unsupported Content-Type charset'),
    result('text/plain;charset=""', 'text/plain', { charset: '' }, '', 'unsupported Content-Type charset'),
    result('text/plain;charset=" utf-8"', 'text/plain', { charset: ' utf-8' }, '', 'unsupported Content-Type charset'),
    ...['', 'text', '/plain', 'text/', 'text /plain', 'text/ plain', 'text/plain,application/json',
      'text/plain;a', 'text/plain;a=', 'text/plain;a =b', 'text/plain;a= b',
      'text/plain;a="unterminated', 'text/plain;a="trailing\\', 'text/plain;a="x"y',
      'text/plain;a=x y', 'text/plain;a="x"\r', 'text/plain;x="\u00e9"'].map(raw => result(raw, '', {}, invalid)),
    result('text/plain;a=b;A=c', '', {}, 'duplicate Content-Type parameter'),
    result('text/plain;Charset=utf-8;charset=utf-8', '', {}, 'duplicate Content-Type parameter'),
    result('text/plain;a=b;a=""', '', {}, 'duplicate Content-Type parameter'),
    result('text/plain;' + Array.from({ length: 32 }, (_, i) => 'p' + i + '=x').join(';'), 'text/plain',
      Object.fromEntries(Array.from({ length: 32 }, (_, i) => ['p' + i, 'x']))),
    result('text/plain;' + Array.from({ length: 33 }, (_, i) => 'p' + i + '=x').join(';'), '', {}, 'Content-Type parameter limit'),
    result('text/' + 'a'.repeat(1019), 'text/' + 'a'.repeat(1019)),
    result('text/' + 'a'.repeat(1020), '', {}, 'Content-Type character limit'),
  ];
}

export function mediaCorpus() {
  const vectors = mediaVectors();
  for (let code = 0; code < 256; code++) {
    const character = String.fromCodePoint(code);
    const escaped = character === '"' || character === '\\' ? '\\' + character : character;
    const raw = 'text/plain;x="' + escaped + '"';
    vectors.push(code === 9 || code >= 32 && code < 127
      ? result(raw, 'text/plain', { x: character }) : result(raw, '', {}, invalid));
  }
  const source = [
    'import "http-media-type.oox";',
    'fn emit(raw: String) {',
    'let values = HttpHeaderValues error: "";',
    'let field = HttpHeaderValue values: values;',
    'field.count = 1; field.value = raw;',
    'let parsed = HttpMediaType field: field;',
    'println(parsed.essence); println([parsed.parameters encode]); println(parsed.error);',
    'println(parsed.charsetPresent); println(parsed.charset); println([parsed utf8Error]); println(field.value);',
    '} fn main() {',
    ...vectors.map(v => 'emit(' + fixtureString(v.raw) + ');'),
    '}',
  ].join('\n');
  const output = vectors.flatMap(v => [v.essence, JSON.stringify(Object.fromEntries(Object.entries(v.parameters).sort(([a], [b]) => a < b ? -1 : a > b ? 1 : 0))), v.error,
    String(Object.hasOwn(v.parameters, 'charset')), v.parameters.charset ?? '', v.utf8Error, v.raw]).join('\n') + '\n';
  return { source, output, coverage: { mediaVectors: mediaVectors().length, quotedCodepoints: 256,
    characterLimit: 1024, parameterLimit: 32 } };
}
