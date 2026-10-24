import Validator.Arm64.Exec

namespace Validator.Lower.IdentImage

-- @ref LLP 0002.003#34-producers — [inferred] words are the artifact; assembler output is evidence.
def words : List (BitVec 32) := [
  0x4f01e408, -- 000: movi v8.16b, #32
  0x4f00e529, -- 004: movi v9.16b, #9
  0x4f02e7ea, -- 008: movi v10.16b, #95
  0x4f03e40b, -- 012: movi v11.16b, #96
  0x4f03e76c, -- 016: movi v12.16b, #123
  0x4f01e5ed, -- 020: movi v13.16b, #47
  0x4f01e74e, -- 024: movi v14.16b, #58
  0x4f01e5af, -- 028: movi v15.16b, #45
  0xd2800205, -- 032: movz x5, #16
  0xf10040bf, -- 036: cmp x5, #16
  0x540001c1, -- 040: b.ne starts
  0x8b010006, -- 044: add x6, x0, x1
  0x3dc000c0, -- 048: ldr q0, [x6]
  0x6e288c02, -- 052: cmeq v2.16b, v0.16b, v8.16b
  0x6e298c03, -- 056: cmeq v3.16b, v0.16b, v9.16b
  0x4ea31c42, -- 060: orr v2.16b, v2.16b, v3.16b
  0x6e205842, -- 064: not v2.16b, v2.16b
  0x0f0c8458, -- 068: shrn v24.8b, v2.8h, #4
  0x9e660305, -- 072: fmov x5, d24
  0xdac000a5, -- 076: rbit x5, x5
  0xdac010a5, -- 080: clz x5, x5
  0xd342fca5, -- 084: lsr x5, x5, #2
  0x8b050021, -- 088: add x1, x1, x5
  0x17fffff2, -- 092: b spaceHead
  0x8b010006, -- 096: add x6, x0, x1
  0x394000c8, -- 100: ldrb w8, [x6]
  0xd2800009, -- 104: movz x9, #0
  0xf1017d1f, -- 108: cmp x8, #95
  0x54000061, -- 112: b.ne startAlpha
  0xd2800029, -- 116: movz x9, #1
  0x14000007, -- 120: b startsEnd
  0xd2800418, -- 124: movz x24, #32
  0xaa180108, -- 128: orr x8, x8, x24
  0xd1018508, -- 132: sub x8, x8, #97
  0xf100651f, -- 136: cmp x8, #25
  0x54000048, -- 140: b.hi startsEnd
  0xd2800029, -- 144: movz x9, #1
  0xf100013f, -- 148: cmp x9, #0
  0x540005a0, -- 152: b.eq return
  0xaa0103e7, -- 156: mov x7, x1
  0xd2800205, -- 160: movz x5, #16
  0xf10040bf, -- 164: cmp x5, #16
  0x540003c1, -- 168: b.ne emit
  0x8b010006, -- 172: add x6, x0, x1
  0x3dc000c0, -- 176: ldr q0, [x6]
  0x910004c6, -- 180: add x6, x6, #1
  0x3dc000c1, -- 184: ldr q1, [x6]
  0x4ea81c05, -- 188: orr v5.16b, v0.16b, v8.16b
  0x6e2b34a2, -- 192: cmhi v2.16b, v5.16b, v11.16b
  0x6e253583, -- 196: cmhi v3.16b, v12.16b, v5.16b
  0x4e231c42, -- 200: and v2.16b, v2.16b, v3.16b
  0x4ea81c25, -- 204: orr v5.16b, v1.16b, v8.16b
  0x6e2b34a6, -- 208: cmhi v6.16b, v5.16b, v11.16b
  0x6e253583, -- 212: cmhi v3.16b, v12.16b, v5.16b
  0x4e231cc6, -- 216: and v6.16b, v6.16b, v3.16b
  0x6e2d3403, -- 220: cmhi v3.16b, v0.16b, v13.16b
  0x6e2035c4, -- 224: cmhi v4.16b, v14.16b, v0.16b
  0x4e241c63, -- 228: and v3.16b, v3.16b, v4.16b
  0x4ea31c42, -- 232: orr v2.16b, v2.16b, v3.16b
  0x6e2a8c03, -- 236: cmeq v3.16b, v0.16b, v10.16b
  0x4ea31c42, -- 240: orr v2.16b, v2.16b, v3.16b
  0x6e2f8c03, -- 244: cmeq v3.16b, v0.16b, v15.16b
  0x4e261c63, -- 248: and v3.16b, v3.16b, v6.16b
  0x4ea31c42, -- 252: orr v2.16b, v2.16b, v3.16b
  0x6e205842, -- 256: not v2.16b, v2.16b
  0x0f0c8458, -- 260: shrn v24.8b, v2.8h, #4
  0x9e660305, -- 264: fmov x5, d24
  0xdac000a5, -- 268: rbit x5, x5
  0xdac010a5, -- 272: clz x5, x5
  0xd342fca5, -- 276: lsr x5, x5, #2
  0x8b050021, -- 280: add x1, x1, x5
  0x17ffffe2, -- 284: b identHead
  0xd3607c2b, -- 288: lsl x11, x1, #32
  0xaa07016b, -- 292: orr x11, x11, x7
  0xf900004b, -- 296: str x11, [x2]
  0xcb0400ea, -- 300: sub x10, x7, x4
  0x9100054a, -- 304: add x10, x10, #1
  0xd3585d4c, -- 308: lsl x12, x10, #40
  0xaa03018c, -- 312: orr x12, x12, x3
  0xd2c0002a, -- 316: movz x10, #1, lsl #32
  0xaa0a018c, -- 320: orr x12, x12, x10
  0x91002046, -- 324: add x6, x2, #8
  0xf90000cc, -- 328: str x12, [x6]
  0xd65f03c0] -- 332: ret

def intended : List Arm64.Instr := [
  .vecMovi 8 32 false,
  .vecMovi 9 9 false,
  .vecMovi 10 95 false,
  .vecMovi 11 96 false,
  .vecMovi 12 123 false,
  .vecMovi 13 47 false,
  .vecMovi 14 58 false,
  .vecMovi 15 45 false,
  .moveWide .x64 .movz 5 16 0,
  .addSub .x64 true true 31 5 (.imm 16),
  .branchCond 1 (BitVec.ofInt 64 56),
  .addSub .x64 false false 6 0 (.shifted 1 .lsl 0),
  .memory true .q 0 6 (.offset 0),
  .vecCompare .eq 2 0 (some 8),
  .vecCompare .eq 3 0 (some 9),
  .vecLogical .orr 2 2 3,
  .vecLogical .not 2 2 0,
  .vecShrn 24 2 4,
  .vecToGP .x64 64 5 24 0,
  .bit .x64 .rbit 5 5,
  .bit .x64 .clz 5 5,
  .bitfield .x64 false 5 5 2 63,
  .addSub .x64 false false 1 1 (.shifted 5 .lsl 0),
  .branch false (BitVec.ofInt 64 (-56)),
  .addSub .x64 false false 6 0 (.shifted 1 .lsl 0),
  .memory true .b 8 6 (.offset 0),
  .moveWide .x64 .movz 9 0 0,
  .addSub .x64 true true 31 8 (.imm 95),
  .branchCond 1 (BitVec.ofInt 64 12),
  .moveWide .x64 .movz 9 1 0,
  .branch false (BitVec.ofInt 64 28),
  .moveWide .x64 .movz 24 32 0,
  .logical .x64 .orr false 8 8 (.shifted 24 .lsl 0),
  .addSub .x64 true false 8 8 (.imm 97),
  .addSub .x64 true true 31 8 (.imm 25),
  .branchCond 8 (BitVec.ofInt 64 8),
  .moveWide .x64 .movz 9 1 0,
  .addSub .x64 true true 31 9 (.imm 0),
  .branchCond 0 (BitVec.ofInt 64 180),
  .logical .x64 .orr false 7 31 (.shifted 1 .lsl 0),
  .moveWide .x64 .movz 5 16 0,
  .addSub .x64 true true 31 5 (.imm 16),
  .branchCond 1 (BitVec.ofInt 64 120),
  .addSub .x64 false false 6 0 (.shifted 1 .lsl 0),
  .memory true .q 0 6 (.offset 0),
  .addSub .x64 false false 6 6 (.imm 1),
  .memory true .q 1 6 (.offset 0),
  .vecLogical .orr 5 0 8,
  .vecCompare .hi 2 5 (some 11),
  .vecCompare .hi 3 12 (some 5),
  .vecLogical .and 2 2 3,
  .vecLogical .orr 5 1 8,
  .vecCompare .hi 6 5 (some 11),
  .vecCompare .hi 3 12 (some 5),
  .vecLogical .and 6 6 3,
  .vecCompare .hi 3 0 (some 13),
  .vecCompare .hi 4 14 (some 0),
  .vecLogical .and 3 3 4,
  .vecLogical .orr 2 2 3,
  .vecCompare .eq 3 0 (some 10),
  .vecLogical .orr 2 2 3,
  .vecCompare .eq 3 0 (some 15),
  .vecLogical .and 3 3 6,
  .vecLogical .orr 2 2 3,
  .vecLogical .not 2 2 0,
  .vecShrn 24 2 4,
  .vecToGP .x64 64 5 24 0,
  .bit .x64 .rbit 5 5,
  .bit .x64 .clz 5 5,
  .bitfield .x64 false 5 5 2 63,
  .addSub .x64 false false 1 1 (.shifted 5 .lsl 0),
  .branch false (BitVec.ofInt 64 (-120)),
  .bitfield .x64 false 11 1 32 31,
  .logical .x64 .orr false 11 11 (.shifted 7 .lsl 0),
  .memory false .x 11 2 (.offset 0),
  .addSub .x64 true false 10 7 (.shifted 4 .lsl 0),
  .addSub .x64 false false 10 10 (.imm 1),
  .bitfield .x64 false 12 10 24 23,
  .logical .x64 .orr false 12 12 (.shifted 3 .lsl 0),
  .moveWide .x64 .movz 10 1 32,
  .logical .x64 .orr false 12 12 (.shifted 10 .lsl 0),
  .addSub .x64 false false 6 2 (.imm 8),
  .memory false .x 12 6 (.offset 0),
  .branchReg 30 true]

def constantsOffset : Nat := 0
def spaceInitOffset : Nat := 32
def spaceHeadOffset : Nat := 36
def spaceBodyOffset : Nat := 44
def spaceBackOffset : Nat := 92
def startsOffset : Nat := 96
def startAlphaOffset : Nat := 124
def startsEndOffset : Nat := 148
def identHeadOffset : Nat := 164
def identBodyOffset : Nat := 172
def identBackOffset : Nat := 284
def emitOffset : Nat := 288
def returnOffset : Nat := 332
def endOffset : Nat := 336

set_option maxRecDepth 8192 in
set_option maxHeartbeats 4000000 in
theorem decodes : words.map Arm64.decode = intended.map some := by decide

theorem all_decode : ∀ w ∈ words, Arm64.decode w ≠ none := by
  intro w hw
  have h : none ∉ words.map Arm64.decode := by rw [decodes]; simp
  intro hn
  exact h (hn ▸ List.mem_map.mpr ⟨w, hw, rfl⟩)

#print axioms decodes
#print axioms all_decode

end Validator.Lower.IdentImage
