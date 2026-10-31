#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

/* Kernel adapter only: the caller supplies one held parent directory as fd 3.
   No path traversal, replacement, recursive cleanup or compiler policy lives here. */
static int leaf(const char *name) {
    size_t n = strlen(name);
    return n && n <= 255 && strcmp(name, ".") && strcmp(name, "..") && !strchr(name, '/');
}

int main(int argc, char **argv) {
    if (argc < 3 || !leaf(argv[2])) return 64;
    umask(077);
    struct stat parent;
    if (fstat(3, &parent) || !S_ISDIR(parent.st_mode) || (parent.st_mode & 07777) != 0700) return 70;
    if (!strcmp(argv[1], "mkdir")) {
        if (argc != 3) return 64;
        if (mkdirat(3, argv[2], 0700)) return 70;
        int fd = openat(3, argv[2], O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
        if (fd < 0) return 70;
        struct stat created;
        int failed = fchmod(fd, 0700) || fstat(fd, &created) || !S_ISDIR(created.st_mode) || fsync(fd) || fsync(3);
        if (close(fd)) failed = 1;
        if (failed) return 70;
        return printf("directory %ju:%ju\n", (uintmax_t)created.st_dev, (uintmax_t)created.st_ino) < 0 || fflush(stdout) ? 70 : 0;
    }
    if (strcmp(argv[1], "write") || argc != 5) return 64;
    mode_t mode;
    if (!strcmp(argv[3], "file")) mode = 0600;
    else if (!strcmp(argv[3], "executable")) mode = 0755;
    else return 64;
    const char *text = argv[4];
    if (!*text || (*text == '0' && text[1])) return 64;
    size_t length = 0;
    for (const char *p = text; *p; p++) {
        if (*p < '0' || *p > '9' || length > 838860) return 64;
        length = length * 10 + (size_t)(*p - '0');
    }
    if (!length || length > 8388608) return 64;
    int fd = openat(3, argv[2], O_WRONLY | O_CREAT | O_EXCL | O_NOFOLLOW | O_CLOEXEC, 0600);
    if (fd < 0) return 70;
    unsigned char buffer[8192];
    size_t remaining = length;
    int failed = 0;
    while (remaining && !failed) {
        size_t count = remaining < sizeof buffer ? remaining : sizeof buffer;
        ssize_t got = read(0, buffer, count);
        if (got < 0 && errno == EINTR) continue;
        if (got <= 0) { failed = 1; break; }
        size_t offset = 0;
        while (offset < (size_t)got) {
            ssize_t written = write(fd, buffer + offset, (size_t)got - offset);
            if (written < 0 && errno == EINTR) continue;
            if (written <= 0) { failed = 1; break; }
            offset += (size_t)written;
        }
        remaining -= (size_t)got;
    }
    unsigned char extra;
    ssize_t end;
    do { end = read(0, &extra, 1); } while (end < 0 && errno == EINTR);
    if (end != 0 || remaining) failed = 1;
    if (!failed && (fchmod(fd, mode) || fsync(fd))) failed = 1;
    struct stat committed;
    if (fstat(fd, &committed)) failed = 1;
    if (close(fd)) failed = 1;
    if (failed || fsync(3)) return 70;
    return printf("file %ju:%ju\n", (uintmax_t)committed.st_dev, (uintmax_t)committed.st_ino) < 0 || fflush(stdout) ? 70 : 0;
}
