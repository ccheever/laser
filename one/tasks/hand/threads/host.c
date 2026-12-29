// What the host has to get right, and nobody checks: who owns which frame, who may be on which end of a ring, and when to stop.
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include <stdlib.h>
#define send DOOR(send)
#define next DOOR(next)
#define shoot DOOR(shoot)
#define show DOOR(show)
enum { SIZE = 4096 };
static T_Ring full, empty; static T_Camera camera; static T_Screen screen;
static struct { u32 n; u8 pixels[SIZE]; } frames[2]; static u32 most;
static void *camera_(void *_) {
    while (camera.drawn_ < most) {
        u32 f = next(&empty);
        if (f == ~0u) { sched_yield(); continue; }
#ifdef TOO_EARLY                                            // one wrong line in the host: the frame is handed over before it is drawn
        send(&full, f); shoot(&camera, &frames[f].n, frames[f].pixels, SIZE);
#else
        shoot(&camera, &frames[f].n, frames[f].pixels, SIZE); send(&full, f);
#endif
    }
    return 0;
}
static void *screen_(void *_) {
    while (screen.shown_ < most) {
        u32 f = next(&full);
        if (f == ~0u) { sched_yield(); continue; }
        show(&screen, frames[f].n, frames[f].pixels, SIZE); send(&empty, f);
        if (screen.wrong_) return 0;
    }
    return 0;
}
int main(int c, char **v) {
    most = atoi(v[1]); send(&empty, 0); send(&empty, 1);
    pthread_t a, b; pthread_create(&a, 0, camera_, 0); pthread_create(&b, 0, screen_, 0);
    pthread_join(b, 0); if (screen.wrong_) return puts("a wrong frame was shown"), 1;
    pthread_join(a, 0); return printf("%u frames, sum %llu\n", screen.shown_, screen.sum_), 0;
}
