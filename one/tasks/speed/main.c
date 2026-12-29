#include <stdio.h>
#include <time.h>
#include <unistd.h>
u64 wait_for_it(u64 n) { usleep(100); return n * 3; }
static double seconds(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }
int main(int c, char **v) {
    const char *what = v[1]; u64 n = strtoull(v[2], 0, 10), sum = 0; u32 k = c > 3 ? atoi(v[3]) : 0; u64 unit = c > 4 ? strtoull(v[4], 0, 10) : 0;
    static T_Video a; static T_Flow b; static T_Pair p; static T_Row r; static T_Flow q;
    double t = seconds();
    if (!strcmp(what, "frames")) sum = frames(&a, k, n);
    if (!strcmp(what, "small")) sum = small(&b, n);
    if (!strcmp(what, "fro")) sum = to_and_fro(&p, n);
    if (!strcmp(what, "row")) sum = row_tasks(&r, n, unit, k);
    if (!strcmp(what, "rounds")) sum = row_rounds(&r, n, unit, k);
    if (!strcmp(what, "wait")) sum = wait_tasks(&q, n, unit);
    if (!strcmp(what, "wait_rounds")) sum = wait_rounds(&q, n, unit);
    return printf("%.6f %llu\n", seconds() - t, sum), 0;
}
