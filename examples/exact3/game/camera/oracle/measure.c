// Keep the parent's Python interpreter out of the measured high-water mark.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static int64_t now(void) {
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) abort();
    return t.tv_sec * INT64_C(1000000000) + t.tv_nsec;
}

int main(int argc, char **argv) {
    if (argc != 2) return 2;
    int64_t start = now();
    pid_t pid = fork();
    if (pid < 0) return 3;
    if (pid == 0) {
        execl(argv[1], argv[1], (char *)0);
        _exit(127);
    }
    int status;
    struct rusage usage;
    if (wait4(pid, &status, 0, &usage) != pid || status) return 4;
    int64_t delta = now() - start;
    printf("%lld %ld\n", (long long)delta, usage.ru_maxrss);
    return 0;
}
