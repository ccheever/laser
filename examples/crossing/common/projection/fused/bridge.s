// @ref LLP 0049.017.014#register-returns
// The calling thread already holds P's lock. Darwin arm64, no veneer.
// p_store *, p_lease (two words), word offset, destination.
.text
.p2align 4
.globl _copy_word_locked
_copy_word_locked:
	mov x15,x4
	mov x16,x30
	mov w14,w3
	mov x4,x2
	mov x3,x1
	ldr x2,[x0,#64]
	ldr x5,[x0,#104]
	ldr x7,[x0,#112]
	ldr w10,[x0,#132]
	ldr x11,[x0,#120]
	ldr w12,[x0,#140]
	lsr w12,w12,#2
	ldr w13,[x0,#136]
	lsr w13,w13,#2
	ldr w1,[x0,#128]
	mov w6,w1
	ldr x0,[x0,#96]
	bl _checked_read_word
	mov x30,x16
	tbnz x0,#32,Lmiss
	str w0,[x15]
	mov w0,#1
	ret
Lmiss:
	mov w0,#0
	ret
