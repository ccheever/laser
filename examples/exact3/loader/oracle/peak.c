#include <stdint.h>
#include <sys/resource.h>

int64_t loader_peak_kib(void) {
    struct rusage usage;
    if (getrusage(RUSAGE_SELF, &usage)) return -1;
#ifdef __APPLE__
    return usage.ru_maxrss / 1024;
#else
    return usage.ru_maxrss;
#endif
}
