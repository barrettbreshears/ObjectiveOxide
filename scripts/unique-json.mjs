export function parseUniqueJson(text) {
  if (typeof text !== 'string') throw new TypeError('expected JSON text');
  const value = JSON.parse(text);
  const scopes = [];
  // JSON.parse owns grammar validation. Walk its already-valid lexical tokens
  // only to retain object keys that the standard parser would silently replace.
  const tokens = /"(?:\\[\s\S]|[^"\\])*"|[{}\[\]]/g;
  for (const token of text.matchAll(tokens)) {
    const raw = token[0];
    if (raw === '{') scopes.push(new Set());
    else if (raw === '[') scopes.push(null);
    else if (raw === '}' || raw === ']') scopes.pop();
    else {
      let next = token.index + raw.length;
      while (next < text.length && /[ \t\r\n]/.test(text[next])) next++;
      if (text[next] !== ':') continue;
      const keys = scopes.at(-1), key = JSON.parse(raw);
      if (keys.has(key)) throw new Error('duplicate JSON object key');
      keys.add(key);
    }
  }
  return value;
}
