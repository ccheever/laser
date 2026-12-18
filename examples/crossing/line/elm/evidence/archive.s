
native/lib.a(laser.group.o):	file format mach-o arm64

Disassembly of section __TEXT,__text:

0000000000000000 <ltmp0>:
       0: 92800009     	mov	x9, #-0x1               ; =-1
       4: 7144007f     	cmp	w3, #0x100, lsl #12     ; =0x100000
       8: 540009a8     	b.hi	0x13c <ltmp0+0x13c>
       c: 6b040068     	subs	w8, w3, w4
      10: 54000963     	b.lo	0x13c <ltmp0+0x13c>
      14: a9bf4ff4     	stp	x20, x19, [sp, #-0x10]!
      18: 34000604     	cbz	w4, 0xd8 <ltmp0+0xd8>
      1c: 51000489     	sub	w9, w4, #0x1
      20: b869584d     	ldr	w13, [x2, w9, uxtw #2]
      24: 6b08003f     	cmp	w1, w8
      28: 1a883030     	csel	w16, w1, w8, lo
      2c: 2a0503f1     	mov	w17, w5
      30: 7100221f     	cmp	w16, #0x8
      34: 540005e3     	b.lo	0xf0 <ltmp0+0xf0>
      38: 5280000f     	mov	w15, #0x0               ; =0
      3c: 2a0403e8     	mov	w8, w4
      40: 91004007     	add	x7, x0, #0x10
      44: 8b080848     	add	x8, x2, x8, lsl #2
      48: 91004113     	add	x19, x8, #0x10
      4c: aa1003f4     	mov	x20, x16
      50: 297e0ce1     	ldp	w1, w3, [x7, #-0x10]
      54: 297f24e5     	ldp	w5, w9, [x7, #-0x8]
      58: 29402cea     	ldp	w10, w11, [x7]
      5c: 294138ec     	ldp	w12, w14, [x7, #0x8]
      60: aa0d03e8     	mov	x8, x13
      64: 8b030023     	add	x3, x1, x3
      68: 8b0900a9     	add	x9, x5, x9
      6c: 8b010101     	add	x1, x8, x1
      70: 8b030103     	add	x3, x8, x3
      74: 8b050065     	add	x5, x3, x5
      78: 8b090069     	add	x9, x3, x9
      7c: aa0e03e8     	mov	x8, x14
      80: 8b0b014b     	add	x11, x10, x11
      84: 8b080188     	add	x8, x12, x8
      88: 8b0a012a     	add	x10, x9, x10
      8c: 8b0b012b     	add	x11, x9, x11
      90: 8b0c016c     	add	x12, x11, x12
      94: 8b080168     	add	x8, x11, x8
      98: eb11011f     	cmp	x8, x17
      9c: 540002c8     	b.hi	0xf4 <ltmp0+0xf4>
      a0: 910080e7     	add	x7, x7, #0x20
      a4: 293e0e61     	stp	w1, w3, [x19, #-0x10]
      a8: 293f2665     	stp	w5, w9, [x19, #-0x8]
      ac: 29002e6a     	stp	w10, w11, [x19]
      b0: 110021ef     	add	w15, w15, #0x8
      b4: 51002294     	sub	w20, w20, #0x8
      b8: 2901226c     	stp	w12, w8, [x19, #0x8]
      bc: 91008273     	add	x19, x19, #0x20
      c0: aa0803ed     	mov	x13, x8
      c4: 71001e9f     	cmp	w20, #0x7
      c8: 54fffc48     	b.hi	0x50 <ltmp0+0x50>
      cc: 121d720f     	and	w15, w16, #0xfffffff8
      d0: aa0803ed     	mov	x13, x8
      d4: 14000008     	b	0xf4 <ltmp0+0xf4>
      d8: d280000d     	mov	x13, #0x0               ; =0
      dc: 6b08003f     	cmp	w1, w8
      e0: 1a883030     	csel	w16, w1, w8, lo
      e4: 2a0503f1     	mov	w17, w5
      e8: 7100221f     	cmp	w16, #0x8
      ec: 54fffa62     	b.hs	0x38 <ltmp0+0x38>
      f0: 5280000f     	mov	w15, #0x0               ; =0
      f4: 6b1001ff     	cmp	w15, w16
      f8: 540001c2     	b.hs	0x130 <ltmp0+0x130>
      fc: 8b244848     	add	x8, x2, w4, uxtw #2
     100: 2a0f03ef     	mov	w15, w15
     104: b86f7809     	ldr	w9, [x0, x15, lsl #2]
     108: 8b0901a9     	add	x9, x13, x9
     10c: eb11013f     	cmp	x9, x17
     110: 54000108     	b.hi	0x130 <ltmp0+0x130>
     114: b82f7909     	str	w9, [x8, x15, lsl #2]
     118: 910005ef     	add	x15, x15, #0x1
     11c: aa0903ed     	mov	x13, x9
     120: eb0f021f     	cmp	x16, x15
     124: 54ffff01     	b.ne	0x104 <ltmp0+0x104>
     128: aa1003ef     	mov	x15, x16
     12c: aa0903ed     	mov	x13, x9
     130: 0b0401e8     	add	w8, w15, w4
     134: 8b0881a9     	add	x9, x13, x8, lsl #32
     138: a8c14ff4     	ldp	x20, x19, [sp], #0x10
     13c: f90000c9     	str	x9, [x6]
     140: 52800000     	mov	w0, #0x0                ; =0
     144: d65f03c0     	ret

0000000000000148 <_elm_hit>:
     148: 12800008     	mov	w8, #-0x1               ; =-1
     14c: 7144003f     	cmp	w1, #0x100, lsl #12     ; =0x100000
     150: 54000288     	b.hi	0x1a0 <_elm_hit+0x58>
     154: 6b01005f     	cmp	w2, w1
     158: 54000248     	b.hi	0x1a0 <_elm_hit+0x58>
     15c: 34000282     	cbz	w2, 0x1ac <_elm_hit+0x64>
     160: 51000449     	sub	w9, w2, #0x1
     164: b8695808     	ldr	w8, [x0, w9, uxtw #2]
     168: 6b03011f     	cmp	w8, w3
     16c: 54000289     	b.ls	0x1bc <_elm_hit+0x74>
     170: 52800008     	mov	w8, #0x0                ; =0
     174: 34000169     	cbz	w9, 0x1a0 <_elm_hit+0x58>
     178: 0b09010a     	add	w10, w8, w9
     17c: 53017d4a     	lsr	w10, w10, #1
     180: 6b02015f     	cmp	w10, w2
     184: 540000e2     	b.hs	0x1a0 <_elm_hit+0x58>
     188: b86a580b     	ldr	w11, [x0, w10, uxtw #2]
     18c: 6b03017f     	cmp	w11, w3
     190: 1a898149     	csel	w9, w10, w9, hi
     194: 1a8a8508     	csinc	w8, w8, w10, hi
     198: 6b09011f     	cmp	w8, w9
     19c: 54fffee3     	b.lo	0x178 <_elm_hit+0x30>
     1a0: b9000088     	str	w8, [x4]
     1a4: 52800000     	mov	w0, #0x0                ; =0
     1a8: d65f03c0     	ret
     1ac: 52800008     	mov	w8, #0x0                ; =0
     1b0: b9000088     	str	w8, [x4]
     1b4: 52800000     	mov	w0, #0x0                ; =0
     1b8: d65f03c0     	ret
     1bc: aa0203e8     	mov	x8, x2
     1c0: b9000088     	str	w8, [x4]
     1c4: 52800000     	mov	w0, #0x0                ; =0
     1c8: d65f03c0     	ret
