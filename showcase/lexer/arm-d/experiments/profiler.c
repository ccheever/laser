// @ref LLP 0002.003#35-where-the-speed-comes-from-and-the-bars — sample our own task without task_for_pid or root
#include <mach/mach.h>
#include <mach/arm/thread_status.h>
#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <time.h>

struct profile {
    thread_t main_thread;
    uintptr_t start, end;
    uint64_t *counts;
    pthread_t worker;
    atomic_bool running;
    uint64_t outside, failures;
};

static void *sample_thread(void *arg) {
    struct profile *p = arg;
    struct timespec interval = {.tv_sec = 0, .tv_nsec = 100000};
    while (atomic_load(&p->running)) {
        nanosleep(&interval, 0);
        arm_thread_state64_t state;
        mach_msg_type_number_t size = ARM_THREAD_STATE64_COUNT;
        if (thread_suspend(p->main_thread) != KERN_SUCCESS) {
            p->failures++;
            continue;
        }
        kern_return_t result = thread_get_state(p->main_thread,
            ARM_THREAD_STATE64, (thread_state_t)&state, &size);
        uintptr_t pc = result == KERN_SUCCESS ? arm_thread_state64_get_pc(state) : 0;
        thread_resume(p->main_thread);
        if (result != KERN_SUCCESS) p->failures++;
        else if (p->start <= pc && pc < p->end) p->counts[(pc-p->start)/4]++;
        else p->outside++;
    }
    return 0;
}

void *profile_start(uintptr_t start, uintptr_t end, uint64_t *counts) {
    struct profile *p = calloc(1, sizeof(*p));
    if (!p) return 0;
    p->main_thread = mach_thread_self();
    p->start = start;
    p->end = end;
    p->counts = counts;
    atomic_init(&p->running, 1);
    if (pthread_create(&p->worker, 0, sample_thread, p) != 0) {
        mach_port_deallocate(mach_task_self(), p->main_thread);
        free(p);
        return 0;
    }
    return p;
}

void profile_stop(void *arg, uint64_t *outside, uint64_t *failures) {
    struct profile *p = arg;
    atomic_store(&p->running, 0);
    pthread_join(p->worker, 0);
    *outside = p->outside;
    *failures = p->failures;
    mach_port_deallocate(mach_task_self(), p->main_thread);
    free(p);
}
