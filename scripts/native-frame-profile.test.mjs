import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import test from 'node:test';
import { instrumentNativeFrames, instrumentNativeCallerTicks, nativeFunctionNames, readNativeFrameProfile, readNativeCallerProfile } from './native-frame-profile.mjs';

const source = 'typedef struct Frame { unsigned size,locals,slots[256]; struct Frame *parent; } Frame;\n#define T tick\nstatic void die(const char *message){exit(1);}static void tick(void){if(++steps>instruction_limit)die("budget");}\nstatic V f0(V *a,int n){ Frame q={0};\nT();return finish(&q,val(0,0));\n }\n';
const artifact = 'oox-bytecode 1\nmodule test\nentry main\nfn main\nreturn_unit\nend\n';

test('native frame instrumentation leaves resource and tick checks untouched', () => {
  const real = readFileSync(new URL('../build/native-compiler.c', import.meta.url), 'utf8');
  const traced = instrumentNativeFrames(real);
  for (const contract of ['#define DEFAULT_INSTRUCTION_LIMIT 50000000', '#define DEFAULT_OUTPUT_LIMIT 65536',
    'arena[16777216]', 'if(++steps>instruction_limit)', 'now.tv_sec-started.tv_sec>180']) {
    assert.ok(real.includes(contract)); assert.ok(traced.includes(contract));
  }
  assert.ok(traced.includes(real.includes('#define T tick()\n')
    ? '#define T (q.profile_line=__LINE__,tick())'
    : '#define T() (q.profile_line=__LINE__,tick())'));
  assert.ok(traced.includes('q.profile_id=1;'));
  assert.ok(real.includes('#define T tick'));
});

test('native frame instrumentation fails closed on unsupported or ambiguous layouts', () => {
  assert.throws(() => instrumentNativeFrames('unknown'));
  assert.throws(() => instrumentNativeFrames(source + '\n#define T tick\n'));
  assert.throws(() => instrumentNativeFrames(source.replace('f0(', 'f1(')));
  assert.throws(() => instrumentNativeFrames(source + '\nstatic V f0(V *a,int n){ Frame q={0};'));
});

test('native frame instrumentation supports shortened tick statements', () => {
  const short = source.replace('#define T tick\n', '#define T tick()\n').replace('T();return', 'T;return');
  const traced = instrumentNativeFrames(short);
  assert.ok(traced.includes('#define T (q.profile_line=__LINE__,tick())\n'));
  assert.ok(traced.includes('T;return'));
});

test('native profiler preserves embedded C templates and comments byte for byte', () => {
  const data = source + 'static V f99(V *a,int n){ Frame q={0};\nT();\n }\n';
  const prefix = `static const char *backend = ${JSON.stringify(data)};\n/* ${data} */\n// ${data.replaceAll('\n', ' ')}\n`;
  const traced = instrumentNativeFrames(prefix + source);
  assert.ok(traced.startsWith(prefix));
  const report = readNativeFrameProfile(traced, artifact, frameReport(0, prefix.split('\n').length - 1 + 5));
  assert.equal(report.frames[0].function, 'main');
  assert.equal(report.functionTicks.length, 1);
});

test('native profiler refuses data-only anchors and malformed literal/comment framing', () => {
  const data = `static const char *backend = ${JSON.stringify(source)};\n`;
  assert.throws(() => instrumentNativeFrames(data + source.replace('typedef struct Frame', 'typedef struct Other')));
  assert.throws(() => instrumentNativeFrames(data + source.replace('static void tick(void){', 'static void other(void){')));
  for (const suffix of ['\nchar *bad = "unfinished', "\nchar bad = 'unfinished", '\n/* unfinished', '\nchar *bad = "line\nbreak";']) {
    assert.throws(() => instrumentNativeFrames(source + suffix));
  }
  assert.doesNotThrow(() => instrumentNativeFrames(source + '\n// valid comment at EOF'));
});

test('native profiler keeps escaped quotes and continued literal/comment text opaque', () => {
  const declaration = source.split('\n')[0];
  for (const newline of ['\n', '\r\n']) {
    const prefix = `// continued \\${newline}${declaration}\nstatic const char *continued = "text \\${newline}${declaration}";\n`
      + String.raw`static int quote = '\''; static int slash = '\\';` + '\n';
    const traced = instrumentNativeFrames(prefix + source);
    assert.ok(traced.startsWith(prefix));
    assert.equal(readNativeFrameProfile(traced, artifact,
      frameReport(0, prefix.split('\n').length - 1 + 5)).frames[0].function, 'main');
  }
});

test('native frame attribution refuses instruction markers that appear only in data', () => {
  for (const body of ['const char *text="T();";return finish(&q,val(0,0));', '/* T(); */return finish(&q,val(0,0));']) {
    const traced = instrumentNativeFrames(source.replace('T();return finish(&q,val(0,0));', body));
    assert.throws(() => readNativeFrameProfile(traced, artifact, frameReport(0, 5)), /does not identify an instruction/);
  }
});

test('native function mapping mirrors ordered class-member normalization', () => {
  assert.deepEqual(nativeFunctionNames('oox-bytecode 1\nclass C\nfield value\ninit\nend_init\nmsg use:\nend_msg\nend_class\nfn main\nend\n'),
    ['C::init', 'C::msg::use:', 'main']);
  for (const body of ['class C\n', 'msg use:\n', 'init\n', 'end_class\n', 'fn main\nfn main\n']) {
    assert.throws(() => nativeFunctionNames('oox-bytecode 1\n' + body));
  }
});

test('native frame reader binds a fatal location to generated code and bytecode name', () => {
  const traced = instrumentNativeFrames(source);
  const report = readNativeFrameProfile(traced, artifact,
    'native-frame-profile steps=50000001 limit=50000000\nnative-frame-profile function=f0 line=5\nnative-frame-profile unattributed=1\nnative-frame-profile ticks=f0 count=50000000\nnative-error: instruction budget exceeded\n');
  assert.deepEqual(report, { steps: 50000001, instructionLimit: 50000000,
    frames: [{ generatedFunction: 'f0', function: 'main', line: 5, instruction: 'T();return finish(&q,val(0,0));' }],
    functionTicks: [{ generatedFunction: 'f0', function: 'main', ticks: 50000000 }], unattributedTicks: 1, accountedTicks: 50000001 });
});

test('native frame reader attributes shortened ticks and rejects data-only markers', () => {
  const short = source.replace('#define T tick\n', '#define T tick()\n').replace('T();return', 'T;return');
  const traced = instrumentNativeFrames(short);
  const report = readNativeFrameProfile(traced, artifact, frameReport(0, 5));
  assert.equal(report.frames[0].instruction, 'T;return finish(&q,val(0,0));');
  for (const body of ['const char *text="T;";return finish(&q,val(0,0));', '/* T; */return finish(&q,val(0,0));']) {
    assert.throws(() => readNativeFrameProfile(instrumentNativeFrames(short.replace('T;return finish(&q,val(0,0));', body)), artifact, frameReport(0, 5)), /does not identify an instruction/);
  }
});

const twoFunctions = source + 'static V f1(V *a,int n){ Frame q={0};\nT();return finish(&q,val(0,1));\n }\nstatic V helper(void){T();return val(0,0);}\n';
const twoArtifacts = artifact + 'fn helper\nreturn_unit\nend\n';
function frameReport(id, line) {
  return `native-frame-profile steps=1 limit=1\nnative-frame-profile function=f${id} line=${line}\nnative-frame-profile unattributed=0\nnative-frame-profile ticks=f${id} count=1\n`;
}
test('native frame reader accepts each instruction only for its owning function', () => {
  const traced = instrumentNativeFrames(twoFunctions);
  for (const [id, line] of [[0, 5], [1, 8]]) {
    const report = readNativeFrameProfile(traced, twoArtifacts, frameReport(id, line));
    assert.equal(report.frames[0].generatedFunction, `f${id}`);
    assert.equal(report.frames[0].line, line);
  }
});
for (const [name, input, id, line, error] of [
  ['another function', twoFunctions, 0, 8, /belongs to another function/],
  ['earlier function', twoFunctions, 1, 5, /belongs to another function/],
  ['non-generated helper', twoFunctions, 1, 10, /belongs to another function/],
  ['provider prelude', twoFunctions.replace('exit(1);', 'T();exit(1);'), 0, 3, /belongs to another function/],
  ['missing first footer', twoFunctions.replace('\n }\n', '\n'), 0, 5, /unterminated generated function/],
  ['ambiguous footer', twoFunctions.replace('\n }\n', '\n } \n'), 0, 5, /unterminated generated function/],
  ['missing final footer', twoFunctions.replace('val(0,1));\n }\n', 'val(0,1));\n'), 0, 5, /unterminated generated function/],
]) test(`native frame reader rejects ${name} attribution`, () => {
  assert.throws(() => readNativeFrameProfile(instrumentNativeFrames(input), twoArtifacts, frameReport(id, line)), error);
});
test('native tick reader rejects missing, duplicate, invalid and unreconciled accounting', () => {
  const traced = instrumentNativeFrames(source);
  const prefix = 'native-frame-profile steps=4 limit=3\nnative-frame-profile function=f0 line=5\n';
  for (const rows of [
    '', 'native-frame-profile unattributed=oops\n', 'native-frame-profile unattributed=1\n',
    'native-frame-profile unattributed=1\nnative-frame-profile unattributed=1\nnative-frame-profile ticks=f0 count=3\n',
    'native-frame-profile unattributed=1\nnative-frame-profile ticks=f1 count=3\n',
    'native-frame-profile unattributed=1\nnative-frame-profile ticks=f0 count=0\n',
    'native-frame-profile unattributed=1\nnative-frame-profile ticks=f0 count=2\n',
    'native-frame-profile unattributed=1\nnative-frame-profile ticks=f0 count=2\nnative-frame-profile ticks=f0 count=1\n',
    'native-frame-profile unattributed=9007199254740992\n',
  ]) assert.throws(() => readNativeFrameProfile(traced, artifact, prefix + rows));
  assert.ok(traced.includes('walked++<256'));
  assert.throws(() => instrumentNativeFrames(source.replace('static void tick(void){', 'static void other(void){')));
});

test('native tick accounting includes anonymous provider work and preserves fatal limits', () => {
  const fixture = `#include <stdint.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
static const char *backend_template = ${JSON.stringify(source)};
typedef int V;
typedef struct Frame { unsigned size,locals,slots[256]; struct Frame *parent; } Frame;
static Frame *active;
static uint64_t steps,instruction_limit=4;
static void die(const char *message){fprintf(stderr,"native-error: %s\\n",message);exit(1);}
static void tick(void){if(++steps>instruction_limit)die("instruction budget exceeded");}
#define T tick
static V f1(V *a,int n){ Frame q={0};
q.parent=active;active=&q;T();active=q.parent;return 0;
 }
static V f0(V *a,int n){ Frame q={0};
q.parent=active;active=&q;
T();
Frame helper={0};helper.parent=&q;active=&helper;tick();
f1(NULL,0);
active=NULL;tick();active=&q;
T();active=q.parent;return 0;
 }
int main(int argc,char **argv){if(argc>1)instruction_limit=5;f0(NULL,0);return 0;}
`;
  const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-ticks-'));
  try {
    for (const sanitized of [false, true]) {
      for (const profiled of [false, true, 'caller', 'caller-root']) {
        const path = join(scratch, 'fixture.c'), binary = join(scratch, 'fixture');
        const generated = typeof profiled === 'string'
          ? instrumentNativeCallerTicks(fixture, twoArtifacts, profiled === 'caller' ? 'helper' : 'main')
          : profiled ? instrumentNativeFrames(fixture) : fixture;
        writeFileSync(path, generated);
        const build = spawnSync('/usr/bin/cc', ['-std=c11', ...(sanitized
          ? ['-O1', '-fsanitize=address,undefined', '-fno-sanitize-recover=all'] : ['-O2']), path, '-o', binary],
        { timeout: 30000, maxBuffer: 1024 * 1024 });
        assert.ifError(build.error); assert.equal(build.signal, null); assert.equal(build.status, 0, build.stderr.toString());
        const env = { ASAN_OPTIONS: 'symbolize=0', UBSAN_OPTIONS: 'halt_on_error=1' };
        const ok = spawnSync(binary, ['success'], { env, timeout: 10000, maxBuffer: 65536 });
        assert.ifError(ok.error); assert.equal(ok.signal, null); assert.equal(ok.status, 0);
        assert.equal(ok.stdout.length, 0); assert.equal(ok.stderr.length, 0);
        const failed = spawnSync(binary, [], { env, timeout: 10000, maxBuffer: 65536 });
        assert.ifError(failed.error); assert.equal(failed.signal, null); assert.equal(failed.status, 1);
        assert.equal(failed.stdout.length, 0);
        const stderr = failed.stderr.toString();
        assert.ok(stderr.endsWith('native-error: instruction budget exceeded\n'));
        if (profiled) {
          assert.match(stderr, /steps=5 limit=4\n/);
          assert.match(stderr, /unattributed=1\n/);
          assert.match(stderr, /ticks=f0 count=3\n/);
          assert.match(stderr, /ticks=f1 count=1\n/);
          const report = readNativeFrameProfile(generated, twoArtifacts, stderr);
          assert.equal(report.accountedTicks, 5);
          assert.equal(report.frames[0].function, 'main');
          if (typeof profiled === 'string') {
            const target = profiled === 'caller' ? 'helper' : 'main';
            const callers = readNativeCallerProfile(twoArtifacts, stderr, report, target);
            assert.equal(callers.accountedTicks, profiled === 'caller' ? 1 : 3);
            assert.deepEqual(callers.callers, profiled === 'caller'
              ? [{generatedFunction:'f0', function:'main', ticks:1}]
              : [{generatedFunction:null, function:null, ticks:3}]);
          }
        } else assert.equal(stderr, 'native-error: instruction budget exceeded\n');
      }
    }
  } finally { rmSync(scratch, { recursive: true, force: true }); }
});

test('caller profiling rejects unknown targets and mismatched source inventories', () => {
  assert.throws(() => instrumentNativeCallerTicks(source, artifact, 'missing'), /unknown caller-profile target/);
  assert.throws(() => instrumentNativeCallerTicks(source, twoArtifacts, 'helper'), /inventory differs/);
  assert.ok(instrumentNativeCallerTicks(source, artifact, 'main').includes('if(++steps>instruction_limit)'));
});

test('caller profile reader reconciles exclusive ticks and refuses malformed evidence', () => {
  const profile={functionTicks:[{generatedFunction:'f1',function:'helper',ticks:4}]};
  const text='native-caller-profile selected=f1\nnative-caller-profile target=f1 caller=1 ticks=3\nnative-caller-profile target=f1 caller=0 ticks=1\n';
  assert.equal(readNativeCallerProfile(twoArtifacts,text,profile,'helper').accountedTicks,4);
  for(const invalid of [
    '', text.replace('selected=f1','selected=f0'), text+ 'native-caller-profile selected=f1\n',
    text.replace('target=f1','target=f0'), text.replace('caller=1','caller=3'),
    text.replace('ticks=3','ticks=0'), text.replace('ticks=3','ticks=4'),
    text.replace('ticks=3','ticks=9007199254740992'), text.replace('caller=0','caller=1'),
    text+'native-caller-profile malformed\n',
  ]) assert.throws(() => readNativeCallerProfile(twoArtifacts,invalid,profile,'helper'));
  assert.deepEqual(readNativeCallerProfile(artifact,'native-caller-profile selected=f0\n',{functionTicks:[]},'main').callers,[]);
});

test('native frame reader rejects incomplete, ambiguous and out-of-range diagnostics', () => {
  const traced = instrumentNativeFrames(source);
  const header = 'native-frame-profile steps=50000001 limit=50000000\n';
  for (const stderr of ['', header, header + header + 'native-frame-profile function=f0 line=5\n',
    header + 'native-frame-profile function=f1 line=5\n', header + 'native-frame-profile function=f0 line=0\n',
    header + 'native-frame-profile function=f0 line=3\n',
    header + 'native-frame-profile function=f0 line=999\n', header + 'native-frame-profile function=f0 line=oops\n']) {
    assert.throws(() => readNativeFrameProfile(traced, artifact, stderr));
  }
  assert.throws(() => readNativeFrameProfile(traced, artifact + 'fn extra\nend\n',
    header + 'native-frame-profile function=f0 line=5\n'));
});
