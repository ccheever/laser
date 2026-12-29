#include <stdio.h>
#include <time.h>
#include <unistd.h>
u64 wait_for_it(u64 n) { if (n % 3 == 0) usleep(1); return n * 3; }
// Many short blocks: each makes its threads, does next to nothing, and has to end.
int main(int c, char **v) {
    static T_Pair p; static T_Row r; static T_Flow q; u32 n = atoi(v[1]);
    for (u32 k = 0; k < n; k++) {
        alarm(20);
        u64 most = 1 + k % 5;
        if (k % 3 == 0 && to_and_fro(&p, most) != most * most) return printf("block %u: wrong sum\n", k), 1;
        if (k % 3 == 1 && row_tasks(&r, most, k % 7, 1 + k % 2) != row_rounds(&r, most, k % 7, 1)) return printf("block %u: not as in rounds\n", k), 1;
        if (k % 3 == 2 && wait_tasks(&q, most, k % 7) != wait_rounds(&q, most, k % 7)) return printf("block %u: not as in rounds\n", k), 1;
    }
    return printf("%u short blocks ended, with the right sums\n", n), 0;
}
