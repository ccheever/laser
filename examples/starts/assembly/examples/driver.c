#include <stdint.h>
#include <stdio.h>
uint64_t unfold(uint64_t *data, uint32_t count);
int main(void) {
    uint64_t data[] = {7, 3, 9, 0, 12};
    uint64_t status = unfold(data, 5);
    printf("status=%llu;", (unsigned long long)status);
    for (unsigned i=0; i<5; i++) printf(" %llu", (unsigned long long)data[i]);
    puts("");
    return status == 0 && data[1] == 4 && data[2] == 13 && data[3] == 0 && data[4] == 12 ? 0 : 1;
}
