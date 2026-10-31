import assert from 'node:assert/strict';
import { mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { constants, tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { spawn, spawnSync } from 'node:child_process';
import { after, before, test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { parseResourceReport } from './native-resource-report.mjs';

let scratch, probe, fixture, waitFailureProbe, signalErrnoProbe, cleanupFailureProbe;
const reportFailureProbes = [];
const startupFailureProbes = [];
let brokenStartupProbe, cpuExitRaceProbe;
const descriptorFailureProbes = [];
const limitReadbackProbes = [];
const startupSignalProbes = [];
const cpuAccountingProbes = [];
before(() => {
  scratch = mkdtempSync(join(tmpdir(), 'oxide-resource-test-'));
  probe = join(scratch, 'probe');
  fixture = join(scratch, 'fixture');
  const source = join(scratch, 'fixture.c');
  writeFileSync(source, `#define _DEFAULT_SOURCE
#include <signal.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>
int main(int argc, char **argv) {
  const char *mode = argc > 1 ? argv[1] : "payload";
  if (!strcmp(mode, "inherited-cpu")) {
    struct rlimit limit = {1, 2};
    if (argc != 4 || setrlimit(RLIMIT_CPU, &limit)) return 33;
    char *args[] = {argv[2], "--cpu-seconds", "3", argv[3], "cpu-limit", "1", "2", NULL};
    execv(argv[2], args); return 34;
  }
  if (!strcmp(mode, "cpu-limit")) {
    struct rlimit limit;
    if (argc != 4 || getrlimit(RLIMIT_CPU, &limit)) return 35;
    if (limit.rlim_cur != (rlim_t)atoi(argv[2]) || limit.rlim_max != (rlim_t)atoi(argv[3])) return 36;
    pid_t child = fork();
    if (child < 0) return 37;
    if (!child) {
      struct rlimit inherited;
      _exit(getrlimit(RLIMIT_CPU, &inherited) || inherited.rlim_cur != limit.rlim_cur || inherited.rlim_max != limit.rlim_max);
    }
    int status;
    if (waitpid(child, &status, 0) != child || !WIFEXITED(status) || WEXITSTATUS(status)) return 38;
    puts("CPU limits inherited"); return 0;
  }
#if defined(__linux__)
  if (!strcmp(mode, "inherited-address-space")) {
    struct rlimit limit = {32 * 1048576, 32 * 1048576};
    if (argc != 4 || setrlimit(RLIMIT_AS, &limit)) return 26;
    char *args[] = {argv[2], "--address-space-mib", "64", argv[3], "address-space", "32", NULL};
    execv(argv[2], args); return 27;
  }
  if (!strcmp(mode, "address-space")) {
    struct rlimit limit;
    if (argc != 3 || getrlimit(RLIMIT_AS, &limit)) return 28;
    size_t expected = (size_t)atoi(argv[2]) * 1048576;
    if (limit.rlim_cur != expected || limit.rlim_max != expected) return 29;
    void *excess = mmap(NULL, expected + 1048576, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (excess != MAP_FAILED || errno != ENOMEM) return 30;
    void *recovered = mmap(NULL, 1048576, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    if (recovered == MAP_FAILED) return 31;
    ((volatile unsigned char *)recovered)[0] = 1;
    if (munmap(recovered, 1048576)) return 32;
    puts("address-space limit enforced; recovered"); return 0;
  }
#endif
  if (!strcmp(mode, "inherited-limit")) {
    struct rlimit limit = {16, 16};
    if (argc != 4 || setrlimit(RLIMIT_NOFILE, &limit)) return 24;
    char *args[] = {argv[2], "--fd-limit", "32", argv[3], "descriptor-limit", "16", NULL};
    execv(argv[2], args); return 25;
  }
  if (!strcmp(mode, "descriptor-limit")) {
    struct rlimit limit;
    if (argc != 3 || getrlimit(RLIMIT_NOFILE, &limit)) return 20;
    unsigned expected = (unsigned)atoi(argv[2]);
    if (limit.rlim_cur != expected || limit.rlim_max != expected) return 21;
    int descriptors[1024], count = 0;
    while (count < 1024) {
      int fd = open("/dev/null", O_RDONLY);
      if (fd < 0) break;
      descriptors[count++] = fd;
    }
    if (!count || count >= (int)expected || errno != EMFILE) return 22;
    for (int i = 0; i < count; i++) close(descriptors[i]);
    int recovered = open("/dev/null", O_RDONLY);
    if (recovered < 0) return 23;
    close(recovered);
    puts("descriptor limit enforced; recovered"); return 0;
  }
  if (!strcmp(mode, "closed-report")) {
    if (argc != 4) return 13;
    close(2);
    char *args[] = {argv[2], argv[3], "background", NULL};
    execv(argv[2], args);
    return 14;
  }
  if (!strcmp(mode, "broken-pid")) {
    int channel[2];
    if (argc != 4 || pipe(channel)) return 9;
    close(channel[0]);
    if (dup2(channel[1], 3) < 0) return 10;
    if (channel[1] != 3) close(channel[1]);
    char *args[] = {argv[2], "--pid-fd-3", argv[3], "sleep", NULL};
    execv(argv[2], args);
    return 11;
  }
  if (!strcmp(mode, "memory")) {
    volatile unsigned char *memory = malloc(32 * 1024 * 1024);
    if (!memory) return 8;
    for (size_t i = 0; i < 32 * 1024 * 1024; i += 4096) memory[i] = 1;
    free((void *)memory);
    return 0;
  }
  if (!strcmp(mode, "pid")) {
    if (fcntl(3, F_GETFL) != -1 || errno != EBADF) return 12;
    printf("%ld\\n", (long)getpid()); return 0;
  }
  if (!strcmp(mode, "startup-fds")) {
    for (int fd = 3; fd <= 5; fd++) {
      if (fcntl(fd, F_GETFL) != -1 || errno != EBADF) return 15;
    }
  }
  if (!strcmp(mode, "signal")) { raise(SIGTERM); return 1; }
  if (!strcmp(mode, "pipe-signal")) { raise(SIGPIPE); return 1; }
  if (!strcmp(mode, "background") || !strcmp(mode, "tree") || !strcmp(mode, "cpu-tree")) {
    int ready[2];
    if (pipe(ready)) return 2;
    pid_t worker = fork();
    if (worker < 0) return 3;
    if (!worker) {
      close(ready[0]);
      signal(SIGTERM, SIG_IGN);
      if (write(ready[1], "r", 1) != 1) return 4;
      close(ready[1]);
      sleep(8);
      puts("escaped worker"); fflush(stdout);
      return 0;
    }
    close(ready[1]);
    char byte;
    if (read(ready[0], &byte, 1) != 1) return 5;
    close(ready[0]);
  }
  if (!strcmp(mode, "cpu-busy") || !strcmp(mode, "cpu-ignore") || !strcmp(mode, "cpu-tree")) {
    if (strcmp(mode, "cpu-busy") && signal(SIGXCPU, SIG_IGN) == SIG_ERR) return 39;
    volatile unsigned long work = 0;
    for (;;) work++;
  }
  puts(mode); fflush(stdout);
  if (!strcmp(mode, "sleep") || !strcmp(mode, "tree")) sleep(5);
  return !strcmp(mode, "fail") ? 7 : 0;
}
`);
  for (const [input, output] of [
    [join(dirname(fileURLToPath(import.meta.url)), 'native-resource-probe.c'), probe],
    [source, fixture],
  ]) {
    const result = spawnSync('/usr/bin/cc', ['-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output]);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr.toString());
  }
  const waitFailureSource = join(scratch, 'wait-failure.c');
  waitFailureProbe = join(scratch, 'wait-failure-probe');
  const probeSource = join(dirname(fileURLToPath(import.meta.url)), 'native-resource-probe.c');
  if (process.platform === 'darwin') {
    for (const fault of ['initial-read', 'live-read', 'overflow', 'regression', 'wait', 'interval', 'termination', 'permission', 'exit-race', 'exit-race-wait', 'exit-race-interval', 'timebase']) {
      const input = join(scratch, `cpu-${fault}.c`);
      const output = join(scratch, `cpu-${fault}-probe`);
      writeFileSync(input, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <libproc.h>
#include <mach/mach_time.h>
#include <signal.h>
#include <stdint.h>
#include <string.h>
#include <sys/wait.h>
#include <time.h>
${['initial-read', 'live-read', 'overflow', 'regression'].includes(fault) ? `
static unsigned reads;
static int checked_usage(int pid, int flavor, rusage_info_t *buffer) {
  int result = proc_pid_rusage(pid, flavor, buffer);
  reads++;
  ${fault === 'initial-read' ? 'errno = EIO; return -1;' : ''}
  ${fault === 'live-read' ? 'if (reads >= 2) { errno = EIO; return -1; }' : ''}
  ${fault === 'overflow' ? 'if (!result) { struct rusage_info_v0 *value = (void *)buffer; value->ri_user_time = UINT64_MAX; value->ri_system_time = 1; }' : ''}
  ${fault === 'regression' ? 'if (!result) { struct rusage_info_v0 *value = (void *)buffer; value->ri_user_time = reads == 1 ? 1 : 0; value->ri_system_time = 0; }' : ''}
  return result;
}
#define proc_pid_rusage checked_usage` : ''}
${fault === 'wait' ? `static int refused_wait(idtype_t type, id_t pid, siginfo_t *info, int options) {
  (void)type; (void)pid; (void)info; (void)options; errno = EIO; return -1;
}
#define waitid refused_wait` : ''}
${fault === 'interval' ? `static int refused_interval(const struct timespec *value, struct timespec *remaining) {
  (void)value; (void)remaining; errno = EIO; return -1;
}
#define nanosleep refused_interval` : ''}
${['termination','permission'].includes(fault) ? `static int refused_termination(pid_t pid, int signal_number) {
  static int refused;
  if (signal_number == SIGKILL && !refused++) { errno = ${fault==='permission'?'EPERM':'EIO'}; return -1; }
  return kill(pid, signal_number);
}
#define kill refused_termination` : ''}
${['exit-race','exit-race-wait','exit-race-interval'].includes(fault) ? `static int exiting, hidden;
static int exiting_termination(pid_t pid, int signal_number) {
  int result = kill(pid, signal_number);
  if (!exiting && signal_number == SIGKILL && !result) {
    exiting = 1; errno = EPERM; return -1;
  }
  return result;
}
static int delayed_exit(idtype_t type, id_t pid, siginfo_t *info, int options) {
  ${fault === 'exit-race-wait' ? 'if (exiting && (options & WNOHANG)) { errno = EIO; return -1; }' : ''}
  int result = waitid(type, pid, info, options);
  if (exiting && (options & WNOHANG) && !result && hidden++ < 3) memset(info, 0, sizeof *info);
  return result;
}
${fault === 'exit-race-interval' ? `static int refused_exit_interval(const struct timespec *value, struct timespec *remaining) {
  if (exiting) { errno = EIO; return -1; }
  return nanosleep(value, remaining);
}
#define nanosleep refused_exit_interval` : ''}
#define kill exiting_termination
#define waitid delayed_exit` : ''}
${fault === 'timebase' ? `static kern_return_t refused_timebase(mach_timebase_info_t value) { (void)value; return KERN_FAILURE; }
#define mach_timebase_info refused_timebase` : ''}
#include ${JSON.stringify(probeSource)}
`);
      const built = spawnSync('/usr/bin/cc', ['-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output]);
      assert.ifError(built.error);
      assert.equal(built.status, 0, built.stderr.toString());
      if (fault === 'exit-race') cpuExitRaceProbe = output;
      else cpuAccountingProbes.push({ fault, output });
    }
  }
  for (const fault of ['no-op', 'readback-error', 'soft-mismatch', 'hard-mismatch']) {
    const input = join(scratch, `limit-readback-${fault}.c`);
    const output = join(scratch, `limit-readback-${fault}-probe`);
    writeFileSync(input, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <sys/resource.h>
#include <unistd.h>
static int reads;
static pid_t reader;
static int checked_getrlimit(int resource, struct rlimit *limit) {
  if (reader != getpid()) { reads = 0; reader = getpid(); }
  int result = getrlimit(resource, limit);
  if (++reads == 2) {
    ${fault === 'readback-error' ? 'errno = EIO; return -1;' : ''}
    ${fault === 'soft-mismatch' ? 'if (!result) limit->rlim_cur--;' : ''}
    ${fault === 'hard-mismatch' ? 'if (!result) limit->rlim_max--;' : ''}
  }
  return result;
}
${fault === 'no-op' ? 'static int ignored_setrlimit(int resource, const struct rlimit *limit) { (void)resource; (void)limit; return 0; }\n#define setrlimit ignored_setrlimit' : ''}
#define getrlimit checked_getrlimit
#include ${JSON.stringify(probeSource)}
`);
    const built = spawnSync('/usr/bin/cc', ['-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output]);
    assert.ifError(built.error);
    assert.equal(built.status, 0, built.stderr.toString());
    limitReadbackProbes.push({ fault, output });
  }
  for (const operation of ['getrlimit', 'setrlimit']) {
    const input = join(scratch, `descriptor-${operation}.c`);
    const output = join(scratch, `descriptor-${operation}-probe`);
    writeFileSync(input, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <sys/resource.h>
static int refused_limit(int resource, ${operation === 'setrlimit' ? 'const ' : ''}struct rlimit *limit) {
  (void)resource; (void)limit; errno = EIO; return -1;
}
#define ${operation} refused_limit
#include ${JSON.stringify(probeSource)}
`);
    const built = spawnSync('/usr/bin/cc', ['-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output]);
    assert.ifError(built.error);
    assert.equal(built.status, 0, built.stderr.toString());
    descriptorFailureProbes.push({ operation, output });
  }
  const brokenInput = join(scratch, 'startup-broken-reader.c');
  brokenStartupProbe = join(scratch, 'startup-broken-reader-probe');
  writeFileSync(brokenInput, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <unistd.h>
static ssize_t broken_reader_write(int fd, const void *bytes, size_t size);
#define write broken_reader_write
#include ${JSON.stringify(probeSource)}
#undef write
static ssize_t broken_reader_write(int fd, const void *bytes, size_t size) {
  if (kill((pid_t)child_pid, SIGKILL)) return -1;
  siginfo_t info;
  int observed;
  do { observed = waitid(P_PID, (id_t)child_pid, &info, WEXITED | WNOWAIT); }
  while (observed < 0 && errno == EINTR);
  if (observed) return -1;
  /* The real pipe write raises SIGPIPE after the sole reader has died. */
  return write(fd, bytes, size);
}
`);
  const brokenBuild = spawnSync('/usr/bin/cc', [
    '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', brokenInput, '-o', brokenStartupProbe,
  ]);
  assert.ifError(brokenBuild.error);
  assert.equal(brokenBuild.status, 0, brokenBuild.stderr.toString());
  for (const operation of ['pipe', 'setpgid']) {
    for (const signal of ['SIGINT', 'SIGTERM']) {
      const input = join(scratch, `startup-${operation}-${signal}.c`);
      const output = join(scratch, `startup-${operation}-${signal}-probe`);
      writeFileSync(input, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <signal.h>
#include <unistd.h>
static int cancel_startup(${operation === 'pipe' ? 'int descriptors[2]' : 'pid_t pid, pid_t group'}) {
  int result = ${operation === 'pipe' ? 'pipe(descriptors)' : 'setpgid(pid, group)'};
  if (!result && kill(getpid(), ${signal})) return -1;
  return result;
}
#define ${operation} cancel_startup
#include ${JSON.stringify(probeSource)}
`);
      const built = spawnSync('/usr/bin/cc', [
        '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output,
      ]);
      assert.ifError(built.error);
      assert.equal(built.status, 0, built.stderr.toString());
      startupSignalProbes.push({ operation, signal, output });
    }
  }
  for (const operation of ['pipe', 'setpgid', 'write']) {
    const input = join(scratch, `startup-${operation}.c`);
    const output = join(scratch, `startup-${operation}-probe`);
    const parameters = {
      pipe: 'int descriptors[2]',
      setpgid: 'pid_t pid, pid_t group',
      write: 'int fd, const void *bytes, size_t size',
    };
    const unused = {
      pipe: '(void)descriptors;',
      setpgid: '(void)pid; (void)group;',
      write: '(void)fd; (void)bytes; (void)size;',
    };
    writeFileSync(input, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <unistd.h>
static ${operation === 'write' ? 'ssize_t' : 'int'} refused_startup(${parameters[operation]}) {
  ${unused[operation]}
  errno = EIO;
  return -1;
}
#define ${operation} refused_startup
#include ${JSON.stringify(probeSource)}
`);
    const built = spawnSync('/usr/bin/cc', [
      '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output,
    ]);
    assert.ifError(built.error);
    assert.equal(built.status, 0, built.stderr.toString());
    startupFailureProbes.push({ operation, output });
  }
  writeFileSync(waitFailureSource, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <sys/wait.h>
static int refused_waitid(idtype_t type, id_t id, siginfo_t *info, int flags) {
  if (waitid(type, id, info, flags)) return -1;
  errno = EIO;
  return -1;
}
#define waitid refused_waitid
#include ${JSON.stringify(probeSource)}
`);
  const injected = spawnSync('/usr/bin/cc', [
    '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', waitFailureSource, '-o', waitFailureProbe,
  ]);
  assert.ifError(injected.error);
  assert.equal(injected.status, 0, injected.stderr.toString());
  const signalSource = join(scratch, 'signal-errno.c');
  signalErrnoProbe = join(scratch, 'signal-errno-probe');
  writeFileSync(signalSource, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <signal.h>
#include <unistd.h>
static pid_t forwarded_pid;
static int forwarded_signal, calls;
static int refused_kill(pid_t pid, int signal_number) {
  forwarded_pid = pid; forwarded_signal = signal_number; calls++;
  errno = ESRCH;
  return -1;
}
#define kill refused_kill
#define main resource_probe_main
#include ${JSON.stringify(probeSource)}
#undef main
int main(void) {
  child_pid = 123; child_group = 1; errno = EINTR;
  forward_signal(SIGTERM);
  if (errno != EINTR || calls != 1 || forwarded_pid != -123 ||
      forwarded_signal != SIGTERM || pending_signal != SIGTERM) return 1;
  child_group = 0; errno = EDOM;
  forward_signal(SIGALRM);
  if (errno != EDOM || calls != 2 || forwarded_pid != 123 ||
      forwarded_signal != SIGKILL || !timed_out || pending_signal != SIGKILL) return 2;
  child_pid = 0; errno = ERANGE;
  forward_signal(SIGINT);
  if (errno != ERANGE || calls != 2 || pending_signal != SIGINT) return 3;
  return 0;
}
`);
  const signalBuild = spawnSync('/usr/bin/cc', [
    '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', signalSource, '-o', signalErrnoProbe,
  ]);
  assert.ifError(signalBuild.error);
  assert.equal(signalBuild.status, 0, signalBuild.stderr.toString());
  const cleanupSource = join(scratch, 'cleanup-failure.c');
  cleanupFailureProbe = join(scratch, 'cleanup-failure-probe');
  writeFileSync(cleanupSource, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <signal.h>
#include <unistd.h>
static int refused_cleanup(pid_t pid, int signal_number) {
  int result = kill(pid, signal_number);
  /* Perform real cleanup before fault injection so the test owns no leaked workers. */
  if (pid < 0 && signal_number == SIGKILL && result == 0) {
    errno = EIO;
    return -1;
  }
  return result;
}
#define kill refused_cleanup
#include ${JSON.stringify(probeSource)}
`);
  const cleanupBuild = spawnSync('/usr/bin/cc', [
    '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', cleanupSource, '-o', cleanupFailureProbe,
  ]);
  assert.ifError(cleanupBuild.error);
  assert.equal(cleanupBuild.status, 0, cleanupBuild.stderr.toString());
  for (const operation of ['fprintf', 'fflush']) {
    const input = join(scratch, `report-${operation}.c`);
    const output = join(scratch, `report-${operation}-probe`);
    writeFileSync(input, `#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <stdio.h>
static int refused_report(${operation === 'fprintf' ? 'FILE *stream, const char *format, ...' : 'FILE *stream'}) {
  (void)stream;
  ${operation === 'fprintf' ? '(void)format;' : ''}
  errno = EIO;
  return ${operation === 'fprintf' ? '-1' : 'EOF'};
}
#define ${operation} refused_report
#include ${JSON.stringify(probeSource)}
`);
    const built = spawnSync('/usr/bin/cc', [
      '-std=c11', '-O2', '-Wall', '-Wextra', '-Werror', input, '-o', output,
    ]);
    assert.ifError(built.error);
    assert.equal(built.status, 0, built.stderr.toString());
    reportFailureProbes.push({ operation, output });
  }
});
after(() => { if (scratch) rmSync(scratch, { recursive: true, force: true }); });

function run(args) {
  const result = spawnSync(probe, args, { env: {}, timeout: 10000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  return result;
}

test('probe refuses failed report writes and flushes after reaping the child', () => {
  for (const { operation, output } of reportFailureProbes) {
    const result = spawnSync(output, [fixture, 'background'], { env: {}, timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 70, operation);
    assert.equal(result.stdout.toString(), 'background\n');
    assert.match(result.stderr.toString(), /native resource probe report publication:/);
    if (operation === 'fprintf') assert.doesNotMatch(result.stderr.toString(), /native-resource \{/);
  }
});

test('probe refuses a real closed report descriptor', () => {
  const result = spawnSync(fixture, ['closed-report', probe, fixture], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 70);
  assert.equal(result.stdout.toString(), 'background\n');
  assert.equal(result.stderr.length, 0);
});

test('startup handshake failures refuse execution and reap waiting children', () => {
  for (const { operation, output } of startupFailureProbes) {
    const result = spawnSync(output, [fixture, 'payload'], { env: {}, timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.signal, null);
    assert.equal(result.status, 70, operation);
    assert.equal(result.stdout.length, 0, operation);
    assert.match(result.stderr.toString(), /native resource probe (startup pipe|parent setpgid|startup publication):/);
    assert.doesNotMatch(result.stderr.toString(), /native-resource \{/);
  }
});

test('startup handshake descriptors do not reach the executed command', () => {
  const result = run([fixture, 'startup-fds']);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stdout.toString(), 'startup-fds\n');
  assert.equal(parseResourceReport(result.stderr).exitCode, 0);
});

test('real startup broken pipe refuses without SIGPIPE termination or command execution', () => {
  const result = spawnSync(brokenStartupProbe, [fixture, 'payload'], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 70);
  assert.equal(result.stdout.length, 0);
  assert.match(result.stderr.toString(), /native resource probe startup publication: Broken pipe/);
  assert.doesNotMatch(result.stderr.toString(), /native-resource \{/);
});

test('startup cancellation before fork and group admission prevents command execution', () => {
  for (const { operation, signal, output } of startupSignalProbes) {
    for (let iteration = 0; iteration < 25; iteration++) {
      const result = spawnSync(output, [fixture, 'payload'], { env: {}, timeout: 3000 });
      assert.ifError(result.error);
      assert.equal(result.signal, null);
      assert.equal(result.status, signal === 'SIGINT' ? 130 : 143,
        `${operation}/${signal}/${iteration}: ${result.stderr}`);
      assert.equal(result.stdout.length, 0);
      const report = parseResourceReport(result.stderr);
      if (report.signal) {
        assert.equal(report.signal, signal === 'SIGINT' ? 2 : 15);
        assert.equal(report.exitCode, 0);
      } else {
        assert.equal(report.exitCode, result.status);
      }
      assert.equal(report.timedOut, false);
    }
  }
});

test('probe captures transient touched memory after it is freed', () => {
  const result = run([fixture, 'memory']);
  assert.equal(result.status, 0);
  assert.ok(parseResourceReport(result.stderr).peakResidentBytes >= 32 * 1024 * 1024);
});

test('probe signal forwarding preserves interrupted errno even when kill fails', () => {
  const result = spawnSync(signalErrnoProbe, [], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 0, result.stderr.toString());
});

test('optional PID channel identifies the measured child without changing diagnostics', async () => {
  const child = spawn(probe, ['--timeout-seconds', '5', '--pid-fd-3', fixture, 'pid'],
    { env: {}, stdio: ['ignore', 'pipe', 'pipe', 'pipe'] });
  let stdout = '', stderr = '', pid = '';
  child.stdout.on('data', bytes => { stdout += bytes; });
  child.stderr.on('data', bytes => { stderr += bytes; });
  child.stdio[3].on('data', bytes => { pid += bytes; });
  const status = await new Promise((resolve, reject) => {
    child.once('error', reject); child.once('close', resolve);
  });
  assert.equal(status, 0);
  assert.match(pid, /^[1-9][0-9]*\n$/);
  assert.equal(pid, stdout);
  assert.notEqual(Number(pid), child.pid);
  assert.equal(parseResourceReport(stderr).exitCode, 0);
});

test('PID channel failure refuses and reaps rather than running unobserved', () => {
  const result = run(['--pid-fd-3', fixture, 'sleep']);
  assert.equal(result.status, 70);
  assert.match(result.stderr.toString(), /native resource probe PID channel inspection:/);
});

test('closed PID reader cannot SIGPIPE the supervisor before child cleanup', () => {
  const start = Date.now();
  const result = spawnSync(fixture, ['broken-pid', probe, fixture], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 70);
  assert.match(result.stderr.toString(), /native resource probe PID channel publication:/);
  assert.ok(Date.now() - start < 2500);
});

test('probe preserves literal arguments/output and measures the child', () => {
  const result = run([fixture, 'literal;not-a-shell']);
  assert.equal(result.status, 0);
  assert.equal(result.stdout.toString(), 'literal;not-a-shell\n');
  const report = parseResourceReport(result.stderr);
  assert.ok(report.elapsedNanoseconds > 0);
  assert.equal(report.exitCode, 0);
  assert.equal(report.signal, 0);
  assert.equal(report.timedOut, false);
});

test('CPU ceilings are child-only, inherited by descendants and preserve lower inherited limits', () => {
  for (const limit of [1, 3, 190]) {
    const result = run(['--fd-limit', '32', '--cpu-seconds', String(limit), fixture, 'cpu-limit', String(limit), String(limit)]);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stdout.toString(), 'CPU limits inherited\n');
    assert.equal(parseResourceReport(result.stderr).timedOut, false);
  }
  const inherited = spawnSync(fixture, ['inherited-cpu', probe, fixture], { env: {}, timeout: 3000 });
  assert.ifError(inherited.error);
  assert.equal(inherited.status, 0, inherited.stderr.toString());
  assert.equal(inherited.stdout.toString(), 'CPU limits inherited\n');
  assert.equal(run([fixture, 'payload']).status, 0);
});

test('CPU admission rejects malformed repeated and misordered options before execution', () => {
  for (const value of ['', '0', '191', '01', '+1', '-1', '1.0', '1x', '999999999999999999999']) {
    const result = run(['--cpu-seconds', value, fixture, 'payload']);
    assert.equal(result.status, 64, value);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.stderr.length, 0);
  }
  for (const options of [['--cpu-seconds'],
    ['--cpu-seconds', '1', '--cpu-seconds', '2'], ['--cpu-seconds', '1', '--fd-limit', '32']]) {
    const result = run([...options, fixture, 'payload']);
    assert.equal(result.status, 64);
    assert.equal(result.stdout.length, 0);
  }
  assert.equal(run(['--cpu-seconds', '1']).status, 64);
});

test('CPU limit inspection and enforcement failures refuse command execution', () => {
  for (const { operation, output } of descriptorFailureProbes) {
    const result = spawnSync(output, ['--cpu-seconds', '1', fixture, 'payload'], { env: {}, timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.status, 70, result.stderr.toString());
    assert.equal(result.stdout.length, 0);
    assert.match(result.stderr.toString(), operation === 'getrlimit' ? /CPU limit inspection:/ : /CPU limit enforcement:/);
  }
});

test('CPU supervision terminates busy children including SIGXCPU-ignoring workers before the wall deadline', () => {
  for (const mode of ['cpu-busy', 'cpu-ignore', 'cpu-tree']) {
    const result = run(['--timeout-seconds', '5', '--cpu-seconds', '1', fixture, mode]);
    let report;
    try {
      report = parseResourceReport(result.stderr);
    } catch (cause) {
      throw new Error(`CPU supervision ${mode}: status=${result.status} signal=${result.signal} stderr=${JSON.stringify(result.stderr.toString())}`, { cause });
    }
    assert.equal(result.status, 128 + report.signal);
    assert.ok(report.signal === constants.signals.SIGKILL || (mode === 'cpu-busy' && report.signal === constants.signals.SIGXCPU), result.stderr.toString());
    assert.equal(report.timedOut, false);
    const cpu = report.userMicroseconds + report.systemMicroseconds;
    assert.ok(cpu >= 900000 && cpu < 2500000, `CPU units/ceiling: ${cpu}`);
    assert.equal(result.stdout.length, 0);
  }
  const idle = run(['--timeout-seconds', '1', '--cpu-seconds', '3', fixture, 'sleep']);
  assert.equal(parseResourceReport(idle.stderr).timedOut, true);
});

test('Darwin CPU termination tolerates delayed exit publication only after the same leader actually exits', { skip: process.platform !== 'darwin' }, () => {
  for (let attempt=0; attempt<3; attempt++) {
    const result=spawnSync(cpuExitRaceProbe,['--timeout-seconds','5','--cpu-seconds','1',fixture,'cpu-ignore'],{env:{},timeout:10000});
    assert.ifError(result.error);assert.equal(result.signal,null);
    const report=parseResourceReport(result.stderr);
    assert.equal(result.status,128+constants.signals.SIGKILL);
    assert.equal(report.signal,constants.signals.SIGKILL);assert.equal(report.timedOut,false);
    assert.equal(result.stdout.length,0);
    const cpu=report.userMicroseconds+report.systemMicroseconds;
    assert.ok(cpu>=900000&&cpu<2500000,`CPU units/ceiling: ${cpu}`);
  }
});

test('Darwin CPU accounting supervision fails closed without publishing a measurement', { skip: process.platform !== 'darwin' }, () => {
  for (const { fault, output } of cpuAccountingProbes) {
    const initial = ['initial-read', 'overflow', 'timebase'].includes(fault);
    const result = spawnSync(output, ['--timeout-seconds', '5', '--cpu-seconds', '1', fixture, initial ? 'payload' : 'cpu-ignore'],
      { env: {}, timeout: 10000 });
    assert.ifError(result.error);
    assert.equal(result.status, 70, `${fault}: ${result.stderr}`);
    assert.equal(result.stdout.length, 0, fault);
    assert.match(result.stderr.toString(), /native resource probe (CPU|waitid)/);
    assert.doesNotMatch(result.stderr.toString(), /native-resource \{/);
    const unconfigured = spawnSync(output, [fixture, 'payload'], { env: {}, timeout: 3000 });
    assert.ifError(unconfigured.error);
    if (!['wait', 'termination'].includes(fault)) assert.equal(unconfigured.status, 0, unconfigured.stderr.toString());
  }
});

test('optional child descriptor limit enforces exhaustion and allows recovery', () => {
  for (const limit of [16, 32, 64, 1024]) {
    const result = run(['--timeout-seconds', '5', '--fd-limit', String(limit), fixture, 'descriptor-limit', String(limit)]);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stdout.toString(), 'descriptor limit enforced; recovered\n');
    assert.equal(parseResourceReport(result.stderr).exitCode, 0);
  }
  assert.equal(run([fixture, 'payload']).status, 0);
});

test('descriptor enforcement never raises a lower inherited soft or hard limit', () => {
  const result = spawnSync(fixture, ['inherited-limit', probe, fixture], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr.toString());
  assert.equal(result.stdout.toString(), 'descriptor limit enforced; recovered\n');
  assert.equal(parseResourceReport(result.stderr).exitCode, 0);
});

test('invalid descriptor limits refuse before executing the command', () => {
  for (const value of ['', '0', '15', '1025', '032', '-1', '1.5', '32x', '9'.repeat(100)]) {
    const result = run(['--fd-limit', value, fixture, 'payload']);
    assert.equal(result.status, 64);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.stderr.length, 0);
  }
});

test('descriptor limit inspection/enforcement failure refuses child execution', () => {
  for (const { operation, output } of descriptorFailureProbes) {
    const result = spawnSync(output, ['--fd-limit', '32', fixture, 'payload'], { env: {}, timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.status, 70);
    assert.equal(result.stdout.length, 0);
    assert.match(result.stderr.toString(), operation === 'getrlimit' ? /descriptor limit inspection:/ : /descriptor limit enforcement:/);
  }
});

test('optional address-space limits enforce Linux allocation refusal and recovery or reject unsupported hosts', () => {
  for (const limit of [64, 128, 4096]) {
    const result = run(['--timeout-seconds', '5', '--fd-limit', '32', '--address-space-mib', String(limit),
      fixture, 'address-space', String(limit)]);
    if (process.platform !== 'linux') {
      assert.equal(result.status, 64);
      assert.equal(result.stdout.length, 0);
      assert.equal(result.stderr.length, 0);
    } else {
      assert.equal(result.status, 0, result.stderr.toString());
      assert.equal(result.stdout.toString(), 'address-space limit enforced; recovered\n');
      assert.equal(parseResourceReport(result.stderr).exitCode, 0);
    }
  }
  assert.equal(run([fixture, 'payload']).status, 0);
});

test('address-space enforcement preserves lower inherited limits on Linux', () => {
  const result = process.platform === 'linux'
    ? spawnSync(fixture, ['inherited-address-space', probe, fixture], { env: {}, timeout: 3000 })
    : run(['--address-space-mib', '64', fixture, 'payload']);
  assert.ifError(result.error);
  assert.equal(result.status, process.platform === 'linux' ? 0 : 64, result.stderr.toString());
  assert.equal(result.stdout.toString(), process.platform === 'linux' ? 'address-space limit enforced; recovered\n' : '');
});

test('invalid address-space options refuse before child execution', () => {
  for (const value of ['', '0', '63', '4097', '064', '-1', '+64', '64.0', '64x', '9'.repeat(100)]) {
    const result = run(['--address-space-mib', value, fixture, 'payload']);
    assert.equal(result.status, 64);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.stderr.length, 0);
  }
  for (const options of [['--address-space-mib'], ['--address-space-mib', '64', '--address-space-mib', '128'],
    ['--address-space-mib', '64', '--fd-limit', '32']]) {
    assert.equal(run([...options, fixture, 'payload']).status, 64);
  }
});

test('address-space inspection and enforcement errors refuse child execution', () => {
  for (const { operation, output } of descriptorFailureProbes) {
    const result = spawnSync(output, ['--address-space-mib', '64', fixture, 'payload'], { env: {}, timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.status, process.platform === 'linux' ? 70 : 64);
    if (process.platform === 'linux') assert.match(result.stderr.toString(),
      operation === 'getrlimit' ? /address-space limit inspection:/ : /address-space limit enforcement:/);
    else assert.equal(result.stderr.length, 0);
  }
});

test('resource limit readback refuses no-op setters errors and either mismatched limit before exec', () => {
  for (const option of ['--fd-limit', '--address-space-mib', '--cpu-seconds']) {
    for (const { fault, output } of limitReadbackProbes) {
      const result = spawnSync(output, [option, option === '--fd-limit' ? '16' : option === '--cpu-seconds' ? '1' : '64', fixture, 'payload'],
        { env: {}, timeout: 3000 });
      assert.ifError(result.error);
      assert.equal(result.signal, null);
      assert.equal(result.stdout.length, 0);
      if (option === '--address-space-mib' && process.platform !== 'linux') {
        assert.equal(result.status, 64);
        assert.equal(result.stderr.length, 0);
      } else {
        assert.equal(result.status, 70, `${option}: ${fault}`);
        assert.match(result.stderr.toString(), fault === 'readback-error' ? /limit readback:/ : /limit readback mismatch/);
      }
    }
  }
});

test('unconfigured probe launches do not inspect enforce or read back resource limits', () => {
  for (const { output } of [...descriptorFailureProbes, ...limitReadbackProbes]) {
    const result = spawnSync(output, [fixture, 'payload'], { env: {}, timeout: 3000 });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr.toString());
    assert.equal(result.stdout.toString(), 'payload\n');
    assert.equal(parseResourceReport(result.stderr).exitCode, 0);
  }
});

test('probe preserves child failure and signal status', () => {
  const failure = run([fixture, 'fail']);
  assert.equal(failure.status, 7);
  assert.equal(parseResourceReport(failure.stderr).exitCode, 7);
  const signaled = run([fixture, 'signal']);
  const report = parseResourceReport(signaled.stderr);
  assert.equal(signaled.status, 128 + report.signal);
  assert.ok(report.signal > 0);
  const pipeSignal = run([fixture, 'pipe-signal']);
  assert.equal(pipeSignal.status, 141);
  assert.equal(parseResourceReport(pipeSignal.stderr).signal, 13);
  assert.equal(report.exitCode, 0);
  assert.equal(report.timedOut, false);
});

test('probe deadline kills and reaps a sleeping child', () => {
  const result = run(['--timeout-seconds', '1', fixture, 'sleep']);
  const report = parseResourceReport(result.stderr);
  assert.equal(result.status, 137);
  assert.equal(report.signal, 9);
  assert.equal(report.timedOut, true);
  assert.ok(report.elapsedNanoseconds >= 900000000);
  assert.ok(report.elapsedNanoseconds < 5000000000);
});

test('probe cleans background descendants before their inherited pipes can outlive a completed leader', () => {
  const start = Date.now();
  const result = run([fixture, 'background']);
  assert.equal(result.status, 0);
  assert.equal(result.stdout.toString(), 'background\n');
  assert.equal(parseResourceReport(result.stderr).timedOut, false);
  assert.ok(Date.now() - start < 3000);
});

test('probe repeatedly reaps fast leaders and background descendants', () => {
  for (let iteration = 0; iteration < 1000; iteration++) {
    const mode = iteration % 2 ? 'background' : 'payload';
    const result = run([fixture, mode]);
    assert.equal(result.status, 0, `iteration ${iteration}: ${result.stderr}`);
    assert.equal(result.stdout.toString(), `${mode}\n`);
    assert.equal(parseResourceReport(result.stderr).timedOut, false);
  }
});

test('probe wait-observation failure cleans children without reporting a measurement', () => {
  const start = Date.now();
  const result = spawnSync(waitFailureProbe, [fixture, 'background'], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 70, result.stderr.toString());
  assert.equal(result.stdout.toString(), 'background\n');
  assert.match(result.stderr.toString(), /native resource probe waitid:/);
  assert.doesNotMatch(result.stderr.toString(), /native-resource \{/);
  assert.ok(Date.now() - start < 2500);
});

test('probe refuses a measurement when process-group cleanup reports failure', () => {
  const result = spawnSync(cleanupFailureProbe, [fixture, 'background'], { env: {}, timeout: 3000 });
  assert.ifError(result.error);
  assert.equal(result.signal, null);
  assert.equal(result.status, 70, result.stderr.toString());
  assert.equal(result.stdout.toString(), 'background\n');
  assert.match(result.stderr.toString(), /native resource probe process-group cleanup:/);
  assert.doesNotMatch(result.stderr.toString(), /native-resource \{/);
});

test('probe deadline kills the entire process group, including a TERM-ignoring worker', () => {
  const start = Date.now();
  const result = run(['--timeout-seconds', '1', fixture, 'tree']);
  assert.equal(result.status, 137);
  assert.equal(result.stdout.toString(), 'tree\n');
  assert.equal(parseResourceReport(result.stderr).timedOut, true);
  assert.ok(Date.now() - start < 3000);
});

test('probe forwards termination and cleans TERM-ignoring descendants after leader exit', async () => {
  const start = Date.now();
  const child = spawn(probe, [fixture, 'tree'], { env: {} });
  let stderr = '';
  child.stderr.on('data', chunk => { stderr += chunk; });
  const completion = new Promise((resolve, reject) => {
    child.on('error', reject);
    child.on('close', (code, signal) => resolve({ code, signal }));
  });
  child.stdout.once('data', () => { child.kill('SIGTERM'); });
  const result = await completion;
  assert.equal(result.signal, null);
  const report = parseResourceReport(Buffer.from(stderr));
  assert.equal(result.code, 128 + report.signal);
  assert.ok(report.signal > 0);
  assert.equal(report.timedOut, false);
  assert.ok(Date.now() - start < 3000);
});

test('probe rejects malformed arguments before launching a child', () => {
  for (const args of [[], ['relative-command'], ...['0', '191', '-1', '', 'abc', '999999999999999999'].map(
    timeout => ['--timeout-seconds', timeout, fixture]), ['--timeout-seconds', '1']]) {
    const result = run(args);
    assert.equal(result.status, 64);
    assert.equal(result.stdout.length, 0);
    assert.equal(result.stderr.length, 0);
  }
});

test('resource decoding rejects missing, malformed and contaminated evidence', () => {
  const valid = { elapsedNanoseconds: 1, userMicroseconds: 0, systemMicroseconds: 0,
    peakResidentBytes: 1024, exitCode: 0, signal: 0, timedOut: false };
  const encode = value => Buffer.from(`native-resource ${JSON.stringify(value)}\n`);
  assert.deepEqual(parseResourceReport(encode(valid)), valid);
  for (const input of [Buffer.from(''), Buffer.from('native-resource invalid\n'),
    Buffer.concat([Buffer.from('native diagnostic\n'), encode(valid)]),
    Buffer.concat([encode(valid), encode(valid)]),
    encode({ ...valid, peakResidentBytes: 0 }), encode({ ...valid, signal: -1 }),
    encode({ ...valid, elapsedNanoseconds: 1.5 }), encode({ ...valid, timedOut: 'false' }),
    encode({ ...valid, extra: 1 })]) {
    assert.throws(() => parseResourceReport(input));
  }
});
