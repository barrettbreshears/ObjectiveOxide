#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <sys/wait.h>

#ifndef ACTION
#define ACTION 0
#endif

int main(int argc, char **argv) {
    (void)argc;
    if (ACTION == 8) { fputs("PRIVATE_PIPELINE_CANARY", stderr); return 0; }
    if (ACTION == 9) return 7;
    if (ACTION == 10) { fputs("PRIVATE_PIPELINE_CANARY", stdout); return 0; }
    if (ACTION == 11) return 0;
    if (ACTION == 12) {
        for (size_t i = 0; i < 65537; ++i) if (fputc('x', stdout) == EOF) return 107;
        return 0;
    }
    if (ACTION == 2) {
        FILE *receipt = fopen("compiler-capture.json", "r+b");
        if (!receipt) return 90;
        char bytes[65537];
        size_t size = fread(bytes, 1, sizeof(bytes) - 1, receipt);
        bytes[size] = 0;
        char *digest = strstr(bytes, "\"sourceGraphSha256\":\"");
        if (!digest) return 91;
        digest += strlen("\"sourceGraphSha256\":\"");
        *digest = *digest == 'a' ? 'b' : 'a';
        if (fseek(receipt, 0, SEEK_SET) || fwrite(bytes, 1, size, receipt) != size || fclose(receipt)) return 92;
    }
    FILE *output = tmpfile();
    if (!output) return 93;
    pid_t child = fork();
    if (child < 0) return 94;
    if (!child) {
        int fd = fileno(output);
        if (dup2(fd, 1) < 0 || close(fd)) _exit(95);
        char *empty[] = {NULL};
        execve(REAL_TOOL, argv, empty);
        _exit(96);
    }
    int status = 0;
    if (waitpid(child, &status, 0) != child) return 97;
    if (!WIFEXITED(status)) return 98;
    if (WEXITSTATUS(status)) return WEXITSTATUS(status);
    if (ACTION == 1) {
        FILE *lexical = fopen("compiler.lexical", "ab");
        if (!lexical || fputs("tamper", lexical) < 0 || fclose(lexical)) return 99;
    }
    if (ACTION == 3) {
        FILE *source = fopen(FORGED_INPUT, "rb"), *destination = fopen("compiler-input.ooxbc", "wb");
        if (!source || !destination) return 100;
        unsigned char block[4096]; size_t n;
        while ((n = fread(block, 1, sizeof(block), source))) if (fwrite(block, 1, n, destination) != n) return 101;
        if (ferror(source) || fclose(source) || fclose(destination)) return 102;
    }
    char bytes[65537];
    if (fseek(output, 0, SEEK_SET)) return 103;
    size_t size = fread(bytes, 1, sizeof(bytes), output);
    if (size == sizeof(bytes) || ferror(output) || fclose(output)) return 104;
    if (ACTION == 4) {
        if (!size || bytes[size - 1] != '\n') return 105;
        --size;
    }
    if (ACTION == 7) { fputs("{}\n", stdout); return 0; }
    if (fwrite(bytes, 1, size, stdout) != size) return 106;
    if (ACTION == 5) fputc('\n', stdout);
    if (ACTION == 6) fputs("PRIVATE_PIPELINE_CANARY", stderr);
    return 0;
}
