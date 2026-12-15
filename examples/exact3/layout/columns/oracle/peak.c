// Take the process reading inside the workload. This excludes the
// Python parent and its decompressed test vectors.
#include <stddef.h>
#include <sys/resource.h>
long columns_peak_kib(void) {
    struct rusage usage;
    if (getrusage(RUSAGE_SELF, &usage)) return -1;
#ifdef __APPLE__
    return usage.ru_maxrss / 1024;
#else
    return usage.ru_maxrss;
#endif
}
