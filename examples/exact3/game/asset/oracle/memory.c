// ru_maxrss is in bytes on Darwin and KiB on Linux.
#include <stdint.h>
#include <sys/resource.h>

uint64_t process_peak_kib(void) {
    struct rusage usage;
    if (getrusage(RUSAGE_SELF, &usage) != 0) return 0;
#ifdef __APPLE__
    return (uint64_t)usage.ru_maxrss / 1024;
#else
    return (uint64_t)usage.ru_maxrss;
#endif
}
