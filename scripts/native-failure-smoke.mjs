import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { imageSources, verifyCompilerImage } from './native-compiler-image.mjs';

assert.equal(process.argv.length, 3, 'usage: node native-failure-smoke.mjs <native-image>');
const image = resolve(process.argv[2]);
verifyCompilerImage(image);
const scratch = mkdtempSync(join(tmpdir(), 'oxide-native-failure-'));
function run(command, args, options = {}) {
  const result = spawnSync(command, args, { cwd: scratch, env: {}, timeout: 240000, maxBuffer: 16 * 1024 * 1024, ...options });
  assert.ifError(result.error);
  assert.equal(result.signal, null, result.stderr?.toString());
  return result;
}
try {
  for (const path of imageSources) {
    assert.deepEqual(readFileSync(join(image, 'src', path)), readFileSync(new URL(`../${path}`, import.meta.url)), `stale image: ${path}`);
  }
  const input = join(scratch, 'failure.oox');
  writeFileSync(input, 'fn main() { Runtime.fail(File.read("message.txt")); }');
  const compiled = run(join(image, 'bin/oox'), ['compile', input, '--resource-profile', 'compiler']);
  assert.equal(compiled.status, 0, compiled.stderr.toString());
  assert.equal(compiled.stderr.length, 0);
  const source = join(scratch, 'failure.c');
  writeFileSync(source, compiled.stdout);
  const pipeSource = join(scratch, 'failure-pipe.c');
  const main = 'int main(int argc,char **argv){';
  assert.equal(compiled.stdout.toString().split(main).length, 2, 'unique native entrypoint');
  // Synchronize after sanitizer startup, before executing any application code.
  writeFileSync(pipeSource, compiled.stdout.toString().replace(main,
    `${main} char probe_gate; if(write(1,"ready",5)!=5 || read(0,&probe_gate,1)!=1) _Exit(2); if(fwrite("buffered output",1,15,stdout)!=15) _Exit(2);`));
  const messagePath = join(scratch, 'message.txt');
  const argumentsForFailure = ['--source', 'message.txt', messagePath];
  const controls = Array.from({ length: 32 }, (_, i) => String.fromCharCode(i)).join('') + String.fromCharCode(127) + '\\';
  const escaped = Array.from({ length: 32 }, (_, i) => `\\x${i.toString(16).padStart(2, '0')}`).join('') + '\\x7f\\\\';
  const cases = [
    ['', 'native-error: runtime failure\n'],
    ['plain failure', 'native-error: plain failure\n'],
    ['caf\u00e9 \u96ea', 'native-error: caf\u00e9 \u96ea\n'],
    [controls, `native-error: ${escaped}\n`],
    ['a'.repeat(4066), `native-error: ${'a'.repeat(4066)}\n`],
    ['a'.repeat(4067), `native-error: ${'a'.repeat(4066)} ...[truncated]\n`],
    ['a'.repeat(4065) + '\u00e9', `native-error: ${'a'.repeat(4065)} ...[truncated]\n`],
    ['a'.repeat(4064) + '\u00e9', `native-error: ${'a'.repeat(4064)}\u00e9\n`],
    ['\\'.repeat(2034), `native-error: ${'\\\\'.repeat(2033)} ...[truncated]\n`],
    ['\0'.repeat(1017), `native-error: ${'\\x00'.repeat(1016)} ...[truncated]\n`],
    ['a'.repeat(4063) + '\u{1f600}', `native-error: ${'a'.repeat(4063)} ...[truncated]\n`],
    ['x'.repeat(1024 * 1024), `native-error: ${'x'.repeat(4066)} ...[truncated]\n`],
  ];
  const binaries = [];
  for (const sanitized of [false, true]) {
    const binary = join(scratch, `failure-${sanitized}`);
    const flags = sanitized ? ['-O1', '-g', '-fsanitize=address,undefined', '-fno-sanitize-recover=all', '-fno-omit-frame-pointer'] : ['-O2'];
    const cc = run('/usr/bin/cc', ['-std=c11', ...flags, source, '-o', binary], { env: { PATH: '/usr/bin:/bin' } });
    assert.equal(cc.status, 0, cc.stderr.toString());
    const env = sanitized ? { PATH: '/usr/bin:/bin', UBSAN_OPTIONS: 'halt_on_error=1:print_stacktrace=1' } : {};
    for (const [message, expected] of cases) {
      writeFileSync(messagePath, message);
      const result = run(binary, argumentsForFailure, { env });
      assert.equal(result.status, 1);
      assert.equal(result.stdout.length, 0);
      assert.deepEqual(result.stderr, Buffer.from(expected));
      assert.ok(result.stderr.length <= 4096);
    }
    const pipeBinary = join(scratch, `failure-pipe-${sanitized}`);
    const pipeCc = run('/usr/bin/cc', ['-std=c11', ...flags, pipeSource, '-o', pipeBinary], { env: { PATH: '/usr/bin:/bin' } });
    assert.equal(pipeCc.status, 0, pipeCc.stderr.toString());
    binaries.push(pipeBinary);
  }
  writeFileSync(messagePath, 'x'.repeat(1024 * 1024));
  // Real inherited POSIX pipes, without a reader draining the full-pipe case.
  const pipeProbe = String.raw`
import fcntl, os, subprocess, sys
for binary in sys.argv[1:3]:
    for closed in [False, True]:
        for nonblocking in [False, True]:
            reader, writer = os.pipe()
            child = subprocess.Popen([binary, '--source', 'message.txt', sys.argv[3]], stderr=writer,
                stdout=subprocess.PIPE, stdin=subprocess.PIPE, env={'UBSAN_OPTIONS':'halt_on_error=1'})
            assert child.stdout.read(5) == b'ready', 'native entrypoint handshake failed'
            if closed:
                os.close(reader)
            else:
                os.set_blocking(writer, False)
                while True:
                    try: os.write(writer, b'x' * 4096)
                    except BlockingIOError: break
            os.set_blocking(writer, not nonblocking)
            before = fcntl.fcntl(writer, fcntl.F_GETFL)
            try:
                output, _ = child.communicate(b'x', timeout=3)
            except subprocess.TimeoutExpired as error:
                child.kill()
                child.communicate()
                raise RuntimeError(f'blocked diagnostic: {binary}, closed={closed}, nonblocking={nonblocking}') from error
            assert child.returncode == 1, child.returncode
            assert output == b'', 'unavailable diagnostic sink flushed buffered stdout'
            assert fcntl.fcntl(writer, fcntl.F_GETFL) == before, 'inherited descriptor flags changed'
            os.close(writer)
            if not closed: os.close(reader)
print('pipe probes passed')
`;
  const probe = run('python3', ['-c', pipeProbe, ...binaries, messagePath], { env: { PATH: process.env.PATH }, timeout: 15000 });
  assert.equal(probe.status, 0, probe.stderr.toString());
  assert.equal(probe.stdout.toString(), 'pipe probes passed\n');
  console.log(JSON.stringify({ variants: ['normal', 'asan-ubsan'], messageCases: cases.length,
    fullAndClosedPipeCases: 8, pipeProbesAfterSanitizerStartup: true,
    diagnosticByteLimit: 4096, inheritedDescriptorFlagsPreserved: true,
    explicitFailureRemainsFatal: true, requestLocalFailureContainment: false }, null, 2));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
