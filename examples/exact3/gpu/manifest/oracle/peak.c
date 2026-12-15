#include <stdint.h>
#include <sys/resource.h>

uint64_t gm_peak_kib(void) {
    struct rusage stats;
    if (getrusage(RUSAGE_SELF, &stats) != 0) return 0;
#ifdef __APPLE__
    return stats.ru_maxrss / 1024;
#else
    return stats.ru_maxrss;
#endif
}
