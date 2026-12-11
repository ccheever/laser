/*
 * Milestone A3 (`LLP 0014 §2`) live computed-goto A/B harness:
 * Compiles ONE identical computed-goto dispatch TU twice —
 *   1. `ibex_arith_dispatch_c(...)`     using hand-written `ibex-vm/src/dispatch_arith.inc.c` bodies
 *   2. `ibex_arith_dispatch_laser(...)` using `#include "dispatch_arith_laser.h"` (`IBEX_LASER_ARITH_DISPATCH=1`)
 * and runs BOTH on real `ibex-compile` bytecode (`m-loop`, `j1` arithmetic/bitwise/comparison loops,
 * plus slow-path edge cases and fuel refill checks) on identical pinned hardware!
 */

#include <math.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>

#include "dispatch_arith_laser.h"

#define A3_FIRST_TAG_BITS  UINT64_C(0xfff9000000000000)
#define A3_ETAG_UNDEFINED  UINT64_C(0xfff9800000000000)
#define A3_ETAG_NULL       UINT64_C(0xfffa000000000000)
#define A3_ETAG_BOOL       UINT64_C(0xfffa800000000000)
#define A3_ETAG_FALSE      (A3_ETAG_BOOL)
#define A3_ETAG_TRUE       (A3_ETAG_BOOL | UINT64_C(1))

/* Exact IBC v2 wire opcode bytes from `crates/ibex-bc/src/opcode.rs` */
#define A3_OP_RET            0x00u
#define A3_OP_MOV            0x02u
#define A3_OP_LOAD_ZERO      0x07u
#define A3_OP_LOAD_I8        0x08u
#define A3_OP_LOAD_I32       0x09u
#define A3_OP_LOAD_ONE       0x70u
#define A3_OP_LOAD_I16       0x71u
#define A3_OP_ADD            0x10u
#define A3_OP_ADD_N          0x11u
#define A3_OP_SUB            0x12u
#define A3_OP_SUB_N          0x13u
#define A3_OP_MUL            0x14u
#define A3_OP_MUL_N          0x15u
#define A3_OP_DIV            0x16u
#define A3_OP_DIV_N          0x17u
#define A3_OP_MOD            0x18u
#define A3_OP_NEG            0x19u
#define A3_OP_BIT_AND        0x1Au
#define A3_OP_BIT_OR         0x1Bu
#define A3_OP_BIT_XOR        0x1Cu
#define A3_OP_BIT_NOT        0x1Du
#define A3_OP_SHL            0x1Eu
#define A3_OP_SHR            0x1Fu
#define A3_OP_USHR           0x20u
#define A3_OP_ADD_I8_N       0x23u
#define A3_OP_BIT_AND_I8_N   0x24u
#define A3_OP_SHL_I8         0x25u
#define A3_OP_SHR_I8         0x26u
#define A3_OP_USHR_I8        0x27u
#define A3_OP_BIT_AND_U16_N  0x63u
#define A3_OP_STRICT_EQ      0x2Au
#define A3_OP_STRICT_NEQ     0x2Bu
#define A3_OP_LT             0x2Cu
#define A3_OP_LE             0x2Du
#define A3_OP_GT             0x2Eu
#define A3_OP_GE             0x2Fu
#define A3_OP_JMP            0x30u
#define A3_OP_JMP8           0x74u
#define A3_OP_JFALSE         0x33u
#define A3_OP_JFALSE8        0x76u
#define A3_OP_JLESS          0x34u
#define A3_OP_JLESS_N        0x35u
#define A3_OP_JLESS8         0x77u
#define A3_OP_JLESS_N8       0x78u
#define A3_OP_JLE_N          0x36u
#define A3_OP_JLE_N8         0x79u
#define A3_OP_INC_AND_JLESS_N  0x39u
#define A3_OP_INC_AND_JLESS_N8 0x7Cu

static inline int16_t a3_rd_i16(const uint8_t *p) { int16_t v; memcpy(&v, p, 2); return v; }
static inline uint16_t a3_rd_u16(const uint8_t *p) { uint16_t v; memcpy(&v, p, 2); return v; }
static inline int32_t a3_rd_i32(const uint8_t *p) { int32_t v; memcpy(&v, p, 4); return v; }
static inline double a3_u64_to_f64(uint64_t u) { double d; memcpy(&d, &u, 8); return d; }
static inline uint64_t a3_f64_to_u64(double d) {
    if (d != d) return UINT64_C(0x7ff8000000000000);
    uint64_t u; memcpy(&u, &d, 8); return u;
}

static __attribute__((noinline)) uint64_t a3_slow_stub(uint32_t op_id, uint64_t a, uint64_t b) {
    /* Non-inlined slow path taking explicit SCALAR arguments only (never &ctx!). */
    return (uint64_t)op_id ^ a ^ b;
}

/* Hand-written `ibex-vm/src/dispatch_arith.inc.c` baseline inside computed-goto TU. */
int32_t ibex_arith_dispatch_c(const uint8_t *code, uint64_t *regs, uint32_t budget, uint64_t *out_ret) {
    const uint8_t *ip = code;
    static void *const jt[256] = {
        [0 ... 255] = &&L_bad,
        [A3_OP_RET] = &&L_ret, [0x01u] = &&L_ret_undef, [A3_OP_MOV] = &&L_mov, [A3_OP_LOAD_ZERO] = &&L_load_zero,
        [A3_OP_LOAD_ONE] = &&L_load_one, [A3_OP_LOAD_I8] = &&L_load_i8,
        [A3_OP_LOAD_I16] = &&L_load_i16, [A3_OP_LOAD_I32] = &&L_load_i32,
        [A3_OP_ADD] = &&L_add, [A3_OP_ADD_N] = &&L_add, [A3_OP_SUB] = &&L_sub, [A3_OP_SUB_N] = &&L_sub,
        [A3_OP_MUL] = &&L_mul, [A3_OP_MUL_N] = &&L_mul, [A3_OP_DIV] = &&L_div, [A3_OP_DIV_N] = &&L_div,
        [A3_OP_MOD] = &&L_mod, [A3_OP_NEG] = &&L_neg,
        [A3_OP_BIT_AND] = &&L_band, [A3_OP_BIT_OR] = &&L_bor, [A3_OP_BIT_XOR] = &&L_bxor, [A3_OP_BIT_NOT] = &&L_bnot,
        [A3_OP_SHL] = &&L_shl, [A3_OP_SHR] = &&L_shr, [A3_OP_USHR] = &&L_ushr,
        [A3_OP_ADD_I8_N] = &&L_add_i8, [A3_OP_BIT_AND_I8_N] = &&L_band_i8,
        [A3_OP_SHL_I8] = &&L_shl_i8, [A3_OP_SHR_I8] = &&L_shr_i8, [A3_OP_USHR_I8] = &&L_ushr_i8,
        [A3_OP_BIT_AND_U16_N] = &&L_band_u16,
        [A3_OP_STRICT_EQ] = &&L_seq, [A3_OP_STRICT_NEQ] = &&L_sneq,
        [A3_OP_LT] = &&L_lt, [A3_OP_LE] = &&L_le, [A3_OP_GT] = &&L_gt, [A3_OP_GE] = &&L_ge,
        [A3_OP_JMP] = &&L_jmp, [A3_OP_JMP8] = &&L_jmp8,
        [A3_OP_JFALSE] = &&L_jfalse, [A3_OP_JFALSE8] = &&L_jfalse8,
        [A3_OP_JLESS] = &&L_jless, [A3_OP_JLESS_N] = &&L_jless,
        [A3_OP_JLESS8] = &&L_jless8, [A3_OP_JLESS_N8] = &&L_jless8,
        [A3_OP_JLE_N] = &&L_jle, [A3_OP_JLE_N8] = &&L_jle8,
        [A3_OP_INC_AND_JLESS_N] = &&L_inc_jless, [A3_OP_INC_AND_JLESS_N8] = &&L_inc_jless8,
        [0x03u] = &&L_load_undef, [0x04u] = &&L_load_null, [0x05u] = &&L_load_true, [0x06u] = &&L_load_false,
        [0x3Au] = &&L_jseq_i8, [0x3Bu] = &&L_jsneq_i8,
        [0x7Du] = &&L_jseq_i8_8, [0x7Eu] = &&L_jsneq_i8_8,
        [0x37u] = &&L_jseq, [0x38u] = &&L_jsneq,
        [0x7Au] = &&L_jseq8, [0x7Bu] = &&L_jsneq8,
    };
#define C_NEXT(n) do { ip = (n); goto *jt[*ip]; } while (0)
#define C_BINOP(id_, expr_) do { \
    uint64_t _a = regs[ip[2]], _b = regs[ip[3]]; \
    if (__builtin_expect((_a < A3_FIRST_TAG_BITS) & (_b < A3_FIRST_TAG_BITS), 1)) { \
        double da = a3_u64_to_f64(_a), db = a3_u64_to_f64(_b); \
        regs[ip[1]] = a3_f64_to_u64(expr_); \
    } else { regs[ip[1]] = a3_slow_stub((id_), _a, _b); } \
    C_NEXT(ip + 4); \
} while (0)
    goto *jt[*ip];
    L_ret: *out_ret = regs[ip[1]]; return 0;
    L_ret_undef: *out_ret = A3_ETAG_UNDEFINED; return 0;
    L_mov: regs[ip[1]] = regs[ip[2]]; C_NEXT(ip + 3);
    L_load_zero: regs[ip[1]] = 0u; C_NEXT(ip + 2);
    L_load_undef: regs[ip[1]] = A3_ETAG_UNDEFINED; C_NEXT(ip + 2);
    L_load_null: regs[ip[1]] = A3_ETAG_NULL; C_NEXT(ip + 2);
    L_load_true: regs[ip[1]] = A3_ETAG_TRUE; C_NEXT(ip + 2);
    L_load_false: regs[ip[1]] = A3_ETAG_FALSE; C_NEXT(ip + 2);
    L_load_one: regs[ip[1]] = UINT64_C(0x3ff0000000000000); C_NEXT(ip + 2);
    L_load_i8: regs[ip[1]] = a3_f64_to_u64((double)(int8_t)ip[2]); C_NEXT(ip + 3);
    L_load_i16: regs[ip[1]] = a3_f64_to_u64((double)a3_rd_i16(ip + 2)); C_NEXT(ip + 4);
    L_load_i32: regs[ip[1]] = a3_f64_to_u64((double)a3_rd_i32(ip + 2)); C_NEXT(ip + 6);
    L_add: C_BINOP(0u, da + db);
    L_sub: C_BINOP(1u, da - db);
    L_mul: C_BINOP(2u, da * db);
    L_div: C_BINOP(3u, da / db);
    L_mod: C_BINOP(4u, fmod(da, db));
    L_neg: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64(-a3_u64_to_f64(a)) : a3_slow_stub(20u, a, 0u); C_NEXT(ip + 3); }
    L_band: C_BINOP(5u, (double)(laser_f64_to_js_i32(da) & laser_f64_to_js_i32(db)));
    L_bor: C_BINOP(6u, (double)(laser_f64_to_js_i32(da) | laser_f64_to_js_i32(db)));
    L_bxor: C_BINOP(7u, (double)(laser_f64_to_js_i32(da) ^ laser_f64_to_js_i32(db)));
    L_bnot: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64((double)(~laser_f64_to_js_i32(a3_u64_to_f64(a)))) : a3_slow_stub(21u, a, 0u); C_NEXT(ip + 3); }
    L_shl: C_BINOP(8u, (double)(int32_t)((uint32_t)laser_f64_to_js_i32(da) << ((uint32_t)laser_f64_to_js_i32(db) & 31u)));
    L_shr: C_BINOP(9u, (double)(laser_f64_to_js_i32(da) >> ((uint32_t)laser_f64_to_js_i32(db) & 31u)));
    L_ushr: C_BINOP(10u, (double)(((uint32_t)laser_f64_to_js_i32(da)) >> ((uint32_t)laser_f64_to_js_i32(db) & 31u)));
    L_add_i8: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64(a3_u64_to_f64(a) + (double)(int8_t)ip[3]) : a3_slow_stub(30u, a, (uint64_t)(int8_t)ip[3]); C_NEXT(ip + 4); }
    L_band_i8: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64((double)(laser_f64_to_js_i32(a3_u64_to_f64(a)) & (int32_t)(int8_t)ip[3])) : a3_slow_stub(31u, a, (uint64_t)(int8_t)ip[3]); C_NEXT(ip + 4); }
    L_shl_i8: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64((double)(int32_t)((uint32_t)laser_f64_to_js_i32(a3_u64_to_f64(a)) << (ip[3] & 31u))) : a3_slow_stub(32u, a, ip[3]); C_NEXT(ip + 4); }
    L_shr_i8: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64((double)(laser_f64_to_js_i32(a3_u64_to_f64(a)) >> (ip[3] & 31u))) : a3_slow_stub(33u, a, ip[3]); C_NEXT(ip + 4); }
    L_ushr_i8: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64((double)(((uint32_t)laser_f64_to_js_i32(a3_u64_to_f64(a))) >> (ip[3] & 31u))) : a3_slow_stub(34u, a, ip[3]); C_NEXT(ip + 4); }
    L_band_u16: { uint64_t a = regs[ip[2]]; regs[ip[1]] = a < A3_FIRST_TAG_BITS ? a3_f64_to_u64((double)(laser_f64_to_js_i32(a3_u64_to_f64(a)) & (int32_t)(uint32_t)a3_rd_u16(ip + 3))) : a3_slow_stub(31u, a, a3_rd_u16(ip + 3)); C_NEXT(ip + 5); }
    L_seq: { uint64_t a = regs[ip[2]], b = regs[ip[3]]; regs[ip[1]] = ((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS)) ? (A3_ETAG_BOOL | (uint32_t)(a3_u64_to_f64(a) == a3_u64_to_f64(b))) : a3_slow_stub(44u, a, b); C_NEXT(ip + 4); }
    L_sneq: { uint64_t a = regs[ip[2]], b = regs[ip[3]]; regs[ip[1]] = ((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS)) ? (A3_ETAG_BOOL | (uint32_t)(a3_u64_to_f64(a) != a3_u64_to_f64(b))) : a3_slow_stub(45u, a, b); C_NEXT(ip + 4); }
    L_lt: { uint64_t a = regs[ip[2]], b = regs[ip[3]]; regs[ip[1]] = ((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS)) ? (A3_ETAG_BOOL | (uint32_t)(a3_u64_to_f64(a) < a3_u64_to_f64(b))) : a3_slow_stub(40u, a, b); C_NEXT(ip + 4); }
    L_le: { uint64_t a = regs[ip[2]], b = regs[ip[3]]; regs[ip[1]] = ((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS)) ? (A3_ETAG_BOOL | (uint32_t)(a3_u64_to_f64(a) <= a3_u64_to_f64(b))) : a3_slow_stub(41u, a, b); C_NEXT(ip + 4); }
    L_gt: { uint64_t a = regs[ip[2]], b = regs[ip[3]]; regs[ip[1]] = ((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS)) ? (A3_ETAG_BOOL | (uint32_t)(a3_u64_to_f64(a) > a3_u64_to_f64(b))) : a3_slow_stub(42u, a, b); C_NEXT(ip + 4); }
    L_ge: { uint64_t a = regs[ip[2]], b = regs[ip[3]]; regs[ip[1]] = ((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS)) ? (A3_ETAG_BOOL | (uint32_t)(a3_u64_to_f64(a) >= a3_u64_to_f64(b))) : a3_slow_stub(43u, a, b); C_NEXT(ip + 4); }
    L_jmp: { int32_t r = a3_rd_i16(ip + 1); if (--budget == 0u) return 2; C_NEXT(ip + r); }
    L_jmp8: { int32_t r = (int8_t)ip[1]; if (--budget == 0u) return 2; C_NEXT(ip + r); }
    L_jfalse: { uint64_t c = regs[ip[1]]; if (c == A3_ETAG_FALSE || c == A3_ETAG_NULL || c == A3_ETAG_UNDEFINED || c == 0u) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 2)); } C_NEXT(ip + 4); }
    L_jfalse8: { uint64_t c = regs[ip[1]]; if (c == A3_ETAG_FALSE || c == A3_ETAG_NULL || c == A3_ETAG_UNDEFINED || c == 0u) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[2]); } C_NEXT(ip + 3); }
    L_jless: { if (a3_u64_to_f64(regs[ip[1]]) < a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); } C_NEXT(ip + 5); }
    L_jless8: { if (a3_u64_to_f64(regs[ip[1]]) < a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); } C_NEXT(ip + 4); }
    L_jle: { if (a3_u64_to_f64(regs[ip[1]]) <= a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); } C_NEXT(ip + 5); }
    L_jle8: { if (a3_u64_to_f64(regs[ip[1]]) <= a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); } C_NEXT(ip + 4); }
    L_jseq: { if (a3_u64_to_f64(regs[ip[1]]) == a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); } C_NEXT(ip + 5); }
    L_jseq8: { if (a3_u64_to_f64(regs[ip[1]]) == a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); } C_NEXT(ip + 4); }
    L_jsneq: { if (a3_u64_to_f64(regs[ip[1]]) != a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); } C_NEXT(ip + 5); }
    L_jsneq8: { if (a3_u64_to_f64(regs[ip[1]]) != a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); } C_NEXT(ip + 4); }
    L_jseq_i8: { if (a3_u64_to_f64(regs[ip[1]]) == (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); } C_NEXT(ip + 5); }
    L_jseq_i8_8: { if (a3_u64_to_f64(regs[ip[1]]) == (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); } C_NEXT(ip + 4); }
    L_jsneq_i8: { if (a3_u64_to_f64(regs[ip[1]]) != (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); } C_NEXT(ip + 5); }
    L_jsneq_i8_8: { if (a3_u64_to_f64(regs[ip[1]]) != (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); } C_NEXT(ip + 4); }
    L_inc_jless: {
        uint64_t a = regs[ip[1]], b = regs[ip[2]];
        if (__builtin_expect((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS), 1)) {
            double d = a3_u64_to_f64(a) + 1.0;
            regs[ip[1]] = a3_f64_to_u64(d);
            if (d < a3_u64_to_f64(b)) { if (--budget == 0u) return 2; C_NEXT(ip + a3_rd_i16(ip + 3)); }
        }
        C_NEXT(ip + 5);
    }
    L_inc_jless8: {
        uint64_t a = regs[ip[1]], b = regs[ip[2]];
        if (__builtin_expect((a < A3_FIRST_TAG_BITS) & (b < A3_FIRST_TAG_BITS), 1)) {
            double d = a3_u64_to_f64(a) + 1.0;
            regs[ip[1]] = a3_f64_to_u64(d);
            if (d < a3_u64_to_f64(b)) { if (--budget == 0u) return 2; C_NEXT(ip + (int8_t)ip[3]); }
        }
        C_NEXT(ip + 4);
    }
    L_bad: return -(int32_t)(*ip) - 100;
#undef C_BINOP
#undef C_NEXT
}

/* Laser-powered `IBEX_LASER_ARITH_DISPATCH=1` computed-goto TU calling `dispatch_arith_laser.h`! */
int32_t ibex_arith_dispatch_laser(const uint8_t *code, uint64_t *regs, uint32_t budget, uint64_t *out_ret) {
    const uint8_t *ip = code;
    static void *const jt[256] = {
        [0 ... 255] = &&L_bad,
        [A3_OP_RET] = &&L_ret, [0x01u] = &&L_ret_undef, [A3_OP_MOV] = &&L_mov, [A3_OP_LOAD_ZERO] = &&L_load_zero,
        [A3_OP_LOAD_ONE] = &&L_load_one, [A3_OP_LOAD_I8] = &&L_load_i8,
        [A3_OP_LOAD_I16] = &&L_load_i16, [A3_OP_LOAD_I32] = &&L_load_i32,
        [A3_OP_ADD] = &&L_add, [A3_OP_ADD_N] = &&L_add, [A3_OP_SUB] = &&L_sub, [A3_OP_SUB_N] = &&L_sub,
        [A3_OP_MUL] = &&L_mul, [A3_OP_MUL_N] = &&L_mul, [A3_OP_DIV] = &&L_div, [A3_OP_DIV_N] = &&L_div,
        [A3_OP_MOD] = &&L_mod, [A3_OP_NEG] = &&L_neg,
        [A3_OP_BIT_AND] = &&L_band, [A3_OP_BIT_OR] = &&L_bor, [A3_OP_BIT_XOR] = &&L_bxor, [A3_OP_BIT_NOT] = &&L_bnot,
        [A3_OP_SHL] = &&L_shl, [A3_OP_SHR] = &&L_shr, [A3_OP_USHR] = &&L_ushr,
        [A3_OP_ADD_I8_N] = &&L_add_i8, [A3_OP_BIT_AND_I8_N] = &&L_band_i8,
        [A3_OP_SHL_I8] = &&L_shl_i8, [A3_OP_SHR_I8] = &&L_shr_i8, [A3_OP_USHR_I8] = &&L_ushr_i8,
        [A3_OP_BIT_AND_U16_N] = &&L_band_u16,
        [A3_OP_STRICT_EQ] = &&L_seq, [A3_OP_STRICT_NEQ] = &&L_sneq,
        [A3_OP_LT] = &&L_lt, [A3_OP_LE] = &&L_le, [A3_OP_GT] = &&L_gt, [A3_OP_GE] = &&L_ge,
        [A3_OP_JMP] = &&L_jmp, [A3_OP_JMP8] = &&L_jmp8,
        [A3_OP_JFALSE] = &&L_jfalse, [A3_OP_JFALSE8] = &&L_jfalse8,
        [A3_OP_JLESS] = &&L_jless, [A3_OP_JLESS_N] = &&L_jless,
        [A3_OP_JLESS8] = &&L_jless8, [A3_OP_JLESS_N8] = &&L_jless8,
        [A3_OP_JLE_N] = &&L_jle, [A3_OP_JLE_N8] = &&L_jle8,
        [A3_OP_INC_AND_JLESS_N] = &&L_inc_jless, [A3_OP_INC_AND_JLESS_N8] = &&L_inc_jless8,
        [0x03u] = &&L_load_undef, [0x04u] = &&L_load_null, [0x05u] = &&L_load_true, [0x06u] = &&L_load_false,
        [0x3Au] = &&L_jseq_i8, [0x3Bu] = &&L_jsneq_i8,
        [0x7Du] = &&L_jseq_i8_8, [0x7Eu] = &&L_jsneq_i8_8,
        [0x37u] = &&L_jseq, [0x38u] = &&L_jsneq,
        [0x7Au] = &&L_jseq8, [0x7Bu] = &&L_jsneq8,
    };
#define L_NEXT(n) do { ip = (n); goto *jt[*ip]; } while (0)
#define L_BIN(id_) do { \
    uint64_t _a = regs[ip[2]], _b = regs[ip[3]]; \
    ArithFastResult _lr = {0}; \
    (void)laser_arith_binop_fast((id_), _a, _b, &_lr); \
    regs[ip[1]] = __builtin_expect(_lr.handled == 1u, 1) ? _lr.value : a3_slow_stub((id_), _a, _b); \
    L_NEXT(ip + 4); \
} while (0)
#define L_UN(id_) do { \
    uint64_t _a = regs[ip[2]]; \
    ArithFastResult _lr = {0}; \
    (void)laser_arith_unop_fast((id_), _a, &_lr); \
    regs[ip[1]] = __builtin_expect(_lr.handled == 1u, 1) ? _lr.value : a3_slow_stub(20u + (id_), _a, 0u); \
    L_NEXT(ip + 3); \
} while (0)
#define L_IMM(id_, imm_, len_) do { \
    uint64_t _a = regs[ip[2]]; \
    ArithFastResult _lr = {0}; \
    (void)laser_arith_imm_fast((id_), _a, (imm_), &_lr); \
    if (__builtin_expect(_lr.handled == 1u, 1)) { \
        regs[ip[1]] = _lr.value; \
    } else { \
        regs[ip[1]] = a3_slow_stub(30u + (id_), _a, (uint64_t)(imm_)); \
    } \
    L_NEXT(ip + (len_)); \
} while (0)
#define L_CMP(id_) do { \
    uint64_t _a = regs[ip[2]], _b = regs[ip[3]]; \
    ArithFastResult _lr = {0}; \
    (void)laser_cmp_fast((id_), _a, _b, &_lr); \
    regs[ip[1]] = __builtin_expect(_lr.handled == 1u, 1) ? _lr.value : a3_slow_stub(40u + (id_), _a, _b); \
    L_NEXT(ip + 4); \
} while (0)
    goto *jt[*ip];
    L_ret: *out_ret = regs[ip[1]]; return 0;
    L_ret_undef: *out_ret = A3_ETAG_UNDEFINED; return 0;
    L_mov: regs[ip[1]] = regs[ip[2]]; L_NEXT(ip + 3);
    L_load_zero: regs[ip[1]] = 0u; L_NEXT(ip + 2);
    L_load_undef: regs[ip[1]] = A3_ETAG_UNDEFINED; L_NEXT(ip + 2);
    L_load_null: regs[ip[1]] = A3_ETAG_NULL; L_NEXT(ip + 2);
    L_load_true: regs[ip[1]] = A3_ETAG_TRUE; L_NEXT(ip + 2);
    L_load_false: regs[ip[1]] = A3_ETAG_FALSE; L_NEXT(ip + 2);
    L_load_one: regs[ip[1]] = UINT64_C(0x3ff0000000000000); L_NEXT(ip + 2);
    L_load_i8: regs[ip[1]] = a3_f64_to_u64((double)(int8_t)ip[2]); L_NEXT(ip + 3);
    L_load_i16: regs[ip[1]] = a3_f64_to_u64((double)a3_rd_i16(ip + 2)); L_NEXT(ip + 4);
    L_load_i32: regs[ip[1]] = a3_f64_to_u64((double)a3_rd_i32(ip + 2)); L_NEXT(ip + 6);
    L_add: L_BIN(0u);
    L_sub: L_BIN(1u);
    L_mul: L_BIN(2u);
    L_div: L_BIN(3u);
    L_mod: L_BIN(4u);
    L_neg: L_UN(0u);
    L_band: L_BIN(5u);
    L_bor: L_BIN(6u);
    L_bxor: L_BIN(7u);
    L_bnot: L_UN(1u);
    L_shl: L_BIN(8u);
    L_shr: L_BIN(9u);
    L_ushr: L_BIN(10u);
    L_add_i8: L_IMM(0u, (int32_t)(int8_t)ip[3], 4);
    L_band_i8: L_IMM(1u, (int32_t)(int8_t)ip[3], 4);
    L_shl_i8: L_IMM(2u, (int32_t)ip[3], 4);
    L_shr_i8: L_IMM(3u, (int32_t)ip[3], 4);
    L_ushr_i8: L_IMM(4u, (int32_t)ip[3], 4);
    L_band_u16: L_IMM(1u, (int32_t)(uint32_t)a3_rd_u16(ip + 3), 5);
    L_seq: L_CMP(4u);
    L_sneq: L_CMP(5u);
    L_lt: L_CMP(0u);
    L_le: L_CMP(1u);
    L_gt: L_CMP(2u);
    L_ge: L_CMP(3u);
    L_jmp: { int32_t r = a3_rd_i16(ip + 1); if (--budget == 0u) return 2; L_NEXT(ip + r); }
    L_jmp8: { int32_t r = (int8_t)ip[1]; if (--budget == 0u) return 2; L_NEXT(ip + r); }
    L_jfalse: { uint64_t c = regs[ip[1]]; if (c == A3_ETAG_FALSE || c == A3_ETAG_NULL || c == A3_ETAG_UNDEFINED || c == 0u) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 2)); } L_NEXT(ip + 4); }
    L_jfalse8: { uint64_t c = regs[ip[1]]; if (c == A3_ETAG_FALSE || c == A3_ETAG_NULL || c == A3_ETAG_UNDEFINED || c == 0u) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[2]); } L_NEXT(ip + 3); }
    L_jless: { if (a3_u64_to_f64(regs[ip[1]]) < a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 3)); } L_NEXT(ip + 5); }
    L_jless8: { if (a3_u64_to_f64(regs[ip[1]]) < a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[3]); } L_NEXT(ip + 4); }
    L_jle: { if (a3_u64_to_f64(regs[ip[1]]) <= a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 3)); } L_NEXT(ip + 5); }
    L_jle8: { if (a3_u64_to_f64(regs[ip[1]]) <= a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[3]); } L_NEXT(ip + 4); }
    L_jseq: { if (a3_u64_to_f64(regs[ip[1]]) == a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 3)); } L_NEXT(ip + 5); }
    L_jseq8: { if (a3_u64_to_f64(regs[ip[1]]) == a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[3]); } L_NEXT(ip + 4); }
    L_jsneq: { if (a3_u64_to_f64(regs[ip[1]]) != a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 3)); } L_NEXT(ip + 5); }
    L_jsneq8: { if (a3_u64_to_f64(regs[ip[1]]) != a3_u64_to_f64(regs[ip[2]])) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[3]); } L_NEXT(ip + 4); }
    L_jseq_i8: { if (a3_u64_to_f64(regs[ip[1]]) == (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 3)); } L_NEXT(ip + 5); }
    L_jseq_i8_8: { if (a3_u64_to_f64(regs[ip[1]]) == (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[3]); } L_NEXT(ip + 4); }
    L_jsneq_i8: { if (a3_u64_to_f64(regs[ip[1]]) != (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; L_NEXT(ip + a3_rd_i16(ip + 3)); } L_NEXT(ip + 5); }
    L_jsneq_i8_8: { if (a3_u64_to_f64(regs[ip[1]]) != (double)(int8_t)ip[2]) { if (--budget == 0u) return 2; L_NEXT(ip + (int8_t)ip[3]); } L_NEXT(ip + 4); }
    L_inc_jless: {
        IncJLessResult _jr = {0};
        (void)laser_inc_and_jless_n_fast(regs[ip[1]], regs[ip[2]], budget, &_jr);
        regs[ip[1]] = _jr.next_a;
        if (__builtin_expect(_jr.take_branch != 0u, 1)) {
            if (__builtin_expect(_jr.status == 2u, 0)) return 2;
            budget -= 1u;
            L_NEXT(ip + a3_rd_i16(ip + 3));
        }
        L_NEXT(ip + 5);
    }
    L_inc_jless8: {
        IncJLessResult _jr = {0};
        (void)laser_inc_and_jless_n_fast(regs[ip[1]], regs[ip[2]], budget, &_jr);
        regs[ip[1]] = _jr.next_a;
        if (__builtin_expect(_jr.take_branch != 0u, 1)) {
            if (__builtin_expect(_jr.status == 2u, 0)) return 2;
            budget -= 1u;
            L_NEXT(ip + (int8_t)ip[3]);
        }
        L_NEXT(ip + 4);
    }
    L_bad: return -(int32_t)(*ip) - 100;
#undef L_BIN
#undef L_UN
#undef L_IMM
#undef L_CMP
#undef L_NEXT
}
