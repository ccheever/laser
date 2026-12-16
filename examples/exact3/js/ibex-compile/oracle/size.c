#include <stdbool.h>
#include <stdint.h>
#include <string.h>

typedef struct {const uint8_t *p; uint32_t n;} Input;
typedef struct {uint8_t *p; uint32_t n;} Output;
extern uint32_t laser_jic_lower(Input, Input, bool, Output, uint64_t *);

static int size_boundary(void) {
    static uint8_t data[4194305];
    uint8_t bytes[2048];
    uint64_t status;
    memset(data, ' ', sizeof data);
    Input name = {(const uint8_t *)"a.js", 4};
    Input source = {data, sizeof data - 1};
    Output dst = {bytes, sizeof bytes};
    if (laser_jic_lower(name, source, false, dst, &status) || status >> 32 != 2) return 1;
    source.n++;
    if (laser_jic_lower(name, source, false, dst, &status) || status != 6) return 1;
    return 0;
}
