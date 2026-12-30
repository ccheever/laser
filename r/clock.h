// What `time` runs: a law with random numbers. Only the time that is spent in one function counts.
#include <time.h>
static u64 luck, began, spent, times;
static u32 within;
static u64 next_(void) { return luck ^= luck << 13, luck ^= luck >> 7, luck ^= luck << 17; }
static u64 pick_word(u32 bits) { return next_() >> (64 - bits); }
static u32 pick_any(u32 n) { return n ? next_() % n : 0; }
static u32 pick_odd(u32 n) { return 0; }
static u32 pick_len(u32 most) { return next_() % (most + 1); }
static u64 worked_(void) { struct timespec t; clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t); return (u64)t.tv_sec * 1000000000u + (u64)t.tv_nsec; }
#define START() (within++ ? 0 : (began = worked_()))
#define STOP() (--within ? 0 : (times++, spent += worked_() - began))
static void scene_(void);
// The first time brings code and memory close, with other numbers, and only the second one counts.
u64 time_of(u64 seed, u64 *calls) {
    for (u32 k = 0; k < 2; k++) luck = (2 * seed + k) * 0x9e3779b97f4a7c15u | 1, next_(), next_(), spent = times = 0, scene_();
    return *calls = times, spent;
}
