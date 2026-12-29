#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "speed.h"
static double ms(void) { struct timespec t; clock_gettime(CLOCK_THREAD_CPUTIME_ID, &t); return t.tv_sec * 1e3 + t.tv_nsec / 1e6; }
int main(void) {
    size_t n = 1000000; Ins *p = calloc(n, sizeof *p), *q = calloc(n, sizeof *q); uint8_t *how = calloc(n, 1); Known *know = calloc(n, sizeof *know);
    bool *flag = calloc(n, 1), *wanted = calloc(n, 1); uint32_t *todo = calloc(n, 4);
    make(p, n, 7);
    double a = 1e9, b = 1e9; bool ok = 1;
    for (int k = 0; k < 9; k++) { double t = ms(); improve(p, n, q, n, how, n, know, n, flag, n, wanted, n, todo, n); double u = ms(); ok &= accept(p, n, q, n, how, n, know, n); double w = ms(); if (u - t < a) a = u - t; if (w - u < b) b = w - u; }
    static const char *N[] = {"K","SET","COPY","ADD","LESS","TIMES","LOAD","STORE","SHAPE","GUARD","CALL","JUMP","IF","RETURN","NOP","ADDI","LESSI","BOX","SHIFT"};
    static int made[19][19]; for (size_t i = 0; i < n; i++) made[p[i].op][q[i].op]++;
    for (int i = 0; i < 19; i++) for (int j = 0; j < 19; j++) if (i != j && made[i][j]) printf("%s -> %s %d\n", N[i], N[j], made[i][j]);
    int whole = 0; for (size_t i = 0; i < n; i++) whole += p[i].op == 0 && q[i].op == 0 && how[i] == 1; printf("whole constants %d\n", whole);
    printf("accepted %d, optimizer %.1f ms, check %.1f ms, %zu bytes each for the check\n", ok, a, b, 2 * sizeof(Ins) + 1 + sizeof(Known));
    q[n / 2].k ^= 1; q[n / 2].a ^= 1; printf("damaged: accepted %d\n", accept(p, n, q, n, how, n, know, n));
}
