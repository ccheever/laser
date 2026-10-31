// [observed] Quote-only adjacent stages, from the frozen exact binaries.
// @ref LLP 0002.003#34-producers — diagnostic execution is not a proof.
.section __TEXT,__text,regular,pure_instructions
.p2align 2
.globl _shape_image
_shape_image:
.incbin "../showcase/lexer/arm-d/experiments/raw/dscan/dscan-ident.bin"
.p2align 2
.globl _variant_image
_variant_image:
.incbin "raw/dscan-all.bin",0,304
.long 0xeb0901bf
.incbin "raw/dscan-all.bin",308,17132
.zero 64
.incbin "raw/dscan-all.bin",17504,6916
