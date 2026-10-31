#define _DEFAULT_SOURCE
#define _DARWIN_C_SOURCE
#define _POSIX_C_SOURCE 200809L
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

/* Metadata transport only. Image layout and permission policy live in .oox. */
typedef struct { char path[1024]; struct stat st; } Entry;
static Entry entries[64];
static size_t count;
static int stable(const struct stat *a, const struct stat *b) {
    if (a->st_dev != b->st_dev || a->st_ino != b->st_ino || a->st_mode != b->st_mode ||
        a->st_nlink != b->st_nlink || a->st_size != b->st_size || a->st_uid != b->st_uid || a->st_gid != b->st_gid) return 0;
#ifdef __APPLE__
    return a->st_mtimespec.tv_sec == b->st_mtimespec.tv_sec && a->st_mtimespec.tv_nsec == b->st_mtimespec.tv_nsec &&
        a->st_ctimespec.tv_sec == b->st_ctimespec.tv_sec && a->st_ctimespec.tv_nsec == b->st_ctimespec.tv_nsec;
#else
    return a->st_mtim.tv_sec == b->st_mtim.tv_sec && a->st_mtim.tv_nsec == b->st_mtim.tv_nsec &&
        a->st_ctim.tv_sec == b->st_ctim.tv_sec && a->st_ctim.tv_nsec == b->st_ctim.tv_nsec;
#endif
}
static int capture(int fd, const char *path, unsigned depth) {
    if (depth > 8 || count == 64) return 0;
    struct stat before, after;
    if (fstat(fd, &before) || !S_ISDIR(before.st_mode)) return 0;
    Entry *root = &entries[count++];
    strcpy(root->path, path); root->st = before;
    int copy = dup(fd);
    if (copy < 0) return 0;
    DIR *directory = fdopendir(copy);
    if (!directory) { close(copy); return 0; }
    int ok = 1;
    struct dirent *item;
    for (;;) {
        errno = 0;
        item = readdir(directory);
        if (!item) { if (errno) ok = 0; break; }
        if (!strcmp(item->d_name, ".") || !strcmp(item->d_name, "..")) continue;
        if (count == 64) { ok = 0; break; }
        char child[1024];
        int length = snprintf(child, sizeof child, "%s%s%s", path, *path ? "/" : "", item->d_name);
        struct stat st;
        if (length < 0 || length >= (int)sizeof child || fstatat(fd, item->d_name, &st, AT_SYMLINK_NOFOLLOW)) { ok = 0; break; }
        if (S_ISDIR(st.st_mode)) {
            int nested = openat(fd, item->d_name, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
            if (nested < 0) { ok = 0; break; }
            struct stat admitted;
            ok = !fstat(nested, &admitted) && stable(&st, &admitted) && capture(nested, child, depth + 1);
            if (close(nested)) ok = 0;
            if (!ok) break;
        } else {
            Entry *entry = &entries[count++]; strcpy(entry->path, child); entry->st = st;
        }
    }
    if (closedir(directory)) ok = 0;
    return ok && !fstat(fd, &after) && stable(&before, &after);
}
static int compare(const void *a, const void *b) { return strcmp(((const Entry *)a)->path, ((const Entry *)b)->path); }
static void quoted(const char *text) {
    putchar('"');
    for (const unsigned char *p = (const unsigned char *)text; *p; p++) {
        if (*p == '"' || *p == '\\') { putchar('\\'); putchar(*p); }
        else if (*p < 32) printf("\\u%04x", *p);
        else putchar(*p);
    }
    putchar('"');
}
int main(int argc, char **argv) {
    if (argc != 2 || !*argv[1]) return 64;
    alarm(30);
    int fd = open(argv[1], O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
    if (fd < 0) return 70;
    int ok = capture(fd, "", 0);
    if (close(fd)) ok = 0;
    if (!ok) return 70;
    qsort(entries, count, sizeof entries[0], compare);
    printf("{\"formatVersion\":1,\"entries\":[");
    for (size_t i = 0; i < count; i++) {
        struct stat *s = &entries[i].st;
        if (i) putchar(',');
        printf("{\"path\":"); quoted(entries[i].path);
        printf(",\"kind\":\"%s\",\"mode\":%ju,\"links\":%ju,\"identity\":\"%ju:%ju\",\"bytes\":%jd,\"uid\":%ju,\"gid\":%ju,",
            S_ISDIR(s->st_mode) ? "directory" : S_ISREG(s->st_mode) ? "file" : "other",
            (uintmax_t)(s->st_mode & 07777), (uintmax_t)s->st_nlink, (uintmax_t)s->st_dev, (uintmax_t)s->st_ino,
            (intmax_t)s->st_size, (uintmax_t)s->st_uid, (uintmax_t)s->st_gid);
#ifdef __APPLE__
        printf("\"mtime\":\"%jd:%ld\",\"ctime\":\"%jd:%ld\"}", (intmax_t)s->st_mtimespec.tv_sec, s->st_mtimespec.tv_nsec, (intmax_t)s->st_ctimespec.tv_sec, s->st_ctimespec.tv_nsec);
#else
        printf("\"mtime\":\"%jd:%ld\",\"ctime\":\"%jd:%ld\"}", (intmax_t)s->st_mtim.tv_sec, s->st_mtim.tv_nsec, (intmax_t)s->st_ctim.tv_sec, s->st_ctim.tv_nsec);
#endif
    }
    printf("]}\n");
    return fflush(stdout) || ferror(stdout) ? 70 : 0;
}
