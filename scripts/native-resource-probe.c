#ifndef _DEFAULT_SOURCE
#define _DEFAULT_SOURCE
#endif
#ifndef _DARWIN_C_SOURCE
#define _DARWIN_C_SOURCE
#endif
#ifndef _POSIX_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#endif
#if !defined(__APPLE__) && !defined(__linux__)
#error Native resource measurement supports macOS and Linux only
#endif
#include <errno.h>
#include <fcntl.h>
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
#if defined(__APPLE__)
#include <libproc.h>
#include <mach/mach_time.h>
#endif

static volatile sig_atomic_t child_pid;
static volatile sig_atomic_t child_group;
static volatile sig_atomic_t timed_out;
static volatile sig_atomic_t pending_signal;

static void forward_signal(int signal_number) {
    int saved_errno = errno;
    if (signal_number == SIGALRM) timed_out = 1;
    pending_signal = signal_number == SIGALRM ? SIGKILL : signal_number;
    if (child_pid > 0) kill(child_group ? -(pid_t)child_pid : (pid_t)child_pid, pending_signal);
    errno = saved_errno;
}

static uint64_t nanoseconds(struct timespec value) {
    return (uint64_t)value.tv_sec * UINT64_C(1000000000) + (uint64_t)value.tv_nsec;
}

static uint64_t microseconds(struct timeval value) {
    return (uint64_t)value.tv_sec * UINT64_C(1000000) + (uint64_t)value.tv_usec;
}

#if defined(__APPLE__)
static mach_timebase_info_data_t cpu_timebase;
static int child_cpu_nanoseconds(pid_t child, uint64_t *total) {
    struct rusage_info_v0 usage;
    if (proc_pid_rusage(child, RUSAGE_INFO_V0, (rusage_info_t *)&usage)) return -1;
    if (UINT64_MAX - usage.ri_user_time < usage.ri_system_time) {
        errno = EOVERFLOW;
        return -1;
    }
    /* Darwin exposes task CPU counters in Mach absolute-time units. */
    __uint128_t converted = (__uint128_t)(usage.ri_user_time + usage.ri_system_time) *
        cpu_timebase.numer / cpu_timebase.denom;
    if (converted > UINT64_MAX) { errno = EOVERFLOW; return -1; }
    *total = (uint64_t)converted;
    return 0;
}
#endif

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
    unsigned descriptor_limit = 0;
    if (argc > command && !strcmp(argv[command], "--fd-limit")) {
        if (argc <= command + 2 || argv[command + 1][0] < '1' || argv[command + 1][0] > '9') return 64;
        for (const char *p = argv[command + 1]; *p; ++p) {
            if (*p < '0' || *p > '9' || descriptor_limit > 1024) return 64;
            descriptor_limit = descriptor_limit * 10 + (unsigned)(*p - '0');
        }
        if (descriptor_limit < 16 || descriptor_limit > 1024) return 64;
        command += 2;
    }
    unsigned address_space_mib = 0;
    if (argc > command && !strcmp(argv[command], "--address-space-mib")) {
#if !defined(__linux__)
        return 64;
#else
        if (argc <= command + 2 || argv[command + 1][0] < '1' || argv[command + 1][0] > '9') return 64;
        for (const char *p = argv[command + 1]; *p; ++p) {
            if (*p < '0' || *p > '9' || address_space_mib > 4096) return 64;
            address_space_mib = address_space_mib * 10 + (unsigned)(*p - '0');
        }
        if (address_space_mib < 64 || address_space_mib > 4096) return 64;
        command += 2;
#endif
    }
    unsigned cpu_seconds = 0;
    if (argc > command && !strcmp(argv[command], "--cpu-seconds")) {
        if (argc <= command + 2 || argv[command + 1][0] < '1' || argv[command + 1][0] > '9') return 64;
        for (const char *p = argv[command + 1]; *p; ++p) {
            if (*p < '0' || *p > '9' || cpu_seconds > 190) return 64;
            cpu_seconds = cpu_seconds * 10 + (unsigned)(*p - '0');
        }
        if (!cpu_seconds || cpu_seconds > 190) return 64;
        command += 2;
    }
    int report_pid = argc > command && !strcmp(argv[command], "--pid-fd-3");
    if (report_pid) command++;
    if (argc <= command || argv[command][0] != '/') return 64;
    if (report_pid) {
        int flags = fcntl(3, F_GETFL);
        if (flags < 0) {
            perror("native resource probe PID channel inspection");
            return 70;
        }
        if ((flags & O_ACCMODE) == O_RDONLY) {
            fputs("native resource probe PID channel requires a writable descriptor\n", stderr);
            return 70;
        }
    }
#if defined(__APPLE__)
    uint64_t cpu_ceiling = (uint64_t)cpu_seconds * UINT64_C(1000000000);
    if (cpu_seconds) {
        if (mach_timebase_info(&cpu_timebase) != KERN_SUCCESS || !cpu_timebase.numer || !cpu_timebase.denom) {
            fputs("native resource probe CPU timebase inspection failed\n", stderr);
            return 70;
        }
        struct rlimit inherited;
        if (getrlimit(RLIMIT_CPU, &inherited)) {
            perror("native resource probe CPU limit inspection");
            return 70;
        }
        if (inherited.rlim_cur < (rlim_t)cpu_seconds)
            cpu_ceiling = (uint64_t)inherited.rlim_cur * UINT64_C(1000000000);
    }
#endif
    struct sigaction action = {0};
    action.sa_handler = forward_signal;
    sigemptyset(&action.sa_mask);
    if (sigaction(SIGALRM, &action, NULL) || sigaction(SIGINT, &action, NULL) ||
        sigaction(SIGTERM, &action, NULL)) {
        perror("native resource probe supervisor signal setup");
        return 70;
    }
    {
        struct sigaction ignored = {0};
        ignored.sa_handler = SIG_IGN;
        sigemptyset(&ignored.sa_mask);
        if (sigaction(SIGPIPE, &ignored, NULL)) {
            perror("native resource probe publication signal setup");
            return 70;
        }
    }
    struct timespec start, end;
    if (clock_gettime(CLOCK_MONOTONIC, &start)) {
        perror("native resource probe start clock");
        return 70;
    }
    int startup[2];
    if (pipe(startup)) {
        perror("native resource probe startup pipe");
        return 70;
    }
    pid_t child = fork();
    if (child < 0) {
        perror("native resource probe fork");
        close(startup[0]);
        close(startup[1]);
        return 70;
    }
    if (!child) {
        if (report_pid) close(3);
        close(startup[1]);
        char ready;
        ssize_t received;
        do { received = read(startup[0], &ready, 1); } while (received < 0 && errno == EINTR);
        close(startup[0]);
        if (received != 1 || ready != 'r') {
            fputs("native resource probe child startup admission failed\n", stderr);
            _exit(70);
        }
        action.sa_handler = SIG_DFL;
        if (sigaction(SIGALRM, &action, NULL) || sigaction(SIGINT, &action, NULL) ||
            sigaction(SIGTERM, &action, NULL)) {
            perror("native resource probe child signal setup");
            _exit(70);
        }
        if (sigaction(SIGPIPE, &action, NULL)) {
            perror("native resource probe child PID signal setup");
            _exit(70);
        }
        if (pending_signal) _exit(128 + pending_signal);
        if (descriptor_limit) {
            struct rlimit descriptors;
            if (getrlimit(RLIMIT_NOFILE, &descriptors)) {
                perror("native resource probe descriptor limit inspection");
                _exit(70);
            }
            /* Never raise either inherited limit; constrain the child and its descendants. */
            if (descriptors.rlim_cur > (rlim_t)descriptor_limit) descriptors.rlim_cur = descriptor_limit;
            if (descriptors.rlim_max > (rlim_t)descriptor_limit) descriptors.rlim_max = descriptor_limit;
            if (setrlimit(RLIMIT_NOFILE, &descriptors)) {
                perror("native resource probe descriptor limit enforcement");
                _exit(70);
            }
            struct rlimit observed;
            if (getrlimit(RLIMIT_NOFILE, &observed)) {
                perror("native resource probe descriptor limit readback");
                _exit(70);
            }
            if (observed.rlim_cur != descriptors.rlim_cur || observed.rlim_max != descriptors.rlim_max) {
                fputs("native resource probe descriptor limit readback mismatch\n", stderr);
                _exit(70);
            }
        }
#if defined(__linux__)
        if (address_space_mib) {
            struct rlimit address_space;
            rlim_t ceiling = (rlim_t)((uint64_t)address_space_mib * UINT64_C(1048576));
            if (getrlimit(RLIMIT_AS, &address_space)) {
                perror("native resource probe address-space limit inspection");
                _exit(70);
            }
            if (address_space.rlim_cur > ceiling) address_space.rlim_cur = ceiling;
            if (address_space.rlim_max > ceiling) address_space.rlim_max = ceiling;
            if (setrlimit(RLIMIT_AS, &address_space)) {
                perror("native resource probe address-space limit enforcement");
                _exit(70);
            }
            struct rlimit observed;
            if (getrlimit(RLIMIT_AS, &observed)) {
                perror("native resource probe address-space limit readback");
                _exit(70);
            }
            if (observed.rlim_cur != address_space.rlim_cur || observed.rlim_max != address_space.rlim_max) {
                fputs("native resource probe address-space limit readback mismatch\n", stderr);
                _exit(70);
            }
        }
#else
        (void)address_space_mib;
#endif
        if (cpu_seconds) {
            struct rlimit cpu;
            if (getrlimit(RLIMIT_CPU, &cpu)) {
                perror("native resource probe CPU limit inspection");
                _exit(70);
            }
            if (cpu.rlim_cur > (rlim_t)cpu_seconds) cpu.rlim_cur = cpu_seconds;
            if (cpu.rlim_max > (rlim_t)cpu_seconds) cpu.rlim_max = cpu_seconds;
            if (setrlimit(RLIMIT_CPU, &cpu)) {
                perror("native resource probe CPU limit enforcement");
                _exit(70);
            }
            struct rlimit observed;
            if (getrlimit(RLIMIT_CPU, &observed)) {
                perror("native resource probe CPU limit readback");
                _exit(70);
            }
            if (observed.rlim_cur != cpu.rlim_cur || observed.rlim_max != cpu.rlim_max) {
                fputs("native resource probe CPU limit readback mismatch\n", stderr);
                _exit(70);
            }
        }
        execv(argv[command], argv + command);
        perror("native resource probe exec");
        _exit(127);
    }
    close(startup[0]);
    child_pid = (sig_atomic_t)child;
    /* The child cannot exec or exit normally until the parent owns its group. */
    if (setpgid(child, child)) {
        perror("native resource probe parent setpgid");
        close(startup[1]);
        kill(child, SIGKILL);
        while (waitpid(child, NULL, 0) < 0 && errno == EINTR) {}
        return 70;
    }
    child_group = 1;
#if defined(__APPLE__)
    uint64_t previous_cpu = 0;
    if (cpu_seconds && child_cpu_nanoseconds(child, &previous_cpu)) {
        perror("native resource probe CPU accounting inspection");
        close(startup[1]);
        kill(-child, SIGKILL);
        while (waitpid(child, NULL, 0) < 0 && errno == EINTR) {}
        return 70;
    }
#endif
    if (pending_signal) kill(-child, pending_signal);
    alarm(timeout);
    ssize_t admitted;
    do { admitted = write(startup[1], "r", 1); } while (admitted < 0 && errno == EINTR);
    int admission_errno = errno;
    close(startup[1]);
    if (admitted != 1) {
        errno = admission_errno;
        perror("native resource probe startup publication");
        kill(-child, SIGKILL);
        while (waitpid(child, NULL, 0) < 0 && errno == EINTR) {}
        return 70;
    }
    if (report_pid) {
        if (dprintf(3, "%ld\n", (long)child) < 0) {
            perror("native resource probe PID channel publication");
            kill(-child, SIGKILL);
            while (waitpid(child, NULL, 0) < 0 && errno == EINTR) {}
            return 70;
        }
        close(3);
    }
    /* Keep the leader waitable until group cleanup: its PID must not be reused. */
    siginfo_t info;
    int observed;
    int cpu_failed = 0;
#if defined(__APPLE__)
    if (cpu_seconds) {
        /* Observe only our unreaped leader; this is not a tree-wide CPU budget. */
        for (;;) {
            memset(&info, 0, sizeof info);
            observed = waitid(P_PID, (id_t)child, &info, WEXITED | WNOWAIT | WNOHANG);
            if (observed && errno == EINTR) continue;
            if (observed) { cpu_failed = 1; break; }
            if (info.si_pid == child) break;
            uint64_t used;
            int accounting = child_cpu_nanoseconds(child, &used);
            if (accounting || used < previous_cpu) {
                int failure = accounting ? errno : EIO;
                memset(&info, 0, sizeof info);
                do { observed = waitid(P_PID, (id_t)child, &info, WEXITED | WNOWAIT | WNOHANG); }
                while (observed && errno == EINTR);
                if (!observed && info.si_pid == child) break;
                errno = failure;
                perror("native resource probe CPU accounting observation");
                cpu_failed = 1;
                break;
            }
            previous_cpu = used;
            if (used >= cpu_ceiling) {
                if (kill(-child, SIGKILL) && errno != ESRCH) {
                    int failure = errno;
                    memset(&info, 0, sizeof info);
                    do { observed = waitid(P_PID, (id_t)child, &info, WEXITED | WNOWAIT | WNOHANG); }
                    while (observed && errno == EINTR);
                    /* Darwin can deny signals during exit before waitid publishes
                       the zombie. Keep the leader unreaped and require its actual
                       exit; EPERM alone is never successful CPU enforcement. */
                    if (failure == EPERM) {
                        for (unsigned attempt = 0; attempt < 10 && !observed && info.si_pid != child; ++attempt) {
                            struct timespec grace = {0, 10000000};
                            if (nanosleep(&grace, NULL) && errno != EINTR) { observed = -1; break; }
                            memset(&info, 0, sizeof info);
                            do { observed = waitid(P_PID, (id_t)child, &info, WEXITED | WNOWAIT | WNOHANG); }
                            while (observed && errno == EINTR);
                        }
                    }
                    if (!observed && info.si_pid == child) break;
                    errno = failure;
                    perror("native resource probe CPU termination");
                    cpu_failed = 1;
                }
                break;
            }
            struct timespec interval = {0, 10000000};
            if (nanosleep(&interval, NULL) && errno != EINTR) {
                perror("native resource probe CPU accounting interval");
                cpu_failed = 1;
                break;
            }
        }
    }
#endif
    if (!cpu_failed) {
        do { observed = waitid(P_PID, (id_t)child, &info, WEXITED | WNOWAIT); }
        while (observed < 0 && errno == EINTR);
    }
    if (observed) perror("native resource probe waitid");
    int cleanup_failed = kill(-child, SIGKILL) < 0 && errno != ESRCH;
#if defined(__APPLE__)
    /* Darwin reports EPERM for zombie-only groups retained for wait4 accounting. */
    if (cleanup_failed && errno == EPERM) cleanup_failed = 0;
#endif
    if (cleanup_failed) perror("native resource probe process-group cleanup");
    alarm(0);
    child_pid = 0;
    child_group = 0;
    int status;
    struct rusage usage;
    pid_t waited;
    do { waited = wait4(child, &status, 0, &usage); } while (waited < 0 && errno == EINTR);
    if (waited != child) perror("native resource probe wait4");
    if (cpu_failed || observed || waited != child || cleanup_failed) return 70;
    if (clock_gettime(CLOCK_MONOTONIC, &end)) {
        perror("native resource probe end clock");
        return 70;
    }
    uint64_t resident = (uint64_t)usage.ru_maxrss;
#if !defined(__APPLE__)
    resident *= UINT64_C(1024);
#endif
    int exit_code = WIFEXITED(status) ? WEXITSTATUS(status) : 0;
    int signal_number = WIFSIGNALED(status) ? WTERMSIG(status) : 0;
    int reported = fprintf(stderr, "native-resource {\"elapsedNanoseconds\":%" PRIu64
        ",\"userMicroseconds\":%" PRIu64 ",\"systemMicroseconds\":%" PRIu64
        ",\"peakResidentBytes\":%" PRIu64 ",\"exitCode\":%d,\"signal\":%d,\"timedOut\":%s}\n",
        nanoseconds(end) - nanoseconds(start), microseconds(usage.ru_utime),
        microseconds(usage.ru_stime), resident, exit_code, signal_number,
        timed_out ? "true" : "false");
    if (reported < 0 || fflush(stderr) == EOF) {
        perror("native resource probe report publication");
        return 70;
    }
    return signal_number ? 128 + signal_number : exit_code;
}
