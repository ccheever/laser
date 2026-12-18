// @ref LLP 0049.016.002#revision-before-blind-edits — structural
// counterexamples. The length guard establishes even counts.
.text
.globl _fused_apply
_fused_apply:
    cmp w1, w3
    b.ne Lbad1
    tbnz w1, #0, Lbad1
    cbz w1, Lend1
    dup v1.2d, x4
    dup v3.2d, x5
Lfused:
    mov v2.16b, v3.16b
    ldr q0, [x0], #16
    add v4.4s, v1.4s, v0.4s
    eor v2.16b, v2.16b, v4.16b
    str q2, [x2], #16
    subs w3, w3, #2
    b.ne Lfused
    b Lend1
Lbad1:
    mov w1, wzr
Lend1:
    str w1, [x6]
    mov w0, wzr
    ret

.globl _twice_apply
_twice_apply:
    cmp w1, w3
    b.ne Lbad2
    tbnz w1, #0, Lbad2
    dup v1.2d, x4
    dup v2.2d, x5
    lsr w3, w1, #2
    cbz w3, Lrest
Ltwice:
    ldp q0, q3, [x0], #32
    add v0.4s, v0.4s, v1.4s
    add v3.4s, v3.4s, v1.4s
    eor v0.16b, v0.16b, v2.16b
    eor v3.16b, v3.16b, v2.16b
    stp q0, q3, [x2], #32
    subs w3, w3, #1
    b.ne Ltwice
Lrest:
    tbz w1, #1, Lend2
    ldr q0, [x0]
    add v0.4s, v0.4s, v1.4s
    eor v0.16b, v0.16b, v2.16b
    str q0, [x2]
    b Lend2
Lbad2:
    mov w1, wzr
Lend2:
    str w1, [x6]
    mov w0, wzr
    ret
