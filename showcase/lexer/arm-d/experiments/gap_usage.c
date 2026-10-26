// @ref LLP 0002.003#36-benchmark-discipline — read process accounting without changing counter configuration.
#include <libproc.h>
#include <sys/resource.h>
#include <unistd.h>

int gap_usage_sample(uint64_t out[4]) {
    struct rusage_info_v4 info = {0};
    int status = proc_pid_rusage(getpid(), RUSAGE_INFO_V4, (rusage_info_t *)&info);
    if (status == 0) {
        out[0] = info.ri_instructions;
        out[1] = info.ri_cycles;
        out[2] = info.ri_user_time;
        out[3] = info.ri_system_time;
    }
    return status;
}
