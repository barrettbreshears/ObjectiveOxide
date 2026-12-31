// Syntax, dispatch and ownership compare front ends. Scopes compares
// rooted and explicit source selection without changing the fixed corpus.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { runExecutionContracts } from './compiler-execution.mjs';
import { runSourceScopeContracts } from './compiler-source-scopes.mjs';
import { stageLocalLauncher } from './native-local-launcher.mjs';

const suites = {
  syntax: [
    ['S01', 'fn main() { println("雪\\n\\r"); }'],
    ['S02', 'fn main() { @ }', /unexpected character/],
    ['S03', 'fn main() { println(9223372036854775807); }'],
    ['S04', 'fn main() { println(9223372036854775808); }', /invalid integer literal/],
    ['S05', 'fn main() { println("open', /unterminated/],
    ['S06', 'fn main() { println(1) }', /expected `;`/],
    ['S07', 'fn main() { let a = 1; ', /expected/],
    ['S08', 'import "missing.oox"; fn main() {}', /missing import/],
    ['S09', 'import "lib.oox"; fn main() {}', /cycle/,
      { 'lib.oox': 'import "main.oox";' }],
    ['S10', 'import "lib.oox"; fn main() { println(answer()); }', null,
      { 'lib.oox': 'fn answer() -> Number { return 42; }' }],
    ['S11', 'import "lib.oox"; fn main() {}', /not declared in this package boundary/,
      { 'lib.oox': 'fn hidden() {}' }, ['main.oox']],
    ['S12', 'import "a.oox"; import "b.oox"; fn main() { println(shared()); }', null, {
      'a.oox': 'import "lib.oox"; fn left() -> String { return shared(); }',
      'b.oox': 'import "lib.oox"; fn right() -> String { return shared(); }',
      'lib.oox': 'fn shared() -> String { return "once"; }',
    }],
    ['S13', 'import "lib.oox"; fn main() {}', /lib\.oox:1:\d+:/,
      { 'lib.oox': 'fn invalid() { @ }' }],
    ['S14', 'import "missing.oox"; fn main() { @ }', /unexpected character/],
    ['S15', 'fn main() { println(helper()); }', null,
      { 'lib.oox': 'fn helper() -> Number { return 1; }' }],
    ['S16', Buffer.from([0xff, 0xfe]), /UTF-8|utf-8/],
    ['S17', 'import "../outside.oox"; fn main() {}', /not declared in this package boundary/],
    ['S18', String.raw`fn main() { println("a\q"); println("a\\q"); println("\b\f\/\u0041\雪"); }`],
    ['S19', 'import "lib.oox"; fn main() {}', /duplicate top-level symbol/, { 'lib.oox': 'fn main() {}' }],
  ],
  dispatch: [
    ['T01', 'fn good() -> Result<String, String> { return Result.ok("ok"); } ' +
      'fn main() { let result = good(); println([result valueOr: "missing"]); }'],
    ['T02', 'fn bad() -> Result<String> { return Result.ok("ok"); } fn main() {}', /Result/],
    ['T03', 'fn bad(v: String<Number>) {} fn main() {}', /String/],
    ['T04', 'class Box { var v: Missing; } fn main() {}', /Missing/],
    ['T05', 'fn main() { missing(); }', /unknown function/],
    ['T06', 'fn greet(name: String) {} fn main() { greet(); }', /greet/],
    ['T07', 'fn greet(name: String) {} fn main() { greet(4); }', /type mismatch/],
    ['T08', 'fn main() { String.concat("a", 1); }', /type mismatch/],
    ['T09', 'fn main() { Clock.now(1); }', /Clock.now/],
    ['T10', 'class C { init name: String {} } fn main() { let c = C name: 1; }', /type mismatch/],
    ['T11', 'class C {} fn main() { let c = C; [c missing]; }', /missing/],
    ['T12', 'class C { msg set v: String {} } fn main() { let c = C; [c set: 1]; }', /type mismatch/],
    ['T13', 'class C { msg title -> String { return "ok"; } } fn main() { let c = C; println([c title]); }'],
    ['T14', 'fn title() -> String { return 1; } fn main() {}', /type mismatch/],
    ['T15', 'protocol P { msg run; } class C: P {} fn main() {}', /run/],
    ['T16', 'protocol P { msg set v: String; } class C: P { msg set v: Number {} } fn main() {}', /set/],
    ['T17', 'protocol P { msg set v: String; } class C: P { msg set v: String { println(v); } } ' +
      'fn main() { let c = C; [c set: "received"]; }'],
    ['T18', 'class C: Missing {} fn main() {}', /Missing/],
    ['T19', 'fn notify() {} fn main() { let j = Job.start("x"); [j onComplete: notify]; }', /notify|argument|parameter/],
    ['T20', 'fn main() { let f = |v| v; }', /unexpected character/],
    ['T21', 'fn main() { let n = Number.add(1, Number.add(2, 3)); println(n); }'],
    ['T22', 'class C { msg draw x: Number y y: Number {} } fn main() { let c = C; [c draw: 1 z: 2]; }', /draw/],
    ['T23', 'fn show(result: Result<Number, String>) { if [result isOk] { println([result valueOr: 0]); } ' +
      'else { println([result errorOr: "unexpected"]); } } ' +
      'fn main() { let value = Result.ok(1); show(value); let failure = Result.err("missing"); show(failure); }'],
    ['T24', 'fn main() { println(Unknown.call()); }', /unknown/i],
    ['T25', 'fn main() { let x = 1; println(x.noField); }', /field|member/i],
    // Drop the owner's frame, then exceed the native arena's 65,536 block
    // descriptors before reading the result. Use heap strings in both calls.
    ['T26', 'fn copy(v: &String) -> String { return String.concat(v, ""); } ' +
      'fn make() -> String { let input = String.concat("borrowed", "-value"); return copy(input); } ' +
      'fn main() { let result = make(); let count = 66000; while Number.isPositive(count) { ' +
      'String.concat("reclaim", "-space"); count = Number.subtract(count, 1); } println(result); }'],
    ['T27', 'fn bad(v: Missing) {} fn main() {}', /Missing/],
    ['T28', 'protocol P { msg set v: String; } class C: P { msg set v: String extra n: Number {} } fn main() {}', /set/],
    ['T29', 'fn main() { let c = 5; if c { println(c); } }', /Bool/],
    ['T30', 'fn title() -> String {} fn main() {}'],
    ['T31', 'class C { var n: Number; } fn main() { let c = C; c.n = "no"; }', /type mismatch/],
    ['T32', 'fn use(j: Job) {} fn main() {}', /Job/],
  ],
  ownership: [
    ['B01', 'fn take(s: String) {} fn main() { let x = "x"; take(x); println(x); }', /moved value/],
    ['B02', 'fn main() { let x = "x"; let y = x; println(x); }', /moved value/],
    ['B03', 'class C { var s: String; } fn main() { let c = C; let x = "x"; c.s = x; println(x); }', /moved value/],
    ['B04', 'fn read(s: &String) { println(s); } fn main() { let x = String.concat("own", "er"); read(x); println(x); }'],
    ['B05', 'fn f(a: &String, b: &mut String) {} fn main() { let x = "x"; f(x,x); }', /borrow/],
    ['B06', 'fn f(a: &mut String, b: &mut String) {} fn main() { let x = "x"; f(x,x); }', /borrow/],
    ['B07', 'fn f(a: &String, b: &String) { println(a); println(b); } fn main() { let x = "x"; f(x,x); }'],
    ['B08', 'fn f(x: &String) -> String { return x; } fn main() {}', /borrowed/],
    ['B09', 'fn take(x: String) {} fn f(x: &String) { take(x); } fn main() {}', /borrowed/],
    ['B10', 'class C { var s: String; } fn f(x: &String) { let c = C; c.s = x; } fn main() {}', /borrowed/],
    ['B11', 'fn f(c: Bool,x: &String) -> String { let y = "a"; if c { y = x; } return y; } fn main() {}', /borrowed/],
    ['B12', 'fn f(c: Bool) { let x = "x"; if c { let y = x; } println(x); } fn main() {}', /moved value/],
    ['B13', 'fn f(c: Bool) { let x = "x"; if c {} else { let y = x; } println(x); } fn main() {}', /moved value/],
    ['B14', 'fn f() -> String { let x = "x"; return x; println(x); } fn main() {}', /moved value/],
    ['B15', 'fn main() { let x = 1; let y = x; println(x); println(y); }'],
    ['B16', 'fn f(x: &Number) -> Number { return x; } fn main() { let n = 7; let y = f(n); n = 8; println(y); println(n); }'],
    ['B17', 'fn main() { let x = "x"; if true { let x = "y"; println(x); } println(x); }'],
    ['B18', 'fn main() { let x = "x"; while false { let y = x; } println(x); }', /moved value/],
    ['B19', 'fn main() { let x = "x"; let y = x; x = "new"; println(x); println(y); }'],
    ['B20', 'fn f(x: &mut String) { println(x); } fn main() { let x = "x"; f(x); f(x); println(x); }'],
    ['B21', 'fn main() { if true { let local = 1; } println(local); }', /local/],
    ['B22', 'fn f() { println(x); } fn main() { let x = "x"; f(); }', /x/],
    ['B23', 'fn finish() { while true { println("inside"); return; } println("fell-through"); } ' +
      'fn main() { finish(); println("returned"); }'],
    ['B24', 'fn main() { let x = "x"; let f = |v| x; }', /unexpected character/],
  ],
};

const [, , flag, directory, receipt, suite] = process.argv;
const diagnostics = new Set(['S02', 'S04', 'S05', 'S06', 'S07', 'S08', 'S09', 'S13', 'S14', 'S16', 'S17', 'T20', 'B24']);
// A body refusal must name the offending declaration or binding. Where the
// existing linked checker has its own wording, pin that specific reason.
const semantics = new Map([
  ['T02', null], ['T03', null], ['T04', null], ['T05', 'unknown linked function missing'],
  ['T06', 'function greet expects 1 arguments, got 0'],
  ['T07', 'function greet argument expects String but got Number'],
  ['T08', 'function String.concat argument expects String but got Number'],
  ['T09', 'function Clock.now expects 0 arguments, got 1'],
  ['T10', null], ['T11', null], ['T12', null],
  ['T14', 'function title returns Number but declares String'],
  ['T15', 'class C does not implement protocol P message run'],
  ['T16', 'class C implements protocol P message set: with incompatible parameter types'],
  ['T18', 'unknown protocol Missing for class C'],
  ['T19', null], ['T22', null], ['T25', null],
  ['T27', null], ['T28', 'class C does not implement protocol P message set:'],
  ['T29', 'if condition expects Bool but got Number'],
  ['T31', null], ['T32', null],
  ['B01', null], ['B02', null], ['B03', null], ['B05', null], ['B06', null],
  ['B08', null], ['B09', null], ['B10', null], ['B11', null], ['B12', null],
  ['B13', null], ['B14', null], ['B18', null],
  ['B21', 'unknown linked local local'], ['B22', 'unknown linked local x'],
]);
const names = [...Object.keys(suites), 'execution', 'diagnostics', 'semantics', 'scopes'];
assert.ok(flag === '--local-build' && process.argv.length === 6 && names.includes(suite),
  'usage: compiler-contracts.mjs --local-build directory receipt-sha256 ' + names.join('|'));
const reference = fileURLToPath(new URL('../bootstrap/engine/target/release/objective-oxide', import.meta.url));
const sha = data => createHash('sha256').update(data).digest('hex');
const scratch = realpathSync(mkdtempSync(join(tmpdir(), 'oox-contracts-')));

function check(cwd, program, args, prefix, definitions, expectedError) {
  const result = spawnSync(program, args, { cwd, env: {}, timeout: 20000, encoding: 'utf8', maxBuffer: 8388608 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  if (result.status === 0) {
    assert.equal(result.stderr, '');
    assert.ok(result.stdout.startsWith(prefix), result.stdout.slice(0, 160));
    if (definitions) definitions.push(...[...result.stdout.matchAll(/^fn (\w+)/gm)].map(m => m[1]));
    return null;
  }
  assert.equal(result.status, 1, result.stderr);
  assert.equal(result.stdout, '');
  assert.ok(result.stderr.trim());
  if (expectedError) assert.equal(result.stderr, expectedError + '\n');
  return program === reference ? result.stderr.trim().replaceAll(cwd + '/', '') : result.stderr.trim();
}

function compareFrontEnds(launcher) {
  writeFileSync(join(scratch, 'outside.oox'), 'fn outside() {}');
  const rows = [];
  const selected = suite === 'diagnostics' ? diagnostics : suite === 'semantics' ? semantics : null;
  const cases = selected
    ? Object.values(suites).flat().filter(([id]) => selected.has(id))
    : suites[suite];
  for (const [id, main, refusal, files = {}, allowed] of cases) {
    assert.ok(!rows.some(row => row.id === id), 'duplicate row ' + id);
    const cwd = join(scratch, id);
    mkdirSync(cwd);
    const inputs = { 'main.oox': main, ...files };
    for (const [name, source] of Object.entries(inputs)) writeFileSync(join(cwd, name), source);
    const paths = allowed ?? Object.keys(inputs);
    const rust = check(cwd, reference, ['typecheck-set', ...paths], 'typecheck set: type-ok');
    if (refusal) assert.match(rust ?? '', refusal, id + ' unexpected reference outcome: ' + rust);
    else assert.equal(rust, null, id + ' unexpected reference refusal: ' + rust);
    const functions = [];
    // S15 supplies lib.oox to the explicit set only. The rooted command
    // must fail before it can publish an artifact with a dangling call.
    const expected = diagnostics.has(id) ? 'native-error: ' + rust
      : id === 'S15' ? 'compiler-error\nunknown linked function helper'
      : semantics.has(id) ? 'compiler-error\n' + (semantics.get(id) ?? rust) : null;
    const native = check(cwd, launcher, ['bytecode', 'main.oox'], 'oox-bytecode 1\n', functions, expected);
    if (expected) assert.equal(native, expected, id + ' missing native diagnostic');
    const outcome = !rust && !native ? 'both admitted'
      : !native ? 'native admitted' : !rust ? 'native refused'
      : semantics.get(id) ? 'same refusal, different wording'
      : expected ? 'same diagnostic'
      : native === rust ? 'same refusal' : 'different refusals';
    rows.push({ id, inputsSha256: sha(JSON.stringify({ inputs, paths })), rust, native, functions, outcome });
  }
  if (selected) assert.equal(rows.length, selected.size);
  return rows;
}

try {
  const launcher = stageLocalLauncher(scratch, directory, receipt);
  const rows = suite === 'execution'
    ? runExecutionContracts({ scratch, launcher, reference, suites })
    : suite === 'scopes' ? runSourceScopeContracts({ scratch, launcher, reference })
      : compareFrontEnds(launcher);
  const platform = suite === 'execution' ? { platform: process.platform, arch: process.arch } : {};
  console.log(JSON.stringify({ suite, receipt, referenceSha256: sha(readFileSync(reference)), ...platform, rows }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
