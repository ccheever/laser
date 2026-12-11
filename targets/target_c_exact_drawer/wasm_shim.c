/* Thin consumer ABI shim for `exact3` Caltrain drawer (`LLP 0020.000 §1.5`).
 * Zero `exact3`-specific knowledge in `laserc`: only this 20-LOC consumer shim exports
 * `draw_layout() -> i32` (constant `i32.const`) and `draw_run(in_ptr, in_len, out_ptr) -> i32`
 * translating any non-`LASER_OK` status into a Wasm trap (`__builtin_trap()`).
 */
#include <stdint.h>

__attribute__((visibility("default")))
uint32_t draw_layout(void) {
    return 2655648819u; /* SHA-256("exact-rectangle-drawer\0" || layout_v3_json)[0..4] LE */
}

__attribute__((visibility("default")))
uint32_t draw_run(uint32_t in_ptr, uint32_t in_len, uint32_t out_ptr) {
    LaserSliceU8 data = { (const uint8_t *)(uintptr_t)in_ptr, in_len };
    LaserMutSliceU64 rects = { (uint64_t *)(uintptr_t)out_ptr, 15u };
    uint32_t count = 0u;
    uint32_t st = laser_draw_caltrain_map(data, rects, &count);
    if (st != LASER_OK) {
        __builtin_trap();
    }
    return count;
}
