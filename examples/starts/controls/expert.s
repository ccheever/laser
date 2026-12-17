.text
.p2align 4
.globl _expert_carry
_expert_carry:
    cmp w1, w3
    b.ne Lcarry_bad
    cmp w1, w5
    b.ne Lcarry_bad
    cmp w1, w7
    b.ne Lcarry_bad
    tst w1, #3
    b.ne Lcarry_bad
    cbz w1, Lcarry_done
    movi v2.2d, #0
    movi v3.2d, #0
    add x0, x0, w1, uxtw #3
    add x2, x2, w1, uxtw #3
    add x4, x4, w1, uxtw #3
    add x6, x6, w1, uxtw #3
    // The first row has zero carries; defs need not be read.
    ldp q0, q1, [x2, #-32]!
    stp q2, q3, [x6, #-32]!
    stp q0, q1, [x4, #-32]!
    sub x0, x0, #32
    subs w1, w1, #4
    b.eq Lcarry_done
.p2align 4
Lcarry_loop:
    ldp q2, q3, [x0, #-32]!
    ldp q4, q5, [x2, #-32]!
    bic v0.16b, v0.16b, v2.16b
    bic v1.16b, v1.16b, v3.16b
    stp q0, q1, [x6, #-32]!
    orr v0.16b, v0.16b, v4.16b
    orr v1.16b, v1.16b, v5.16b
    stp q0, q1, [x4, #-32]!
    subs w1, w1, #4
    b.ne Lcarry_loop
Lcarry_done:
    mov x0, #1
    ret
Lcarry_bad:
    mov x0, #0
    ret

.p2align 4
.globl _expert_unfold
_expert_unfold:
    cmp w1, #1
    b.ls Lunfold_done
    ldr x9, [x0], #8
    sub w1, w1, #1
    cmp w1, #4
    b.lo Lunfold_tail
.p2align 4
Lunfold_four:
    ldp x10, x11, [x0]
    ldp x12, x13, [x0, #16]
    cbz x10, Lunfold_bad
    eor x9, x9, x10
    str x9, [x0], #8
    cbz x11, Lunfold_bad
    eor x9, x9, x11
    str x9, [x0], #8
    cbz x12, Lunfold_bad
    eor x9, x9, x12
    str x9, [x0], #8
    cbz x13, Lunfold_bad
    eor x9, x9, x13
    str x9, [x0], #8
    sub w1, w1, #4
    cmp w1, #4
    b.hs Lunfold_four
Lunfold_tail:
    cbz w1, Lunfold_done
Lunfold_one:
    ldr x10, [x0]
    cbz x10, Lunfold_bad
    eor x9, x9, x10
    str x9, [x0], #8
    subs w1, w1, #1
    b.ne Lunfold_one
Lunfold_done:
    mov x0, #1
    ret
Lunfold_bad:
    mov x0, #0
    ret

.p2align 4
.globl _expert_compose
_expert_compose:
    cbz w1, Lcompose_bad
    stp x29, x30, [sp, #-32]!
    stp x19, x20, [sp, #16]
    mov x29, sp
    mov x19, x2
    mov w20, w3
    mov x6, x4
    mov w7, w5
    mov x4, x2
    mov w5, w3
    add x2, x0, #8
    sub w1, w1, #1
    mov w3, w1
    bl _expert_carry
    cbz x0, Lcompose_fail
    mov x0, x19
    mov w1, w20
    ldp x19, x20, [sp, #16]
    ldp x29, x30, [sp], #32
    b _expert_unfold
Lcompose_fail:
    ldp x19, x20, [sp, #16]
    ldp x29, x30, [sp], #32
Lcompose_bad:
    mov x0, #2
    ret

.p2align 4
.globl _expert_accumulate
_expert_accumulate:
    cmp w1, w3
    b.ne Lacc_bad
    mov w8, w1
    mov x1, #0
    cmp w8, #2
    b.lo Lacc_tail
.p2align 4
Lacc_pair:
    ldp w9, w10, [x0], #8
    ldp x11, x12, [x2], #16
    cmp w9, w5
    b.hs Lacc_return
    ldr x13, [x4, x9, lsl #3]
    add x13, x13, x11
    str x13, [x4, x9, lsl #3]
    add x1, x1, #1
    cmp w10, w5
    b.hs Lacc_return
    ldr x13, [x4, x10, lsl #3]
    add x13, x13, x12
    str x13, [x4, x10, lsl #3]
    add x1, x1, #1
    sub w8, w8, #2
    cmp w8, #2
    b.hs Lacc_pair
Lacc_tail:
    cbz w8, Lacc_return
    ldr w9, [x0]
    cmp w9, w5
    b.hs Lacc_return
    ldr x11, [x2]
    ldr x13, [x4, x9, lsl #3]
    add x13, x13, x11
    str x13, [x4, x9, lsl #3]
    add x1, x1, #1
Lacc_return:
    mov x0, x1
    ret
Lacc_bad:
    mov x0, #-1
    ret

// solve's five stack slots are pointer/count/pointer/count/limit.
.p2align 4
.globl _expert_solve
_expert_solve:
    ldr x8, [sp]
    ldr w9, [sp, #8]
    ldr x10, [sp, #16]
    ldr w11, [sp, #24]
    ldr x12, [sp, #32]
    cmp w1, w5
    b.ne Lsolve_bad_early
    cmp w1, w7
    b.ne Lsolve_bad_early
    cmp w1, w9
    b.ne Lsolve_bad_early
    cmp w1, w11
    b.ne Lsolve_bad_early
    tst w1, #3
    b.ne Lsolve_bad_early
    tst w3, #1
    b.ne Lsolve_bad_early
    cmn x12, #1
    b.eq Lsolve_bad_early
    stp x29, x30, [sp, #-96]!
    stp x19, x20, [sp, #16]
    stp x21, x22, [sp, #32]
    stp x23, x24, [sp, #48]
    stp x25, x26, [sp, #64]
    stp x27, x28, [sp, #80]
    mov x29, sp
    mov x19, x0
    mov x20, x2
    mov x21, x4
    mov x22, x6
    mov x23, x8
    mov x24, x10
    mov w25, w1
    mov x26, x12
    mov x12, x19
    mov w13, w25
    mov w14, #0
    cbz w13, Lsolve_geom_done
Lsolve_validate_row:
    ldp w8, w9, [x12]
    ldp w10, w11, [x12, #8]
    cmn w8, #1
    b.eq Lsolve_valid_succ1
    tst w8, #3
    b.ne Lsolve_bad
    cmp w8, w25
    b.hs Lsolve_bad
Lsolve_valid_succ1:
    cmn w9, #1
    b.eq Lsolve_valid_succ2
    tst w9, #3
    b.ne Lsolve_bad
    cmp w9, w25
    b.hs Lsolve_bad
Lsolve_valid_succ2:
    cmp w10, w14
    b.ne Lsolve_bad
    cmp w11, w10
    b.lo Lsolve_bad
    cmp w11, w3
    b.hi Lsolve_bad
    tst w11, #1
    b.ne Lsolve_bad
    mov w14, w11
    add x12, x12, #16
    subs w13, w13, #4
    b.ne Lsolve_validate_row
Lsolve_geom_done:
    cmp w14, w3
    b.ne Lsolve_bad
    mov x12, x20
    mov w13, w3
    cbz w13, Lsolve_validate_edits
Lsolve_validate_edge:
    ldr w8, [x12], #8
    tst w8, #3
    b.ne Lsolve_bad
    cmp w8, w25
    b.hs Lsolve_bad
    subs w13, w13, #2
    b.ne Lsolve_validate_edge
Lsolve_validate_edits:
    movi v0.2d, #0
    mov x12, x23
    mov x13, x24
    mov w14, w25
    cbz w14, Lsolve_validated
Lsolve_zero_loop:
    ldp q1, q2, [x12], #32
    ldp q3, q4, [x13], #32
    orr v1.16b, v1.16b, v2.16b
    orr v3.16b, v3.16b, v4.16b
    orr v0.16b, v0.16b, v1.16b
    orr v0.16b, v0.16b, v3.16b
    subs w14, w14, #4
    b.ne Lsolve_zero_loop
    umaxv b0, v0.16b
    umov w8, v0.b[0]
    cbnz w8, Lsolve_bad
Lsolve_validated:
    cbz x26, Lsolve_exhausted
    mov x27, #0
    // Lane bit offsets for vector generation of an edge's kill mask.
    movi v16.2d, #0
    mov x8, #64
    mov v16.d[1], x8
    mov x8, #128
    dup v17.2d, x8
    mov x8, #192
    mov v17.d[1], x8
    mov x8, #1
    dup v18.2d, x8
Lsolve_pass:
    movi v20.2d, #0
    mov x12, x25
    cbz x12, Lsolve_pass_done
.p2align 4
Lsolve_row:
    sub x12, x12, #4
    add x13, x19, x12, lsl #2
    ldp w8, w9, [x13]
    ldp w10, w11, [x13, #8]
    movi v0.2d, #0
    movi v1.2d, #0
    cmn w8, #1
    b.eq Lsolve_succ1_done
    add x13, x23, x8, lsl #3
    ldp q0, q1, [x13]
Lsolve_succ1_done:
    cmn w9, #1
    b.eq Lsolve_succ2_done
    add x13, x23, x9, lsl #3
    ldp q2, q3, [x13]
    orr v0.16b, v0.16b, v2.16b
    orr v1.16b, v1.16b, v3.16b
Lsolve_succ2_done:
    add x13, x21, x12, lsl #3
    ldp q2, q3, [x13]
    bic v0.16b, v0.16b, v2.16b
    bic v1.16b, v1.16b, v3.16b
    cmp w10, w11
    b.eq Lsolve_edges_done
    add x14, x20, x10, lsl #2
    add x15, x20, x11, lsl #2
Lsolve_edge:
    ldp w8, w9, [x14], #8
    add x13, x23, x8, lsl #3
    ldp q4, q5, [x13]
    cmp w9, #256
    b.hs Lsolve_edge_no_kill
    dup v6.2d, x9
    sub v7.2d, v6.2d, v16.2d
    sub v6.2d, v6.2d, v17.2d
    ushl v7.2d, v18.2d, v7.2d
    ushl v6.2d, v18.2d, v6.2d
    bic v4.16b, v4.16b, v7.16b
    bic v5.16b, v5.16b, v6.16b
Lsolve_edge_no_kill:
    orr v0.16b, v0.16b, v4.16b
    orr v1.16b, v1.16b, v5.16b
    cmp x14, x15
    b.ne Lsolve_edge
Lsolve_edges_done:
    add x13, x24, x12, lsl #3
    ldp q2, q3, [x13]
    eor v2.16b, v2.16b, v0.16b
    eor v3.16b, v3.16b, v1.16b
    stp q0, q1, [x13]
    orr v20.16b, v20.16b, v2.16b
    orr v20.16b, v20.16b, v3.16b
    add x13, x22, x12, lsl #3
    ldp q4, q5, [x13]
    orr v0.16b, v0.16b, v4.16b
    orr v1.16b, v1.16b, v5.16b
    add x13, x23, x12, lsl #3
    ldp q2, q3, [x13]
    eor v2.16b, v2.16b, v0.16b
    eor v3.16b, v3.16b, v1.16b
    stp q0, q1, [x13]
    orr v20.16b, v20.16b, v2.16b
    orr v20.16b, v20.16b, v3.16b
    cbnz x12, Lsolve_row
Lsolve_pass_done:
    add x27, x27, #1
    umaxv b0, v20.16b
    umov w8, v0.b[0]
    cbz w8, Lsolve_converged
    cmp x27, x26
    b.lo Lsolve_pass
Lsolve_exhausted:
    mov x0, #0
    b Lsolve_return
Lsolve_converged:
    mov x0, x27
    b Lsolve_return
Lsolve_bad:
    mov x0, #-1
Lsolve_return:
    ldp x19, x20, [sp, #16]
    ldp x21, x22, [sp, #32]
    ldp x23, x24, [sp, #48]
    ldp x25, x26, [sp, #64]
    ldp x27, x28, [sp, #80]
    ldp x29, x30, [sp], #96
    ret
Lsolve_bad_early:
    mov x0, #-1
    ret
