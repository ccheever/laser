// @ref LLP 0002.003#36-benchmark-discipline — ABI adapter only; validation stays in emitted Laser
#define main utf8_unused_laser_main
#include "@GENERATED_C@"
#undef main

// [inferred] The caller owns n+64 immutable readable bytes; the view borrows them.
bool UTF8_ENTRY(const uint8_t *src, size_t n) {
  return f_validate((t0){ .ptr = (uint8_t *)src, .len = n }, n);
}
