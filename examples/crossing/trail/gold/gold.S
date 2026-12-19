// FINAL ENTRY: forward word layout, XOR mask 0.
// Darwin arm64 C ABI. Zero stack, no calls, no retained state.
// x9 always points one word past the live prefix. Fast feed is selected
// only when capacity-used >= input length, proving all appends will fit.
// Its two-input schedule preserves every append store, including one
// immediately followed by a removal. The tail reloads only a live top.
// Slow feed checks capacity after comparing against the live top, so a
// full-capacity removal can succeed. w7 counts unconsumed inputs.
// Fare starts its sum at used, then adds the low bytes with bounded
// 16-word and 4-word vector loads and a 0..3-word scalar tail.
.text
.p2align 4
.globl _gold_feed
_gold_feed:
    mov w1, w1
    mov w3, w3
    mov w4, w4
    mov w6, #1048576
    cmp w3, w6
    b.hi Lfeed_bad
    cmp w4, w3
    b.hi Lfeed_bad
    mov w7, w1
    add x9, x2, w4, uxtw #2
    cbz w7, Lfeed_done
    sub w6, w3, w4
    cmp w6, w1
    b.lo Lfeed_slow_start
    lsr w14, w1, #1
    and w15, w1, #1
    cbz w14, Lfeed_fast_tail
    cbz w4, Lfeed_fast_empty_a
    ldr w10, [x9, #-4]
Lfeed_fast_a:
    ldr w11, [x0], #4
    cmp w11, w10
    b.eq Lfeed_fast_pop_a
Lfeed_fast_append_a:
    str w11, [x9], #4
Lfeed_fast_b:
    ldr w10, [x0], #4
    cmp w10, w11
    b.eq Lfeed_fast_pop_b
Lfeed_fast_append_b:
    str w10, [x9], #4
    subs w14, w14, #1
    b.ne Lfeed_fast_a
    b Lfeed_fast_tail
Lfeed_fast_pop_a:
    sub x9, x9, #4
    cmp x9, x2
    b.eq Lfeed_fast_empty_b
    ldr w11, [x9, #-4]
    b Lfeed_fast_b
Lfeed_fast_pop_b:
    sub x9, x9, #4
    subs w14, w14, #1
    b.eq Lfeed_fast_tail
    cmp x9, x2
    b.eq Lfeed_fast_empty_a
    ldr w10, [x9, #-4]
    b Lfeed_fast_a
Lfeed_fast_empty_a:
    ldr w11, [x0], #4
    b Lfeed_fast_append_a
Lfeed_fast_empty_b:
    ldr w10, [x0], #4
    b Lfeed_fast_append_b
Lfeed_fast_tail:
    mov w6, w1
    cbz w15, Lfeed_pack
    ldr w11, [x0]
    cmp x9, x2
    b.eq Lfeed_fast_tail_append
    ldr w10, [x9, #-4]
    cmp w11, w10
    b.eq Lfeed_fast_tail_pop
Lfeed_fast_tail_append:
    str w11, [x9], #4
    b Lfeed_pack
Lfeed_fast_tail_pop:
    sub x9, x9, #4
    b Lfeed_pack
Lfeed_slow_start:
    add x12, x2, w3, uxtw #2
    cbz w4, Lfeed_empty
    ldr w10, [x9, #-4]
Lfeed_loop:
    ldr w11, [x0], #4
    cmp w11, w10
    b.eq Lfeed_pop
Lfeed_append:
    cmp x9, x12
    b.eq Lfeed_done
    str w11, [x9], #4
    mov w10, w11
    subs w7, w7, #1
    b.ne Lfeed_loop
    b Lfeed_done
Lfeed_pop:
    sub x9, x9, #4
    subs w7, w7, #1
    b.eq Lfeed_done
    cmp x9, x2
    b.eq Lfeed_empty
    ldr w10, [x9, #-4]
    b Lfeed_loop
Lfeed_empty:
    ldr w11, [x0], #4
    b Lfeed_append
Lfeed_done:
    sub w6, w1, w7
Lfeed_pack:
    sub x4, x9, x2
    lsr x4, x4, #2
    orr x6, x4, x6, lsl #32
    str x6, [x5]
    mov w0, #0
    ret
Lfeed_bad:
    mov x6, #-1
    str x6, [x5]
    mov w0, #0
    ret

.p2align 4
.globl _gold_fare
_gold_fare:
    mov w1, w1
    mov w2, w2
    mov w4, #1048576
    cmp w1, w4
    b.hi Lfare_bad
    cmp w2, w1
    b.hi Lfare_bad
    mov w4, w2
    cbz w2, Lfare_done
    cmp w2, #4
    b.lo Lfare_scalar
    movi v0.4s, #0
    movi v4.4s, #255
    cmp w2, #16
    b.lo Lfare_four
Lfare_vec:
    ldp q5, q6, [x0]
    ldp q7, q16, [x0, #32]
    and v5.16b, v5.16b, v4.16b
    and v6.16b, v6.16b, v4.16b
    and v7.16b, v7.16b, v4.16b
    and v16.16b, v16.16b, v4.16b
    add v5.4s, v5.4s, v6.4s
    add v7.4s, v7.4s, v16.4s
    add v5.4s, v5.4s, v7.4s
    add v0.4s, v0.4s, v5.4s
    add x0, x0, #64
    sub w2, w2, #16
    cmp w2, #16
    b.hs Lfare_vec
    cmp w2, #4
    b.lo Lfare_reduce
Lfare_four:
    ldr q5, [x0], #16
    and v5.16b, v5.16b, v4.16b
    add v0.4s, v0.4s, v5.4s
    sub w2, w2, #4
    cmp w2, #4
    b.hs Lfare_four
Lfare_reduce:
    addv s0, v0.4s
    fmov w5, s0
    add w4, w4, w5
    cbz w2, Lfare_done
Lfare_scalar:
    ldr w5, [x0], #4
    and w5, w5, #255
    add w4, w4, w5
    subs w2, w2, #1
    b.ne Lfare_scalar
Lfare_done:
    str w4, [x3]
    mov w0, #0
    ret
Lfare_bad:
    mov w4, #-1
    str w4, [x3]
    mov w0, #0
    ret
