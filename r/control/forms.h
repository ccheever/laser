// For the three forms that were tried by hand before anything was built.
#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32; typedef uint64_t u64;
typedef u8 u8x16 __attribute__((vector_size(16))); typedef u16 u16x8 __attribute__((vector_size(16)));
typedef u32 u32x4 __attribute__((vector_size(16))); typedef u64 u64x2 __attribute__((vector_size(16)));
typedef u8 u8x8 __attribute__((vector_size(8))); typedef u16 u16x4 __attribute__((vector_size(8))); typedef u32 u32x2 __attribute__((vector_size(8)));
#define LOAD(t, p) ({ t v_; memcpy(&v_, (p), sizeof v_); v_; })
#define STORE(p, v) ({ __typeof__(v) v_ = (v); memcpy((p), &v_, sizeof v_); })
static inline bool any(u8x16 v) { return __builtin_reduce_max(v) != 0; }
