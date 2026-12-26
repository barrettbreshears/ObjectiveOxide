// Compare front ends without executing submitted programs. A generic stage
// failure is never credited as a matching diagnostic.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdtempSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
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
      'a.oox': 'import "lib.oox";', 'b.oox': 'import "lib.oox";',
      'lib.oox': 'fn shared() -> String { return "once"; }',
    }],
    ['S13', 'import "lib.oox"; fn main() {}', /lib\.oox:1:\d+:/,
      { 'lib.oox': 'fn invalid() { @ }' }],
    ['S14', 'import "missing.oox"; fn main() { @ }', /unexpected character/],
    ['S15', 'fn main() { println(helper()); }', null,
      { 'lib.oox': 'fn helper() -> Number { return 1; }' }],
    ['S16', Buffer.from([0xff, 0xfe]), /UTF-8|utf-8/],
    ['S17', 'import "../outside.oox"; fn main() {}', /not declared in this package boundary/],
    ['S18', 'fn main() { println("a\\\\q"); }'],
    ['S19', 'import "lib.oox"; fn main() {}', /duplicate top-level symbol/, { 'lib.oox': 'fn main() {}' }],
  ],
  dispatch: [
    ['T01', 'fn good() -> Result<String, String> { return Result.ok("ok"); } fn main() {}'],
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
    ['T17', 'protocol P { msg set v: String; } class C: P { msg set v: String {} } fn main() {}'],
    ['T18', 'class C: Missing {} fn main() {}', /Missing/],
    ['T19', 'fn notify() {} fn main() { let j = Job.start("x"); [j onComplete: notify]; }', /notify|argument|parameter/],
    ['T20', 'fn main() { let f = |v| v; }', /unexpected character/],
    ['T21', 'fn main() { let n = Number.add(1, Number.add(2, 3)); println(n); }'],
    ['T22', 'class C { msg draw x: Number y y: Number {} } fn main() { let c = C; [c draw: 1 z: 2]; }', /draw/],
    ['T23', 'fn main() { let value = Result.ok(1); }'],
    ['T24', 'fn main() { println(Unknown.call()); }', /unknown/i],
    ['T25', 'fn main() { let x = 1; println(x.noField); }', /field|member/i],
    ['T26', 'fn copy(v: &String) -> String { return String.concat(v, ""); } fn main() { println(copy("q")); }'],
    ['T27', 'fn bad(v: Missing) {} fn main() {}', /Missing/],
    ['T28', 'protocol P { msg set v: String; } class C: P { msg set v: String extra n: Number {} } fn main() {}', /set/],
    ['T29', 'fn main() { let c = 5; if c { println(c); } }', /Bool/],
    ['T30', 'fn title() -> String {} fn main() {}'],
    ['T31', 'class C { var n: Number; } fn main() { let c = C; c.n = "no"; }', /type mismatch/],
    ['T32', 'fn use(j: Job) {} fn main() {}', /Job/],
  ],
};

const [, , flag, directory, receipt, suite] = process.argv;
assert.ok(flag === '--local-build' && process.argv.length === 6 && Object.hasOwn(suites, suite),
  'usage: compiler-contracts.mjs --local-build directory receipt-sha256 ' + Object.keys(suites).join('|'));
const reference = fileURLToPath(new URL('../bootstrap/engine/target/release/objective-oxide', import.meta.url));
const sha = data => createHash('sha256').update(data).digest('hex');
const scratch = realpathSync(mkdtempSync(join(tmpdir(), 'oox-contracts-')));

function check(cwd, program, args, prefix, definitions) {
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
  return result.stderr.trim().replaceAll(cwd + '/', '');
}

try {
  const launcher = stageLocalLauncher(scratch, directory, receipt);
  writeFileSync(join(scratch, 'outside.oox'), 'fn outside() {}');
  const rows = [];
  for (const [id, main, refusal, files = {}, allowed] of suites[suite]) {
    assert.ok(!rows.some(row => row.id === id), 'duplicate row ' + id);
    const cwd = join(scratch, id);
    mkdirSync(cwd);
    const inputs = { 'main.oox': main, ...files };
    for (const [name, source] of Object.entries(inputs)) writeFileSync(join(cwd, name), source);
    const paths = allowed ?? Object.keys(inputs);
    const rust = check(cwd, reference, ['typecheck-set', ...paths], 'typecheck set: type-ok');
    const functions = [];
    const native = check(cwd, launcher, ['bytecode', 'main.oox'], 'oox-bytecode 1\n', functions);
    if (refusal) assert.match(rust ?? '', refusal, id + ' unexpected reference outcome: ' + rust);
    else assert.equal(rust, null, id + ' unexpected reference refusal: ' + rust);
    const outcome = !rust && !native ? 'both admitted'
      : !native ? 'native admitted' : !rust ? 'native refused'
      : native === rust ? 'same refusal' : 'different refusals';
    rows.push({ id, inputsSha256: sha(JSON.stringify({ inputs, paths })), rust, native, functions, outcome });
  }
  console.log(JSON.stringify({ suite, receipt, referenceSha256: sha(readFileSync(reference)), rows }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
