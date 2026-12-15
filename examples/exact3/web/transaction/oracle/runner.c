#include <stdint.h>
#include <stdio.h>

extern uint32_t laser_web_transaction_run(uint32_t *result);

int main(void) {
    uint32_t bad = 0;
    uint32_t status = laser_web_transaction_run(&bad);
    printf("status %u failed case %u\n", status, bad);
    return status != 0 || bad != 0;
}
