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
  const shortTick = generatedCode(source).includes('#define T tick()\n');
  source = replaceCodeOnce(source, shortTick ? '#define T tick()\n' : '#define T tick\n',
    shortTick ? '#define T (q.profile_line=__LINE__,tick())\n' : '#define T() (q.profile_line=__LINE__,tick())\n');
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

// Exclusive selected-callee ticks, attributed through anonymous provider frames.
// This is opt-in instrumentation of a disposable diagnostic executable only.
// Added literals can change pointer-hashed native cache collisions: use the
// ordinary diagnostic, not this layout, for resource comparisons.
export function instrumentNativeCallerTicks(source, artifact, targetFunction) {
  const names = nativeFunctionNames(artifact), target = names.indexOf(targetFunction);
  assert.ok(target >= 0, 'unknown caller-profile target');
  let traced = instrumentNativeFrames(source);
  const functions = [...generatedCode(traced).matchAll(/static V f(\d+)\(V \*a,int n\)\{ Frame q=\{0\};/g)];
  assert.equal(functions.length, names.length, 'caller-profile function inventory differs');
  const declaration = `static uint64_t profile_ticks[${names.length + 1}];`;
  traced = replaceCodeOnce(traced, declaration,
    declaration + `static uint64_t profile_caller_ticks[${names.length + 1}];`);
  const charge = `++profile_ticks[profile&&profile->profile_id<=${names.length}?profile->profile_id:0];`;
  traced = replaceCodeOnce(traced, charge, charge
    + `if(profile&&profile->profile_id==${target + 1}){Frame *caller=profile->parent;unsigned hops=0;while(caller&&!caller->profile_id&&hops++<256)caller=caller->parent;++profile_caller_ticks[caller&&caller->profile_id<=${names.length}?caller->profile_id:0];}`);
  const dump = `for(unsigned i=1;i<=${names.length};++i)`;
  return replaceCodeOnce(traced, dump,
    `fprintf(stderr,"native-caller-profile selected=f${target}\\n");for(unsigned c=0;c<=${names.length};++c){if(profile_caller_ticks[c])fprintf(stderr,"native-caller-profile target=f${target} caller=%u ticks=%" PRIu64 "\\n",c,profile_caller_ticks[c]);}` + dump);
}

export function readNativeCallerProfile(artifact, stderr, profile, targetFunction) {
  const names = nativeFunctionNames(artifact), target = names.indexOf(targetFunction);
  assert.ok(target >= 0, 'unknown caller-profile target');
  const rows = stderr.split('\n').filter(line => line.startsWith('native-caller-profile'));
  assert.equal(rows.filter(line => line === `native-caller-profile selected=f${target}`).length, 1,
    'missing or duplicate caller-profile selection');
  const seen = new Set(), callers = [];
  for (const row of rows) {
    if (row === `native-caller-profile selected=f${target}`) continue;
    const match = /^native-caller-profile target=f(\d+) caller=(\d+) ticks=(\d+)$/.exec(row);
    assert.ok(match && Number(match[1]) === target, 'malformed or mismatched caller-profile row');
    const caller = Number(match[2]), ticks = Number(match[3]);
    assert.ok(Number.isSafeInteger(caller) && caller <= names.length && !seen.has(caller),
      'unknown or duplicate caller');
    assert.ok(Number.isSafeInteger(ticks) && ticks > 0, 'invalid caller tick count');
    seen.add(caller);
    callers.push({generatedFunction: caller ? `f${caller - 1}` : null,
      function: caller ? names[caller - 1] : null, ticks});
  }
  const selected = profile.functionTicks.filter(row => row.generatedFunction === `f${target}`);
  assert.ok(selected.length <= 1, 'duplicate selected function ticks');
  if (selected.length) assert.equal(selected[0].function, targetFunction, 'selected function name differs');
  const ticks = selected[0]?.ticks ?? 0;
  assert.ok(Number.isSafeInteger(ticks) && ticks >= 0, 'invalid selected function ticks');
  const accountedTicks = callers.reduce((total, row) => total + row.ticks, 0);
  assert.ok(Number.isSafeInteger(accountedTicks) && accountedTicks === ticks, 'caller ticks do not reconcile');
  callers.sort((a, b) => b.ticks - a.ticks || String(a.generatedFunction).localeCompare(String(b.generatedFunction)));
  return {target: {generatedFunction: `f${target}`, function: targetFunction, ticks}, callers, accountedTicks,
    diagnosticOnly: true, resourceComparison: 'requires-control-without-caller-profiling'};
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
    assert.ok(/\bT(?:\(\))?;/.test(codeLines[lineNumber - 1]), 'native frame does not identify an instruction');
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
