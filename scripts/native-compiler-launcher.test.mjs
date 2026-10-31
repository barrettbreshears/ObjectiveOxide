import assert from 'node:assert/strict';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { setTimeout as delay } from 'node:timers/promises';
import test from 'node:test';

// Mock compilers exercise launcher behavior; the image smoke uses the real native compiler.
function mockBuild(c, before = '') {
  const quoted = `'${c.replaceAll("'", "'\\''")}'`;
  return `test -z "\${OOX_TEST_SECRET-}" || exit 9
case "$3" in create-build-destination|publish-build-destination)
  operation=$3; shift 3; destination= executable=
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --resource-profile) shift 2 ;;
      --source|--directory-read) shift 3 ;;
      --directory-new|--output-executable) destination=$3; shift 3 ;;
      --asset) executable=$3; shift 3 ;;
      *) exit 95 ;;
    esac
  done
  if [ "$operation" = create-build-destination ]; then
    mkdir "$destination" || exit $?
    printf '{"identity":"fixture"}\\n'
  else
    cp "$executable" "$destination" || exit $?
    chmod 755 "$destination" || exit $?
    printf 'native build publication complete\\n'
  fi
  exit 0 ;;
esac
${before}
if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\nfixture\\n'; exit 0; fi
test "$3" = build-bytecode || exit 90
source= work= compiler= platform=
while [ "$#" -gt 0 ]; do
  case "$1" in
    --resource-profile) shift 2 ;;
    --config|--source|--output|--execute|--execute-directory)
      case "$1:$2" in
        --output:build.source) source=$3 ;;
        --execute:build.compiler) compiler=$3 ;;
        --execute-directory:build.work) work=$3 ;;
        --config:build.platform) platform=$3 ;;
      esac
      shift 3 ;;
    *) exit 91 ;;
  esac
done
test "$source" = "$work/program.c" || exit 92
expected_compiler=/usr/bin/cc
if [ "$platform" = linux ]; then expected_compiler='${realpathSync('/usr/bin/cc')}'; fi
test "$compiler" = "$expected_compiler" || exit 93
printf '%s\\n' ${quoted} > "$source"
link= prefix=
if [ "$platform" = linux ]; then prefix=-B/usr/bin/; fi
if [ "$platform" = linux ] && /usr/bin/grep -qx '#define OOX_LINK_CRYPTO 1' "$source"; then link=-lcrypto; fi
(cd "$work" && "$compiler" -std=c11 -O2 $prefix program.c -o program $link) || exit $?
printf 'native compiler build complete\\n'`;
}

function setup(t, body = 'printf "oox-bytecode 1\\nfixture\\n"') {
  const root = mkdtempSync(join(tmpdir(), 'oxide-cli-unit-'));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const bin = join(root, 'image with spaces', 'bin');
  mkdirSync(bin, { recursive: true });
  const launcher = join(bin, 'oox');
  copyFileSync(new URL('./native-compiler-launcher.sh', import.meta.url), launcher);
  writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\n${body}\n`, { mode: 0o755 });
  const source = join(root, 'hello.oox');
  writeFileSync(source, 'fixture source');
  const invoke = args => spawnSync('/bin/sh', [launcher, ...args], {
    cwd: root, env: { ...process.env, OOX_TEST_SECRET: 'must-not-leak' },
    encoding: 'utf8', timeout: 10000,
  });
  return { root, launcher, bin, source, invoke };
}

function forceLinuxResolver(root, launcher, body) {
  const resolver = join(root, 'resolver');
  writeFileSync(resolver, `#!/bin/sh\ntest -z "\${OOX_TEST_SECRET-}" || exit 99\n${body}\n`, { mode: 0o755 });
  const original = readFileSync(launcher, 'utf8');
  assert.ok(original.includes('case "$(/usr/bin/uname -s)" in'));
  assert.ok(original.includes('/usr/bin/readlink -e /usr/bin/cc'));
  writeFileSync(launcher, original.replace('case "$(/usr/bin/uname -s)" in', 'case Linux in')
    .replace('/usr/bin/readlink -e /usr/bin/cc', `'${resolver}' -e /usr/bin/cc`));
}

for (const [name, body, diagnostic] of [
  ['resolver failure', 'exit 7', /system compiler resolution failed/],
  ['empty output', "printf ''", /must be in/],
  ['relative path', "printf 'gcc\\n'", /must be in/],
  ['outside system directory', "printf '/bin/sh\\n'", /must be in/],
  ['traversal', "printf '/usr/bin/../bin/cc\\n'", /invalid resolved compiler name/],
  ['multiple lines', "printf '/usr/bin/cc\\nextra\\n'", /invalid resolved compiler name/],
  ['missing executable', "printf '/usr/bin/oox-missing-compiler\\n'", /regular executable/],
]) {
  test(`Linux compiler resolution rejects ${name} without build fallback`, t => {
    const { root, launcher, bin, source, invoke } = setup(t);
    const marker = join(root, 'build-invoked');
    writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\nif [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\nfixture\\n'; else touch '${marker}'; fi\n`, { mode: 0o755 });
    forceLinuxResolver(root, launcher, body);
    const result = invoke(['run', source]);
    assert.equal(result.status, 1);
    assert.match(result.stderr, diagnostic);
    assert.equal(result.stdout, '');
    assert.equal(existsSync(marker), false);
  });
}

test('Linux compiler resolution grants canonical system executable without leaking environment', t => {
  const { root, launcher, source, invoke } = setup(t,
    mockBuild('#define _POSIX_C_SOURCE 200809L\nint main(void){return 0;}'));
  forceLinuxResolver(root, launcher, `test "$1:$2:$3" = '-e:/usr/bin/cc:' || exit 98\nprintf '%s\\n' '${realpathSync('/usr/bin/cc')}'`);
  const result = invoke(['run', source]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '');
});

for (const [name, publication, status, diagnostic] of [
  ['contaminated acknowledgement', 'printf "native build publication complete\\nextra\\n"; exit 0', 1, /invalid publication acknowledgement/],
  ['missing acknowledgement', 'exit 0', 1, /invalid publication acknowledgement/],
  ['runtime rejection', 'printf "publication denied\\n" >&2; exit 7', 7, /publication denied/],
]) {
  test(`native build rejects publication ${name} without a shell fallback`, t => {
    const c = '#define _POSIX_C_SOURCE 200809L\nint main(void){return 0;}';
    const body = mockBuild(c).replace('    cp "$executable" "$destination" || exit $?', `    ${publication}`);
    const { root, source, invoke } = setup(t, body);
    const destination = join(root, 'publication rejected');
    const result = invoke(['build', source, destination]);
    assert.equal(result.status, status); assert.equal(result.stdout, '');
    assert.match(result.stderr, diagnostic);
    assert.equal(existsSync(join(destination, 'program')), false);
    assert.equal(readdirSync(root).some(path => path.startsWith('.oox-build.')), false);
  });
}

test('native launcher preserves literal paths and grants and clears compiler environment', t => {
  const { root, invoke } = setup(t, 'test -z "${OOX_TEST_SECRET-}" || exit 9\nprintf "oox-bytecode 1\\n"\nprintf "<%s>\\n" "$@"');
  const input = 'source with spaces;$(touch injected).oox';
  const result = invoke(['bytecode', input, '--source', 'nested/lib.oox', 'library with spaces.oox']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  assert.equal(result.stdout, `oox-bytecode 1\n<--config>\n<compiler.mode>\n<bytecode>\n<--config>\n<compiler.input>\n<${input}>\n<--source>\n<${input}>\n<${join(realpathSync(root), input)}>\n<--source>\n<nested/lib.oox>\n<library with spaces.oox>\n`);
  assert.equal(existsSync(join(root, 'injected')), false);
});

for (const mode of ['bytecode', 'compile', 'lower', 'run', 'build', 'serve']) {
  test(`native launcher rejects compiler-result errors in ${mode}`, t => {
    const { source, root, invoke } = setup(t, 'printf "compiler-error\\nfixture diagnostic\\n"');
    const destination = join(root, 'new-build');
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : []),
      ...(mode === 'serve' ? ['--', '--listen', '127.0.0.1:0', '100'] : [])]);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, 'compiler-error\nfixture diagnostic\n');
    assert.equal(existsSync(destination), false);
  });
}

test('native launcher preserves native runtime failure status and diagnostics', t => {
  const { source, invoke } = setup(t, 'printf "partial output"\nprintf "native-error: fixture\\n" >&2\nexit 7');
  const result = invoke(['compile', source]);
  assert.equal(result.status, 7);
  assert.equal(result.stdout, '');
  assert.equal(result.stderr, 'native-error: fixture\n');
});

test('native serve selects service only for application and keeps compiler grants separate', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['serve', source, '--config', 'compiler.only', 'secret', '--',
    '--listen', '127.0.0.1:0', '100', '--config', 'application.key', 'literal value']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stderr, '');
  assert.equal(result.stdout, '<--resource-profile>\n<service>\n<--listen>\n<127.0.0.1:0>\n<100>\n<--config>\n<application.key>\n<literal value>\n');
});

test('native serve forwards literal binary assets only to the application', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100',
    '--asset', 'images/raw.bin', 'image with spaces;literal.bin']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '<--resource-profile>\n<service>\n<--listen>\n<127.0.0.1:0>\n<100>\n<--asset>\n<images/raw.bin>\n<image with spaces;literal.bin>\n');
  assert.equal(invoke(['run', source, '--asset', 'images/raw.bin', 'raw.bin']).status, 64);
});

test('native serve forwards time/random authority only to the application', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--time-random', 'system', 'none']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '<--resource-profile>\n<service>\n<--listen>\n<127.0.0.1:0>\n<100>\n<--time-random>\n<system>\n<none>\n');
  assert.equal(invoke(['run', source, '--time-random', 'system', 'system']).status, 64);
});

test('native serve forwards literal output authority only to the application', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { root, source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--output', 'state/data', 'path with spaces;$(touch injected)']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '<--resource-profile>\n<service>\n<--listen>\n<127.0.0.1:0>\n<100>\n<--output>\n<state/data>\n<path with spaces;$(touch injected)>\n');
  assert.equal(existsSync(join(root, 'injected')), false);
  assert.equal(invoke(['run', source, '--output', 'state/data', 'path']).status, 64);
  assert.equal(invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--output', 'state/data']).status, 64);
});

test('native serve forwards executable output authority without compiler exposure', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { root, source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--output-executable', 'bin/program', 'path with spaces;$(touch injected)']);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /<--output-executable>\n<bin\/program>\n<path with spaces;\$\(touch injected\)>/);
  assert.equal(existsSync(join(root, 'injected')), false);
  assert.equal(invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--output-executable', 'bin/program']).status, 64);
});

test('native serve forwards new-directory authority without compiler exposure', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { root, source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--directory-new', 'tree', 'path with spaces;$(touch injected)']);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /<--directory-new>\n<tree>\n<path with spaces;\$\(touch injected\)>/);
  assert.equal(existsSync(join(root, 'injected')), false);
  assert.equal(invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--directory-new', 'tree']).status, 64);
});

test('native source-directory authority is literal and confined to application arguments', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\nint main(int argc,char **argv){for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  const { root, source, invoke } = setup(t, mockBuild(c));
  const locator = 'path with spaces;$(touch injected)';
  for (const mode of ['run', 'serve']) {
    const listener = mode === 'serve' ? ['--listen', '127.0.0.1:0', '100'] : [];
    const result = invoke([mode, source, '--', ...listener, '--source-directory', 'project', locator]);
    assert.equal(result.status, 0, result.stderr);
    assert.ok(result.stdout.endsWith(`<--source-directory>\n<project>\n<${locator}>\n`));
    assert.equal(existsSync(join(root, 'injected')), false);
  }
  assert.equal(invoke(['run', source, '--source-directory', 'project', locator]).status, 64);
  assert.equal(invoke(['serve', source, '--', '--listen', '127.0.0.1:0', '100', '--source-directory', 'project']).status, 64);
});

test('native run and build link the selected platform digest provider', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\n#define OOX_LINK_CRYPTO 1\n#include <stdio.h>\n#ifdef __APPLE__\n#include <CommonCrypto/CommonDigest.h>\n#else\n#include <openssl/sha.h>\n#endif\nint main(void){unsigned char digest[32];\n#ifdef __APPLE__\nif(!CC_SHA256("abc",3,digest))return 1;\n#else\nif(!SHA256((const unsigned char *)"abc",3,digest))return 1;\n#endif\nfor(int i=0;i<32;i++)printf("%02x",digest[i]);puts("");return 0;}';
  const { root, source, invoke } = setup(t, mockBuild(c));
  const expected = 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\n';
  const result = invoke(['run', source]);
  assert.equal(result.status, 0, result.stderr); assert.equal(result.stdout, expected);
  const directory = join(root, 'digest build with spaces');
  const built = invoke(['build', source, directory]);
  assert.equal(built.status, 0, built.stderr);
  const execution = spawnSync(join(directory, 'program'), [], { encoding: 'utf8', env: {}, timeout: 10000 });
  assert.equal(execution.status, 0, execution.stderr); assert.equal(execution.stdout, expected);
});

test('native serve rejects missing, duplicate or overridden listener/profile grants before compiling', t => {
  const { source, invoke } = setup(t, 'exit 99');
  for (const options of [[], ['--'], ['--', '--listen', '127.0.0.1:0', '100', '--listen', '127.0.0.1:0', '100'],
    ['--', '--listen', '127.0.0.1:0', '100', '--resource-profile', 'default'],
    ['--', '--listen', '127.0.0.1:0'], ['--', '--unknown']]) {
    const result = invoke(['serve', source, ...options]);
    assert.ok([1, 64].includes(result.status), result.stderr);
    assert.equal(result.stdout, '');
  }
});

for (const [signal, status, observed] of [['SIGINT', 130, 'TERM'], ['SIGTERM', 143, 'TERM']]) {
  test(`native serve normalizes ${signal} to TERM, reaps the application and removes scratch`, async t => {
    const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\n#include <signal.h>\n#include <unistd.h>\nstatic volatile sig_atomic_t stopped;static void stop(int s){stopped=s;}\nint main(void){signal(SIGINT,stop);signal(SIGTERM,stop);printf("ready:%s\\n",__FILE__);fflush(stdout);while(!stopped)pause();puts(stopped==SIGINT?"INT":"TERM");return 0;}';
    const { root, launcher, bin, source } = setup(t);
    const buildLog = join(root, 'build.args');
    writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\n${mockBuild(c, `printf '%s\\0' "$@" > '${buildLog}'`)}\n`);
    const child = spawn('/bin/sh', [launcher, 'serve', source, '--', '--listen', '127.0.0.1:0', '100'], { cwd: root, env: {} });
    let stdout = '', stderr = '';
    child.stdout.on('data', data => { stdout += data; });
    child.stderr.on('data', data => { stderr += data; });
    const closed = new Promise((resolve, reject) => {
      child.once('error', reject);
      child.once('close', (status, signal) => resolve({ status, signal }));
    });
    try {
      for (let i = 0; i < 500 && !stdout.includes('\n'); i++) await delay(10);
      assert.ok(stdout.startsWith('ready:'), stderr);
      const temporarySource = stdout.split('\n')[0].slice('ready:'.length);
      child.kill(signal);
      assert.deepEqual(await closed, { status, signal: null });
      assert.equal(stdout, `ready:${temporarySource}\n${observed}\n`);
      assert.equal(stderr, '');
      const compilerArgs = readFileSync(buildLog, 'utf8').split('\0');
      const work = compilerArgs[compilerArgs.indexOf('build.work') + 1];
      assert.ok(work.startsWith('/tmp/oox-native-command.'));
      assert.equal(existsSync(work), false);
    } finally {
      if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
      await closed;
    }
  });
}

for (const payload of ['empty', 'wrong-header', 'truncated-error']) {
  test(`native launcher rejects invalid output envelope ${payload}`, t => {
    const body = payload === 'empty' ? ':' : `printf '${payload}'`;
    const { source, invoke } = setup(t, body);
    const result = invoke(['compile', source]);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /invalid output envelope/);
  });
}

test('native launcher missing executable never falls back to Rust', t => {
  const { source, bin, invoke } = setup(t);
  rmSync(join(bin, 'oox-native'));
  const result = invoke(['bytecode', source]);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /no Rust fallback/);
});

for (const mode of ['build', 'run', 'serve']) {
  for (const [name, body, diagnostic] of [
    ['old C envelope', 'printf "#define _POSIX_C_SOURCE 200809L\\n"', /invalid build acknowledgement/],
    ['contaminated receipt', 'printf "native compiler build complete\\nextra\\n"', /invalid build acknowledgement/],
    ['missing executable', 'printf "native compiler build complete\\n"', /did not produce an executable/],
  ]) {
    test(`native ${mode} rejects ${name} without host compiler fallback`, t => {
      const { root, source, invoke } = setup(t, `if [ "$3" = bytecode ]; then printf 'oox-bytecode 1\\n'; else ${body}; fi`);
      const destination = join(root, 'unpublished');
      const result = invoke([mode, source, ...(mode === 'build' ? [destination] : []),
        ...(mode === 'serve' ? ['--', '--listen', '127.0.0.1:0', '100'] : [])]);
      assert.equal(result.status, 1);
      assert.equal(result.stdout, '');
      assert.match(result.stderr, diagnostic);
      assert.equal(existsSync(destination), false);
      assert.equal(readdirSync(root).some(path => path.startsWith('.oox-build.')), false);
    });
  }
}

test('native build rejects non-compiler authority and application separators before execution', t => {
  const { root, source, invoke } = setup(t, 'exit 99');
  for (const options of [['--execute', 'build.compiler', '/bad'], ['--output', 'build.source', '/bad'],
    ['--'], ['--config', 'key'], ['--resource-profile']]) {
    const result = invoke(['build', source, join(root, 'unpublished'), ...options]);
    assert.equal(result.status, 64);
    assert.equal(result.stdout, '');
    assert.equal(existsSync(join(root, 'unpublished')), false);
  }
});

test('native launcher validates usage before invoking the compiler', t => {
  const { invoke } = setup(t, 'exit 99');
  for (const args of [[], ['serve'], ['run'], ['build', 'source.oox']]) {
    const result = invoke(args);
    assert.equal(result.status, 64, result.stderr);
    assert.equal(result.stdout, '');
  }
  const help = invoke(['--help']);
  assert.equal(help.status, 0);
  assert.match(help.stdout, /usage:/);
});

test('native run isolates compiler options from literal application grants and clears application environment', t => {
  const { root, bin, source, invoke } = setup(t);
  const log = join(root, 'compiler-arguments');
  const c = '#define _POSIX_C_SOURCE 200809L\n#include <stdio.h>\n#include <stdlib.h>\nint main(int argc,char **argv){if(getenv("OOX_TEST_SECRET")||getenv("TMPDIR"))return 9;for(int i=1;i<argc;i++)printf("<%s>\\n",argv[i]);return 0;}';
  writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\n${mockBuild(c, `printf '<%s>\\n' "$@" >> '${log}'`)}\n`);
  const application = ['--config', 'app.secret', 'literal\n;$(touch injected)', '--source', 'data.txt', 'path with spaces', '--resource-profile', 'default'];
  const result = invoke(['run', source, '--config', 'compiler.setting', '--', '--resource-profile', 'compiler', '--', ...application]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, application.map(value => `<${value}>\n`).join(''));
  const compilerArgs = readFileSync(log, 'utf8');
  assert.ok(compilerArgs.includes('<compiler.setting>\n<-->\n'));
  assert.equal(compilerArgs.match(/<compiler>\n/g)?.length, 2);
  assert.equal(compilerArgs.includes('app.secret'), false);
  assert.equal(compilerArgs.includes('literal'), false);
  assert.equal(existsSync(join(root, 'injected')), false);
});

test('native run does not forward compiler grants when no application separator is present', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\nint main(int argc,char **argv){return argc==1?0:9;}';
  const { source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['run', source, '--config', 'compiler.only', 'value']);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, '');
});

test('native run preserves application failure status', t => {
  const c = '#define _POSIX_C_SOURCE 200809L\nint main(void){return 7;}';
  const { source, invoke } = setup(t, mockBuild(c));
  const result = invoke(['run', source, '--']);
  assert.equal(result.status, 7, result.stderr);
  assert.equal(result.stdout, '');
});

test('native run rejects malformed compiler options before invoking a native stage', t => {
  const { source, invoke } = setup(t, 'exit 99');
  for (const options of [['--config', 'key'], ['--source', 'key'], ['--resource-profile'], ['--unknown']]) {
    const result = invoke(['run', source, ...options]);
    assert.equal(result.status, 64);
    assert.equal(result.stdout, '');
  }
});

test('native build refuses existing directories, files and dangling symlinks', t => {
  const { root, source, invoke } = setup(t, 'exit 99');
  for (const kind of ['directory', 'file', 'symlink']) {
    const path = join(root, kind);
    if (kind === 'directory') mkdirSync(path);
    if (kind === 'file') writeFileSync(path, 'untouched');
    if (kind === 'symlink') symlinkSync(join(root, 'absent'), path);
    const result = invoke(['build', source, path]);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /destination already exists/);
  }
  assert.equal(readFileSync(join(root, 'file'), 'utf8'), 'untouched');
});

test('native build linker failure publishes nothing and cleans its private staging directory', t => {
  const { root, source, invoke } = setup(t, mockBuild('#define _POSIX_C_SOURCE 200809L\ninvalid C'));
  const destination = join(root, 'failed-build');
  const result = invoke(['build', source, destination]);
  assert.notEqual(result.status, 0);
  assert.equal(result.stdout, '');
  assert.equal(existsSync(destination), false);
  assert.equal(readdirSync(root).some(path => path.startsWith('.oox-build.')), false);
});

for (const mode of ['build', 'run', 'serve']) {
  test(`native ${mode} grants native build authority and preserves literal compiler options`, t => {
    const { root, bin, source, invoke } = setup(t);
    const buildLog = join(root, 'build.args');
    const c = '#define _POSIX_C_SOURCE 200809L\nint main(void) { return 0; }';
    writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\n${mockBuild(c, `printf '%s\\0' "$@" > '${buildLog}'`)}\n`, { mode: 0o755 });
    const options = ['--source', 'nested/lib.oox', 'path with spaces;$(touch injected)',
      '--config', 'literal.option', '--source', '--resource-profile', 'compiler',
      '--source', 'other.oox', 'other path'];
    const destination = join(root, 'build output');
    const application = mode === 'serve' ? ['--', '--listen', '127.0.0.1:0', '100']
      : mode === 'run' ? ['--', '--source', 'app.txt', 'application path'] : [];
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : []), ...options, ...application]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, '');
    const args = path => readFileSync(path, 'utf8').split('\0').slice(0, -1);
    const built = args(buildLog);
    assert.deepEqual(built.slice(0, 8), ['--config', 'compiler.mode', 'build-bytecode',
      '--config', 'native.input', 'program.ooxbc', '--source', 'program.ooxbc']);
    const retained = ['--config', 'literal.option', '--source', '--resource-profile', 'compiler'];
    assert.deepEqual(built.slice(9, 9 + retained.length), retained);
    const fixed = built.slice(9 + retained.length);
    assert.deepEqual(fixed.slice(0, 2), ['--config', 'build.platform']);
    assert.ok(['darwin', 'linux'].includes(fixed[2]));
    assert.deepEqual(fixed.slice(3, 5), ['--output', 'build.source']);
    assert.ok(fixed[5].endsWith('/program.c'));
    assert.deepEqual(fixed.slice(6, 11), ['--execute', 'build.compiler',
      fixed[2] === 'linux' ? realpathSync('/usr/bin/cc') : '/usr/bin/cc', '--execute-directory', 'build.work']);
    assert.equal(fixed[5], join(fixed[11], 'program.c'));
    assert.equal(built.includes('app.txt'), false);
    assert.equal(existsSync(join(root, 'injected')), false);
  });
}

test('explicit native lower retains caller source grants', t => {
  const { source, invoke } = setup(t, 'printf "#define _POSIX_C_SOURCE 200809L\\n"\nprintf "<%s>\\n" "$@"');
  const options = ['--source', 'extra.oox', 'literal path', '--resource-profile', 'compiler'];
  const result = invoke(['lower', source, ...options]);
  assert.equal(result.status, 0, result.stderr);
  assert.ok(result.stdout.endsWith(options.map(value => `<${value}>\n`).join('')));
});

for (const mode of ['build', 'run']) {
  test(`native ${mode} validates native build errors and hides intermediate IR`, t => {
    const { root, source, invoke } = setup(t, 'printf "compiler-error\\nlowering failed\\n"');
    const destination = join(root, 'new-build');
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : [])]);
    assert.equal(result.status, 1);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, 'compiler-error\nlowering failed\n');
    assert.equal(existsSync(destination), false);
    assert.equal(readdirSync(root).some(path => path.startsWith('.oox-build.')), false);
  });
  test(`native ${mode} preserves native build runtime failures without publishing output`, t => {
    const { root, source, invoke } = setup(t, 'printf "partial C"; printf "native-error: lower quota\\n" >&2; exit 7');
    const destination = join(root, 'new-build');
    const result = invoke([mode, source, ...(mode === 'build' ? [destination] : [])]);
    assert.equal(result.status, 7);
    assert.equal(result.stdout, '');
    assert.equal(result.stderr, 'native-error: lower quota\n');
    assert.equal(existsSync(destination), false);
  });
}

test('native launcher termination stops and reaps its active compiler child', async t => {
  const { root, bin, launcher, source } = setup(t);
  const pidFile = join(root, 'child.pid');
  writeFileSync(join(bin, 'oox-native'), `#!/bin/sh\nprintf '%s' "$$" > '${pidFile}'\nexec /bin/sleep 30\n`);
  const child = spawn('/bin/sh', [launcher, 'compile', source], { cwd: root, env: {} });
  const completion = new Promise((resolve, reject) => {
    child.once('error', reject);
    child.once('close', (status, signal) => resolve({ status, signal }));
  });
  let compilerPid;
  try {
    for (let attempts = 0; attempts < 200; attempts++) {
      if (existsSync(pidFile)) compilerPid = Number(readFileSync(pidFile, 'utf8'));
      if (Number.isSafeInteger(compilerPid) && compilerPid > 0) break;
      await delay(10);
    }
    assert.ok(Number.isSafeInteger(compilerPid) && compilerPid > 0);
    child.kill('SIGTERM');
    const result = await completion;
    assert.deepEqual(result, { status: 143, signal: null });
    assert.throws(() => process.kill(compilerPid, 0), { code: 'ESRCH' });
  } finally {
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGKILL');
    if (compilerPid) {
      try { process.kill(compilerPid, 'SIGKILL'); } catch (error) { if (error.code !== 'ESRCH') throw error; }
    }
    await completion;
  }
});
