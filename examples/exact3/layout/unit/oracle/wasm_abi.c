// The Wasm compiler runtime uses a hidden return pointer for 128-bit integers.
void __multi3(uint64_t *result, uint64_t lo, uint64_t hi, uint64_t x, uint64_t y) {
    LuWide pair;
    if (laser_lu_runtime_mul(lo, hi, x, y, &pair)) __builtin_trap();
    result[0] = pair.lo;
    result[1] = pair.hi;
}
