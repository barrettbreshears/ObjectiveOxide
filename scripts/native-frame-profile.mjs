import assert from 'node:assert/strict';

// Backends embed C as quoted data; mask it without changing physical offsets.
function generatedCode(source) {
  const code = source.split('');
  let quote = null, comment = null, escaped = false;
  for (let index = 0; index < source.length; index += 1) {
    const character = source[index], next = source[index + 1];
    if (quote) {
      assert.ok(character !== '\n' || escaped, 'newline in generated C literal');
      if (character !== '\n') code[index] = ' ';
      if (escaped) escaped = character === '\r' && next === '\n';
      else if (character === '\\') escaped = true;
      else if (character === quote) quote = null;
    } else if (comment === 'line') {
      if (character === '\n') {
        if (source[index - 1] !== '\\'
          && !(source[index - 1] === '\r' && source[index - 2] === '\\')) comment = null;
      } else code[index] = ' ';
    } else if (comment === 'block') {
      if (character !== '\n') code[index] = ' ';
      if (character === '*' && next === '/') {
        code[++index] = ' '; comment = null;
      }
    } else if (character === '"' || character === "'") {
      code[index] = ' '; quote = character;
    } else if (character === '/' && (next === '/' || next === '*')) {
      code[index] = ' '; code[++index] = ' ';
      comment = next === '/' ? 'line' : 'block';
    }
  }
  assert.equal(quote, null, 'unterminated generated C literal');
  assert.notEqual(comment, 'block', 'unterminated generated C comment');
  return code.join('');
}

function replaceCodeOnce(source, before, after) {
  const code = generatedCode(source), index = code.indexOf(before);
  assert.ok(index >= 0 && code.indexOf(before, index + before.length) < 0,
    `Expected one generated code anchor: ${before}`);
  return source.slice(0, index) + after + source.slice(index + before.length);
}

export function instrumentNativeFrames(source) {
  source = replaceCodeOnce(source,
    'typedef struct Frame { unsigned size,locals,slots[256];',
    'typedef struct Frame { unsigned profile_id,profile_line; unsigned size,locals,slots[256];');
  source = replaceCodeOnce(source, '#define T tick',
    '#define T() (q.profile_line=__LINE__,tick())');
  const ids = new Set();
  const functions = [...generatedCode(source).matchAll(/static V f(\d+)\(V \*a,int n\)\{ Frame q=\{0\};/g)];
  for (const [, id] of functions) {
    assert.ok(!ids.has(Number(id)), 'duplicate generated function');
    ids.add(Number(id));
  }
  assert.ok(ids.size > 0, 'missing generated functions');
  assert.deepEqual([...ids].sort((a, b) => a - b), Array.from({ length: ids.size }, (_, i) => i));
  const chunks = [];
  let offset = 0;
  for (const match of functions) {
    const index = match.index + match[0].length;
    chunks.push(source.slice(offset, index), ' q.profile_id=' + (Number(match[1]) + 1) + ';');
    offset = index;
  }
  chunks.push(source.slice(offset));
  source = chunks.join('');
  // Charge anonymous provider work to the nearest generated frame; bucket zero has no named owner.
  source = replaceCodeOnce(source, 'static void tick(void){',
    'static void tick(void){Frame *profile=active;unsigned walked=0;while(profile&&!profile->profile_id&&walked++<256)profile=profile->parent;++profile_ticks[profile&&profile->profile_id<=' + ids.size + '?profile->profile_id:0];');
  return replaceCodeOnce(source, 'static void die(const char *message){',
    'static uint64_t profile_ticks[' + (ids.size + 1) + '];static void die(const char *message){fprintf(stderr,"native-frame-profile steps=%" PRIu64 " limit=%" PRIu64 "\\n",steps,instruction_limit);unsigned walked=0;for(Frame *p=active;p&&walked++<256;p=p->parent){if(p->profile_id){fprintf(stderr,"native-frame-profile function=f%u line=%u\\n",p->profile_id-1,p->profile_line);}}fprintf(stderr,"native-frame-profile unattributed=%" PRIu64 "\\n",profile_ticks[0]);for(unsigned i=1;i<=' + ids.size + ';++i){if(profile_ticks[i])fprintf(stderr,"native-frame-profile ticks=f%u count=%" PRIu64 "\\n",i-1,profile_ticks[i]);}');
}

export function nativeFunctionNames(artifact) {
  assert.ok(artifact.startsWith('oox-bytecode 1\n'), 'unsupported bytecode header');
  const names = [];
  let owner = null;
  for (const line of artifact.split('\n')) {
    if (line.startsWith('class ')) {
      assert.equal(owner, null, 'nested bytecode class');
      owner = line.slice(6);
    } else if (line === 'end_class') {
      assert.notEqual(owner, null, 'unmatched bytecode class');
      owner = null;
    } else if (line.startsWith('fn ')) {
      assert.equal(owner, null, 'function inside bytecode class');
      names.push(line.slice(3));
    } else if (line === 'init') {
      assert.notEqual(owner, null, 'initializer outside bytecode class');
      names.push(owner + '::init');
    } else if (line.startsWith('msg ')) {
      assert.notEqual(owner, null, 'message outside bytecode class');
      names.push(owner + '::msg::' + line.slice(4));
    }
  }
  assert.equal(owner, null, 'unterminated bytecode class');
  assert.ok(names.length > 0 && names.every(Boolean), 'missing bytecode functions');
  assert.equal(new Set(names).size, names.length, 'duplicate bytecode functions');
  return names;
}

export function readNativeFrameProfile(source, artifact, stderr) {
  const lines = stderr.split('\n');
  const headers = lines.filter(line => line.startsWith('native-frame-profile steps='));
  assert.equal(headers.length, 1, 'expected one native frame profile');
  const header = /^native-frame-profile steps=(\d+) limit=(\d+)$/.exec(headers[0]);
  assert.ok(header, 'malformed native frame profile');
  const steps = Number(header[1]), instructionLimit = Number(header[2]);
  assert.ok(Number.isSafeInteger(steps) && steps >= 0);
  assert.ok(Number.isSafeInteger(instructionLimit) && instructionLimit > 0);
  const names = nativeFunctionNames(artifact);
  const code = generatedCode(source);
  const ids = [...code.matchAll(/static V f(\d+)\(V \*a,int n\)\{ Frame q=\{0\};/g)].map(match => Number(match[1]));
  assert.deepEqual(ids.sort((a, b) => a - b), Array.from({ length: names.length }, (_, i) => i),
    'generated function inventory differs from bytecode');
  const sourceLines = source.split('\n');
  const codeLines = code.split('\n');
  const lineOwners = Array(sourceLines.length).fill(null);
  let owner = null;
  for (const [index, line] of codeLines.entries()) {
    const definition = /^static V f(\d+)\(V \*a,int n\)\{ Frame q=\{0\};/.exec(line);
    if (definition) {
      assert.equal(owner, null, 'unterminated generated function');
      owner = Number(definition[1]);
    }
    if (owner !== null) {
      lineOwners[index] = owner;
      // NativeC emits this exact standalone footer for every generated function.
      if (line === ' }') owner = null;
    }
  }
  assert.equal(owner, null, 'unterminated generated function');
  const frames = lines.filter(line => line.startsWith('native-frame-profile function=')).map(line => {
    const match = /^native-frame-profile function=f(\d+) line=(\d+)$/.exec(line);
    assert.ok(match, 'malformed native frame');
    const id = Number(match[1]), lineNumber = Number(match[2]);
    assert.ok(Number.isSafeInteger(id) && id < names.length, 'unknown generated function');
    assert.ok(Number.isSafeInteger(lineNumber) && lineNumber > 0 && lineNumber <= sourceLines.length, 'invalid generated line');
    assert.ok(source.includes('static V f' + id + '(V *a,int n){ Frame q={0};'), 'missing generated function');
    assert.ok(codeLines[lineNumber - 1].includes('T();'), 'native frame does not identify an instruction');
    assert.equal(lineOwners[lineNumber - 1], id, 'native frame instruction belongs to another function');
    return { generatedFunction: 'f' + id, function: names[id], line: lineNumber,
      instruction: sourceLines[lineNumber - 1] };
  });
  assert.ok(frames.length > 0 && frames.length <= 256, 'missing or excessive native frames');
  const unattributedLines = lines.filter(line => line.startsWith('native-frame-profile unattributed='));
  assert.equal(unattributedLines.length, 1, 'expected one unattributed tick count');
  const unattributedMatch = /^native-frame-profile unattributed=(\d+)$/.exec(unattributedLines[0]);
  assert.ok(unattributedMatch, 'malformed unattributed tick count');
  const unattributedTicks = Number(unattributedMatch[1]);
  assert.ok(Number.isSafeInteger(unattributedTicks) && unattributedTicks >= 0);
  const seen = new Set();
  const functionTicks = lines.filter(line => line.startsWith('native-frame-profile ticks=')).map(line => {
    const match = /^native-frame-profile ticks=f(\d+) count=(\d+)$/.exec(line);
    assert.ok(match, 'malformed native tick count');
    const id = Number(match[1]), ticks = Number(match[2]);
    assert.ok(Number.isSafeInteger(id) && id < names.length && !seen.has(id), 'unknown or duplicate tick function');
    assert.ok(Number.isSafeInteger(ticks) && ticks > 0, 'invalid native tick count');
    seen.add(id);
    return { generatedFunction: 'f' + id, function: names[id], ticks };
  });
  const accountedTicks = functionTicks.reduce((total, item) => total + item.ticks, unattributedTicks);
  assert.ok(Number.isSafeInteger(accountedTicks) && accountedTicks === steps, 'native ticks do not reconcile');
  functionTicks.sort((a, b) => b.ticks - a.ticks || Number(a.generatedFunction.slice(1)) - Number(b.generatedFunction.slice(1)));
  return { steps, instructionLimit, frames, functionTicks, unattributedTicks, accountedTicks };
}
