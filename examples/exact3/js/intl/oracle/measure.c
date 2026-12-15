// Start the benchmark from a small process. A child can inherit the
// Python launcher's resident set in the peak reported by wait4.
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc != 2) return EXIT_FAILURE;
    pid_t pid = fork();
    if (pid < 0) {
        perror("fork");
        return EXIT_FAILURE;
    }
    if (pid == 0) {
        execv(argv[1], argv + 1);
        perror("execv");
        _exit(127);
    }
    int status;
    struct rusage usage;
    while (wait4(pid, &status, 0, &usage) < 0) {
        if (errno == EINTR) continue;
        perror("wait4");
        return EXIT_FAILURE;
    }
    if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) return EXIT_FAILURE;
    long kib = usage.ru_maxrss;
#ifdef __APPLE__
    kib /= 1024;
#endif
    printf("Peak RSS: %ld KiB\n", kib);
}
