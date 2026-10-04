#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#if !defined(__APPLE__) && !defined(__linux__)
#error Native resource measurement supports macOS and Linux only
#endif
#include <errno.h>
#include <inttypes.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static volatile sig_atomic_t child_pid;
static volatile sig_atomic_t timed_out;
static volatile sig_atomic_t pending_signal;

static void forward_signal(int signal_number) {
    if (signal_number == SIGALRM) timed_out = 1;
    pending_signal = signal_number == SIGALRM ? SIGKILL : signal_number;
    if (child_pid > 0) kill((pid_t)child_pid, pending_signal);
}

static uint64_t nanoseconds(struct timespec value) {
    return (uint64_t)value.tv_sec * UINT64_C(1000000000) + (uint64_t)value.tv_nsec;
}

static uint64_t microseconds(struct timeval value) {
    return (uint64_t)value.tv_sec * UINT64_C(1000000) + (uint64_t)value.tv_usec;
}

int main(int argc, char **argv) {
    unsigned timeout = 190;
    int command = 1;
    if (argc > 1 && !strcmp(argv[1], "--timeout-seconds")) {
        if (argc < 4) return 64;
        timeout = 0;
        for (const char *p = argv[2]; *p; ++p) {
            if (*p < '0' || *p > '9' || timeout > 190) return 64;
            timeout = timeout * 10 + (unsigned)(*p - '0');
        }
        if (!timeout || timeout > 190) return 64;
        command = 3;
    }
    if (argc <= command || argv[command][0] != '/') return 64;
    struct sigaction action = {0};
    action.sa_handler = forward_signal;
    sigemptyset(&action.sa_mask);
    if (sigaction(SIGALRM, &action, NULL) || sigaction(SIGINT, &action, NULL) ||
        sigaction(SIGTERM, &action, NULL)) return 70;
    struct timespec start, end;
    if (clock_gettime(CLOCK_MONOTONIC, &start)) return 70;
    pid_t child = fork();
    if (child < 0) return 70;
    if (!child) {
        action.sa_handler = SIG_DFL;
        if (sigaction(SIGALRM, &action, NULL) || sigaction(SIGINT, &action, NULL) ||
            sigaction(SIGTERM, &action, NULL)) _exit(70);
        if (pending_signal) _exit(128 + pending_signal);
        execv(argv[command], argv + command);
        perror("native resource probe exec");
        _exit(127);
    }
    child_pid = (sig_atomic_t)child;
    if (pending_signal) kill(child, pending_signal);
    alarm(timeout);
    int status;
    struct rusage usage;
    pid_t waited;
    do { waited = wait4(child, &status, 0, &usage); } while (waited < 0 && errno == EINTR);
    alarm(0);
    child_pid = 0;
    if (waited != child || clock_gettime(CLOCK_MONOTONIC, &end)) return 70;
    uint64_t resident = (uint64_t)usage.ru_maxrss;
#if !defined(__APPLE__)
    resident *= UINT64_C(1024);
#endif
    int exit_code = WIFEXITED(status) ? WEXITSTATUS(status) : 0;
    int signal_number = WIFSIGNALED(status) ? WTERMSIG(status) : 0;
    fprintf(stderr, "native-resource {\"elapsedNanoseconds\":%" PRIu64
        ",\"userMicroseconds\":%" PRIu64 ",\"systemMicroseconds\":%" PRIu64
        ",\"peakResidentBytes\":%" PRIu64 ",\"exitCode\":%d,\"signal\":%d,\"timedOut\":%s}\n",
        nanoseconds(end) - nanoseconds(start), microseconds(usage.ru_utime),
        microseconds(usage.ru_stime), resident, exit_code, signal_number,
        timed_out ? "true" : "false");
    return signal_number ? 128 + signal_number : exit_code;
}
