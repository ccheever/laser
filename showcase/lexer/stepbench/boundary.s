// @ref LLP 0002.003#112-registered-bars — equal host boundary, including private-ABI preservation
.text
.p2align 2
.macro wrapper name, target, private
.globl \name
\name:
    stp x29, x30, [sp, #-96]!
    mov x29, sp
    str x24, [sp, #16]
    stp d8, d9, [sp, #32]
    stp d10, d11, [sp, #48]
    stp d12, d13, [sp, #64]
    stp d14, d15, [sp, #80]
    // Apple's C ABI leaves the high half of a u32 argument unspecified;
    // the proved entry requires x3 = zero-extended line. Do this for all arms.
    mov w3, w3
    bl \target
.if \private
    mov x0, x1
    mov x1, x9
.else
    mov x0, x0
    mov x1, x1
.endif
    ldp d14, d15, [sp, #80]
    ldp d12, d13, [sp, #64]
    ldp d10, d11, [sp, #48]
    ldp d8, d9, [sp, #32]
    ldr x24, [sp, #16]
    ldp x29, x30, [sp], #96
    ret
.endm
wrapper _stepbench_proved1, _ident_step_image, 1
wrapper _stepbench_proved2, _laser_ident_step2, 1
wrapper _stepbench_armb, _stepbench_armb_body, 0
wrapper _stepbench_empty, Lempty, 0
Lempty:
    mov x0, x1
    mov x1, #0
    ret
