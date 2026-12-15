// Start with a small parent so the Python runner's resident set cannot
// dominate the per-process peak inherited across exec on Linux.
#include <stdio.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc != 3) return 1;
    pid_t pid = fork();
    if (pid < 0) return 1;
    if (pid == 0) {
        execl(argv[1], argv[1], argv[2], (char *)0);
        _exit(1);
    }
    int status;
    struct rusage usage;
    if (wait4(pid, &status, 0, &usage) != pid ||
        !WIFEXITED(status) || WEXITSTATUS(status)) return 1;
#ifdef __APPLE__
    usage.ru_maxrss /= 1024;
#endif
    printf("%ld\n", (long)usage.ru_maxrss);
    return 0;
}
