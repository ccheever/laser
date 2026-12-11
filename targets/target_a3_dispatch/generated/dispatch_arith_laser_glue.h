/*
 * Milestone A3 (`LLP 0014 §2`): Computed-goto arithmetic dispatch glue (`IBEX_LASER_ARITH_DISPATCH=1`)
 * calling Laser-generated `static LASER_ALWAYS_INLINE` handlers in `dispatch_arith_laser.h`.
 *
 * Non-escaping slow-path discipline (`Fable Pass 2 #5`):
 * - All hot interpreter locals (`ip`, `regs`, `budget`) stay scalar locals in the dispatch TU
 *   with ZERO escaping context pointer passed to slow paths!
 * - Laser handlers are 100% `no_gc`, `no_alloc`, `no_trap` (`0 LASER_TRAP_*` sites!).
 *
 * @ref LLP 0014#milestone-a3-last--scoped-cleanly--header-inlined-no_gc-arithmetic-dispatch-slice-for-ibex-vm — A3 glue
 */

#ifndef IBEX_DISPATCH_ARITH_LASER_GLUE_H
#define IBEX_DISPATCH_ARITH_LASER_GLUE_H

#include "dispatch_arith_laser.h"

#define LASER_NUM_BINOP(op_id_, slow_fn_) \
    do { \
        uint64_t _la = regs[ip[2]], _lb = regs[ip[3]]; \
        ArithFastResult _lr = {0}; \
        (void)laser_arith_binop_fast((op_id_), _la, _lb, &_lr); \
        if (__builtin_expect(_lr.handled == 1u, 1)) { \
            regs[ip[1]] = _lr.value; \
        } else { \
            PREP_SLOW(); \
            uint64_t _r = slow_fn_(vm, (op_id_), _la, _lb); \
            CHECK_SLOW_STATUS(); \
            regs[ip[1]] = _r; \
        } \
        NEXT_AT(ip + 4); \
    } while (0)

#define LASER_NUM_UNOP(op_id_, slow_fn_) \
    do { \
        uint64_t _la = regs[ip[2]]; \
        ArithFastResult _lr = {0}; \
        (void)laser_arith_unop_fast((op_id_), _la, &_lr); \
        if (__builtin_expect(_lr.handled == 1u, 1)) { \
            regs[ip[1]] = _lr.value; \
        } else { \
            PREP_SLOW(); \
            uint64_t _r = slow_fn_(vm, (op_id_), _la); \
            CHECK_SLOW_STATUS(); \
            regs[ip[1]] = _r; \
        } \
        NEXT_AT(ip + 3); \
    } while (0)

#define LASER_CMP_OP(cmp_id_, slow_fn_, op_len_) \
    do { \
        uint64_t _la = regs[ip[2]], _lb = regs[ip[3]]; \
        ArithFastResult _lr = {0}; \
        (void)laser_cmp_fast((cmp_id_), _la, _lb, &_lr); \
        if (__builtin_expect(_lr.handled == 1u, 1)) { \
            regs[ip[1]] = _lr.value; \
        } else { \
            PREP_SLOW(); \
            uint32_t _r = slow_fn_(vm, _la, _lb); \
            CHECK_SLOW_STATUS(); \
            regs[ip[1]] = ETAG_BOOL | _r; \
        } \
        NEXT_AT(ip + (op_len_)); \
    } while (0)

#define LASER_INC_AND_JLESS_N(rel_expr_, op_len_) \
    do { \
        uint64_t _la = regs[ip[1]], _lb = regs[ip[2]]; \
        IncJLessResult _jr = {0}; \
        (void)laser_inc_and_jless_n_fast(_la, _lb, budget, &_jr); \
        if (__builtin_expect(_jr.status != 0u, 1)) { \
            regs[ip[1]] = _jr.next_a; \
            if (_jr.take_branch != 0u) { \
                const uint8_t *_tgt = ip + (rel_expr_); \
                if (__builtin_expect(_jr.status == 2u, 0)) { REFILL_BUDGET_AT(_tgt); } \
                budget -= 1u; \
                NEXT_AT(_tgt); \
            } \
            NEXT_AT(ip + (op_len_)); \
        } \
        sh_rel = (rel_expr_); sh_next = ip + (op_len_); goto L_inc_and_jless_n_body; \
    } while (0)

#endif /* IBEX_DISPATCH_ARITH_LASER_GLUE_H */
