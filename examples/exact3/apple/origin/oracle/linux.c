// Darwin's pthread_main_np for the unmodified startup-probe fixture.
// The initial Linux thread is the thread-group leader.
#define _GNU_SOURCE
#include <sys/syscall.h>
#include <unistd.h>

int pthread_main_np(void) {
    return syscall(SYS_gettid) == getpid();
}
