#define _POSIX_C_SOURCE 200809L
#include <signal.h>
#include <unistd.h>

/* A trusted caller chooses the executable. No image selection policy lives here. */
int main(int argc, char **argv) {
    if (argc < 2 || argv[1][0] != '/') return 64;
    const int signals[] = {SIGHUP, SIGINT, SIGQUIT, SIGTERM};
    struct sigaction action = {0};
    action.sa_handler = SIG_DFL;
    if (sigemptyset(&action.sa_mask)) return 70;
    sigset_t unblocked;
    if (sigemptyset(&unblocked)) return 70;
    for (unsigned i = 0; i < sizeof signals / sizeof signals[0]; i++) {
        if (sigaction(signals[i], &action, 0) || sigaddset(&unblocked, signals[i])) return 70;
    }
    if (sigprocmask(SIG_UNBLOCK, &unblocked, 0)) return 70;
    execv(argv[1], argv + 1);
    return 127;
}
