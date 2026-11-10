#ifndef LASER_INFLATE_MSG_H
#define LASER_INFLATE_MSG_H
#include <stdint.h>
#include <stddef.h>
#define GATEWAY_LIMIT UINT32_C(16777216)
#define GATEWAY_TABLE_BYTES 8192u

typedef struct {
    uint8_t history[32768];
    uint32_t have, next, window;
    uint32_t header_seen, poisoned;
} GatewayState;

/* Caller owns disjoint state, exact input/output extents and aligned scratch.
 * Scratch alignment is _Alignof(uint32_t); contents never cross calls.
 * Reset does not inspect or initialize history bytes. Negative return poisons. */
void laser_gateway_reset(GatewayState *state);
int64_t laser_gateway_message(GatewayState *state, const uint8_t *src,
    size_t n, uint8_t *dst, size_t cap, void *tables, size_t table_bytes);
/* Logical history export for diagnostics/hosts; not part of decode timing. */
uint32_t laser_gateway_history(const GatewayState *state, uint8_t *dst);
#endif
