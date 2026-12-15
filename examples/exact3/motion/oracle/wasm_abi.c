// The wasm32 ABI passes the destination for both limbs as a hidden pointer.
void __multi3(uint64_t *out, uint64_t a, uint64_t ah, uint64_t b, uint64_t bh) {
    if (laser_motion_product_low(a, b, out)) __builtin_trap();
    if (laser_motion_product_high(a, ah, b, bh, out + 1)) __builtin_trap();
}
