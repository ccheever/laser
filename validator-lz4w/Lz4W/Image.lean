import Validator.Arm64.Decode

/-! [observed] Generated from the assembled decode.s by check_image.py --generate.
Image SHA-256: 0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — freeze the measured 250 words.
-/
namespace Lz4W.Image
open Validator
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def words : List (BitVec 32) := [
  0xd2a8000c,
  0xeb0c003f,
  0x54001d08,
  0xeb0c007f,
  0x54001cc8,
  0xb4001ca1,
  0xb4001de3,
  0xaa0203e4,
  0xaa0203e5,
  0xd1004430,
  0xf100443f,
  0x9a9f2210,
  0x8b100010,
  0xd1008071,
  0xf100807f,
  0x9a9f2231,
  0x8b110051,
  0x8b010001,
  0x8b030043,
  0x38401406,
  0x53047cc7,
  0x71003cff,
  0x540003c0,
  0xeb10001f,
  0xfa519042,
  0x540004e2,
  0x3dc00000,
  0x3d800040,
  0x8b070000,
  0x8b070042,
  0x78402408,
  0xcb04004c,
  0xeb0c011f,
  0xfa409904,
  0x54001900,
  0xcb080049,
  0x92400cc7,
  0xaa0203e5,
  0x71003cff,
  0x54000a80,
  0x910010e7,
  0x8b07004a,
  0x7100211f,
  0x54000da3,
  0xf940012c,
  0xf900004c,
  0xf940052d,
  0xf900044d,
  0x7940212c,
  0x7900204c,
  0xaa0a03e2,
  0x17ffffe0,
  0xcb02006d,
  0xeb01001f,
  0x54001682,
  0x3840140c,
  0xcb0701ae,
  0xeb0d00ff,
  0x54001608,
  0xeb0e019f,
  0x540015c8,
  0x8b0c00e7,
  0x7103fd9f,
  0x54fffec0,
  0xcb00002c,
  0xeb0c00ff,
  0x54001508,
  0xcb02006d,
  0xeb0d00ff,
  0x540014a8,
  0x8b07000b,
  0x8b07004a,
  0xcb07018c,
  0xcb0701ad,
  0xf1007d9f,
  0xfa5f89a0,
  0x54000149,
  0x3cc10400,
  0x3cc10401,
  0x3c810440,
  0x3c810441,
  0xeb0a005f,
  0x54ffff63,
  0xaa0b03e0,
  0xaa0a03e2,
  0x14000017,
  0xf10040ff,
  0x540000c3,
  0x3cc10400,
  0x3c810440,
  0xd10040e7,
  0xf10040ff,
  0x54ffff82,
  0x36180067,
  0xf840840c,
  0xf800844c,
  0x36100067,
  0xb840440c,
  0xb800444c,
  0x36080067,
  0x7840240c,
  0x7800244c,
  0x36000067,
  0x3840140c,
  0x3800144c,
  0x53047cc7,
  0xeb01001f,
  0x54001020,
  0xcb00002c,
  0xf100099f,
  0x54000f83,
  0x78402408,
  0xcb04004c,
  0xeb0c011f,
  0xfa409904,
  0x54000ee0,
  0xcb080049,
  0xaa0203e5,
  0x92400cc7,
  0x71003cff,
  0x54000060,
  0x910010e7,
  0x1400000e,
  0xd2800267,
  0xcb02006d,
  0xeb01001f,
  0x54000d82,
  0x3840140c,
  0xeb0d00ff,
  0x54000d28,
  0xcb0701ae,
  0xeb0e019f,
  0x54000cc8,
  0x8b0c00e7,
  0x7103fd9f,
  0x54fffec0,
  0xcb02006c,
  0xeb0c00ff,
  0x54000c08,
  0x8b07004a,
  0xcb07018c,
  0xf100819f,
  0x540007e3,
  0x7100411f,
  0x54000103,
  0x3cc10520,
  0x3c810440,
  0x3cc10521,
  0x3c810441,
  0xeb0a005f,
  0x54ffff63,
  0x14000050,
  0xcb0a006c,
  0xf100419f,
  0x54000663,
  0x7100211f,
  0x54000362,
  0x7100051f,
  0x540003c0,
  0x7100091f,
  0x540003e0,
  0x7100111f,
  0x54000460,
  0x3940012c,
  0x3900004c,
  0x3940052c,
  0x3900044c,
  0x3940092c,
  0x3900084c,
  0x39400d2c,
  0x39000c4c,
  0x71000d1f,
  0xd280002d,
  0xd280008e,
  0x9a8e01ad,
  0xb86d692c,
  0xb900044c,
  0xd280010d,
  0xcb0801ad,
  0xd280004e,
  0x9a8d01cd,
  0x8b0d0129,
  0x91002042,
  0xf840852c,
  0xf800844c,
  0xeb0a005f,
  0x54ffffa3,
  0x1400002c,
  0x3940012c,
  0x4e010d80,
  0x1400000b,
  0x7940012c,
  0xaa0c418c,
  0xaa0c818c,
  0x4e081d80,
  0x4e181d80,
  0x14000005,
  0xb940012c,
  0xaa0c818c,
  0x4e081d80,
  0x4e181d80,
  0x3c810440,
  0xeb0a005f,
  0x54ffffc3,
  0x1400001b,
  0x7100411f,
  0x54000123,
  0xcb020147,
  0xf10040ff,
  0x540000c3,
  0x3cc10520,
  0x3c810440,
  0xcb020147,
  0xf10040ff,
  0x54ffff82,
  0x7100211f,
  0x54000123,
  0xcb020147,
  0xf10020ff,
  0x540000c3,
  0xf840852c,
  0xf800844c,
  0xcb020147,
  0xf10020ff,
  0x54ffff82,
  0xeb0a005f,
  0x540000a2,
  0x3840152c,
  0x3800144c,
  0xeb0a005f,
  0x54ffffa3,
  0xaa0a03e2,
  0xeb01001f,
  0x54ffe543,
  0x12800000,
  0xd65f03c0,
  0xeb0400bf,
  0x540000c0,
  0xf10014ff,
  0x54ffff63,
  0xcb05004c,
  0xf100319f,
  0x54ffff03,
  0xcb040040,
  0xd65f03c0,
  0xf100043f,
  0x54fffe81,
  0x39400000,
  0x35fffe40,
  0xd65f03c0,
]

def instructions : List Arm64.Instr := words.filterMap Arm64.decode

-- @ref LLP 0010.002#2-choices — decode once, then use bounded numeric lookups.
-- [inferred] A list view of this single table also serves whole-image checks.
def decodedWord (n : Nat) : Arm64.Instr :=
  if n < 125 then
    if n < 62 then
      if n < 31 then
        if n < 15 then
          if n < 7 then
            if n < 3 then
              if n < 1 then
                Arm64.Instr.moveWide (Arm64.Width.x64) (Arm64.MoveWide.movz) 0x0c#5 0x4000#16 16
              else
                if n < 2 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x01#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x8#4 0x00000000000003a0#64
            else
              if n < 5 then
                if n < 4 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x03#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x8#4 0x0000000000000398#64
              else
                if n < 6 then
                  Arm64.Instr.compareBranch (Arm64.Width.x64) false 0x01#5 0x0000000000000394#64
                else
                  Arm64.Instr.compareBranch (Arm64.Width.x64) false 0x03#5 0x00000000000003bc#64
          else
            if n < 11 then
              if n < 9 then
                if n < 8 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x04#5 0x1f#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x05#5 0x1f#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
              else
                if n < 10 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x10#5 0x01#5 (Arm64.Operand.imm 0x0000000000000011#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x01#5 (Arm64.Operand.imm 0x0000000000000011#64)
            else
              if n < 13 then
                if n < 12 then
                  Arm64.Instr.select (Arm64.Width.x64) (Arm64.Select.csel) 0x10#5 0x10#5 0x1f#5 0x2#4
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x10#5 0x00#5 (Arm64.Operand.shifted 0x10#5 (Arm64.Shift.lsl) 0)
              else
                if n < 14 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x11#5 0x03#5 (Arm64.Operand.imm 0x0000000000000020#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x03#5 (Arm64.Operand.imm 0x0000000000000020#64)
        else
          if n < 23 then
            if n < 19 then
              if n < 17 then
                if n < 16 then
                  Arm64.Instr.select (Arm64.Width.x64) (Arm64.Select.csel) 0x11#5 0x11#5 0x1f#5 0x2#4
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x11#5 0x02#5 (Arm64.Operand.shifted 0x11#5 (Arm64.Shift.lsl) 0)
              else
                if n < 18 then
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x01#5 0x00#5 (Arm64.Operand.shifted 0x01#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x03#5 0x02#5 (Arm64.Operand.shifted 0x03#5 (Arm64.Shift.lsl) 0)
            else
              if n < 21 then
                if n < 20 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x06#5 0x00#5 (Arm64.Address.post 0x0000000000000001#64)
                else
                  Arm64.Instr.bitfield (Arm64.Width.w32) false 0x07#5 0x06#5 4 31
              else
                if n < 22 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x000000000000000f#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0x0000000000000078#64
          else
            if n < 27 then
              if n < 25 then
                if n < 24 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x00#5 (Arm64.Operand.shifted 0x10#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.condCompare (Arm64.Width.x64) true 0x02#5 (Arm64.Operand.shifted 0x11#5 (Arm64.Shift.lsl) 0) 0x9#4 0x2#4
              else
                if n < 26 then
                  Arm64.Instr.branchCond 0x2#4 0x000000000000009c#64
                else
                  Arm64.Instr.memory true (Arm64.Size.q) 0x00#5 0x00#5 (Arm64.Address.offset 0x0000000000000000#64)
            else
              if n < 29 then
                if n < 28 then
                  Arm64.Instr.memory false (Arm64.Size.q) 0x00#5 0x02#5 (Arm64.Address.offset 0x0000000000000000#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x00#5 0x00#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
              else
                if n < 30 then
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x02#5 0x02#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.memory true (Arm64.Size.h) 0x08#5 0x00#5 (Arm64.Address.post 0x0000000000000002#64)
      else
        if n < 46 then
          if n < 38 then
            if n < 34 then
              if n < 32 then
                Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x02#5 (Arm64.Operand.shifted 0x04#5 (Arm64.Shift.lsl) 0)
              else
                if n < 33 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x08#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.condCompare (Arm64.Width.x64) true 0x08#5 (Arm64.Operand.imm 0x0000000000000000#64) 0x9#4 0x4#4
            else
              if n < 36 then
                if n < 35 then
                  Arm64.Instr.branchCond 0x0#4 0x0000000000000320#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x09#5 0x02#5 (Arm64.Operand.shifted 0x08#5 (Arm64.Shift.lsl) 0)
              else
                if n < 37 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.and) false 0x07#5 0x06#5 (Arm64.Operand.imm 0x000000000000000f#64)
                else
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x05#5 0x1f#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
          else
            if n < 42 then
              if n < 40 then
                if n < 39 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x000000000000000f#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0x0000000000000150#64
              else
                if n < 41 then
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x07#5 0x07#5 (Arm64.Operand.imm 0x0000000000000004#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x0a#5 0x02#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
            else
              if n < 44 then
                if n < 43 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000008#64)
                else
                  Arm64.Instr.branchCond 0x3#4 0x00000000000001b4#64
              else
                if n < 45 then
                  Arm64.Instr.memory true (Arm64.Size.x) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000000#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.x) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000000#64)
        else
          if n < 54 then
            if n < 50 then
              if n < 48 then
                if n < 47 then
                  Arm64.Instr.memory true (Arm64.Size.x) 0x0d#5 0x09#5 (Arm64.Address.offset 0x0000000000000008#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.x) 0x0d#5 0x02#5 (Arm64.Address.offset 0x0000000000000008#64)
              else
                if n < 49 then
                  Arm64.Instr.memory true (Arm64.Size.h) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000010#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.h) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000010#64)
            else
              if n < 52 then
                if n < 51 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x02#5 0x1f#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branch false 0xffffffffffffff80#64
              else
                if n < 53 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0d#5 0x03#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x00#5 (Arm64.Operand.shifted 0x01#5 (Arm64.Shift.lsl) 0)
          else
            if n < 58 then
              if n < 56 then
                if n < 55 then
                  Arm64.Instr.branchCond 0x2#4 0x00000000000002d0#64
                else
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x00#5 (Arm64.Address.post 0x0000000000000001#64)
              else
                if n < 57 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0e#5 0x0d#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.shifted 0x0d#5 (Arm64.Shift.lsl) 0)
            else
              if n < 60 then
                if n < 59 then
                  Arm64.Instr.branchCond 0x8#4 0x00000000000002c0#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.shifted 0x0e#5 (Arm64.Shift.lsl) 0)
              else
                if n < 61 then
                  Arm64.Instr.branchCond 0x8#4 0x00000000000002b8#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x07#5 0x07#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
    else
      if n < 93 then
        if n < 77 then
          if n < 69 then
            if n < 65 then
              if n < 63 then
                Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x00000000000000ff#64)
              else
                if n < 64 then
                  Arm64.Instr.branchCond 0x0#4 0xffffffffffffffd8#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x01#5 (Arm64.Operand.shifted 0x00#5 (Arm64.Shift.lsl) 0)
            else
              if n < 67 then
                if n < 66 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x8#4 0x00000000000002a0#64
              else
                if n < 68 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0d#5 0x03#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.shifted 0x0d#5 (Arm64.Shift.lsl) 0)
          else
            if n < 73 then
              if n < 71 then
                if n < 70 then
                  Arm64.Instr.branchCond 0x8#4 0x0000000000000294#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x0b#5 0x00#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
              else
                if n < 72 then
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x0a#5 0x02#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x0c#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
            else
              if n < 75 then
                if n < 74 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0d#5 0x0d#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x000000000000001f#64)
              else
                if n < 76 then
                  Arm64.Instr.condCompare (Arm64.Width.x64) true 0x0d#5 (Arm64.Operand.imm 0x000000000000001f#64) 0x8#4 0x0#4
                else
                  Arm64.Instr.branchCond 0x9#4 0x0000000000000028#64
        else
          if n < 85 then
            if n < 81 then
              if n < 79 then
                if n < 78 then
                  Arm64.Instr.memory true (Arm64.Size.q) 0x00#5 0x00#5 (Arm64.Address.post 0x0000000000000010#64)
                else
                  Arm64.Instr.memory true (Arm64.Size.q) 0x01#5 0x00#5 (Arm64.Address.post 0x0000000000000010#64)
              else
                if n < 80 then
                  Arm64.Instr.memory false (Arm64.Size.q) 0x00#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.q) 0x01#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
            else
              if n < 83 then
                if n < 82 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x02#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x3#4 0xffffffffffffffec#64
              else
                if n < 84 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x00#5 0x1f#5 (Arm64.Operand.shifted 0x0b#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x02#5 0x1f#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
          else
            if n < 89 then
              if n < 87 then
                if n < 86 then
                  Arm64.Instr.branch false 0x000000000000005c#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000010#64)
              else
                if n < 88 then
                  Arm64.Instr.branchCond 0x3#4 0x0000000000000018#64
                else
                  Arm64.Instr.memory true (Arm64.Size.q) 0x00#5 0x00#5 (Arm64.Address.post 0x0000000000000010#64)
            else
              if n < 91 then
                if n < 90 then
                  Arm64.Instr.memory false (Arm64.Size.q) 0x00#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x07#5 0x07#5 (Arm64.Operand.imm 0x0000000000000010#64)
              else
                if n < 92 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000010#64)
                else
                  Arm64.Instr.branchCond 0x2#4 0xfffffffffffffff0#64
      else
        if n < 109 then
          if n < 101 then
            if n < 97 then
              if n < 95 then
                if n < 94 then
                  Arm64.Instr.testBranch false 0x07#5 3 0x000000000000000c#64
                else
                  Arm64.Instr.memory true (Arm64.Size.x) 0x0c#5 0x00#5 (Arm64.Address.post 0x0000000000000008#64)
              else
                if n < 96 then
                  Arm64.Instr.memory false (Arm64.Size.x) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000008#64)
                else
                  Arm64.Instr.testBranch false 0x07#5 2 0x000000000000000c#64
            else
              if n < 99 then
                if n < 98 then
                  Arm64.Instr.memory true (Arm64.Size.w) 0x0c#5 0x00#5 (Arm64.Address.post 0x0000000000000004#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.w) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000004#64)
              else
                if n < 100 then
                  Arm64.Instr.testBranch false 0x07#5 1 0x000000000000000c#64
                else
                  Arm64.Instr.memory true (Arm64.Size.h) 0x0c#5 0x00#5 (Arm64.Address.post 0x0000000000000002#64)
          else
            if n < 105 then
              if n < 103 then
                if n < 102 then
                  Arm64.Instr.memory false (Arm64.Size.h) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000002#64)
                else
                  Arm64.Instr.testBranch false 0x07#5 0 0x000000000000000c#64
              else
                if n < 104 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x00#5 (Arm64.Address.post 0x0000000000000001#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.b) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000001#64)
            else
              if n < 107 then
                if n < 106 then
                  Arm64.Instr.bitfield (Arm64.Width.w32) false 0x07#5 0x06#5 4 31
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x00#5 (Arm64.Operand.shifted 0x01#5 (Arm64.Shift.lsl) 0)
              else
                if n < 108 then
                  Arm64.Instr.branchCond 0x0#4 0x0000000000000204#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x01#5 (Arm64.Operand.shifted 0x00#5 (Arm64.Shift.lsl) 0)
        else
          if n < 117 then
            if n < 113 then
              if n < 111 then
                if n < 110 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x0000000000000002#64)
                else
                  Arm64.Instr.branchCond 0x3#4 0x00000000000001f0#64
              else
                if n < 112 then
                  Arm64.Instr.memory true (Arm64.Size.h) 0x08#5 0x00#5 (Arm64.Address.post 0x0000000000000002#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x02#5 (Arm64.Operand.shifted 0x04#5 (Arm64.Shift.lsl) 0)
            else
              if n < 115 then
                if n < 114 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x08#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.condCompare (Arm64.Width.x64) true 0x08#5 (Arm64.Operand.imm 0x0000000000000000#64) 0x9#4 0x4#4
              else
                if n < 116 then
                  Arm64.Instr.branchCond 0x0#4 0x00000000000001dc#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x09#5 0x02#5 (Arm64.Operand.shifted 0x08#5 (Arm64.Shift.lsl) 0)
          else
            if n < 121 then
              if n < 119 then
                if n < 118 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x05#5 0x1f#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.and) false 0x07#5 0x06#5 (Arm64.Operand.imm 0x000000000000000f#64)
              else
                if n < 120 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x000000000000000f#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0x000000000000000c#64
            else
              if n < 123 then
                if n < 122 then
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x07#5 0x07#5 (Arm64.Operand.imm 0x0000000000000004#64)
                else
                  Arm64.Instr.branch false 0x0000000000000038#64
              else
                if n < 124 then
                  Arm64.Instr.moveWide (Arm64.Width.x64) (Arm64.MoveWide.movz) 0x07#5 0x0013#16 0
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0d#5 0x03#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
  else
    if n < 187 then
      if n < 156 then
        if n < 140 then
          if n < 132 then
            if n < 128 then
              if n < 126 then
                Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x00#5 (Arm64.Operand.shifted 0x01#5 (Arm64.Shift.lsl) 0)
              else
                if n < 127 then
                  Arm64.Instr.branchCond 0x2#4 0x00000000000001b0#64
                else
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x00#5 (Arm64.Address.post 0x0000000000000001#64)
            else
              if n < 130 then
                if n < 129 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.shifted 0x0d#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x8#4 0x00000000000001a4#64
              else
                if n < 131 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0e#5 0x0d#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.shifted 0x0e#5 (Arm64.Shift.lsl) 0)
          else
            if n < 136 then
              if n < 134 then
                if n < 133 then
                  Arm64.Instr.branchCond 0x8#4 0x0000000000000198#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x07#5 0x07#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
              else
                if n < 135 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x00000000000000ff#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0xffffffffffffffd8#64
            else
              if n < 138 then
                if n < 137 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x03#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 0)
              else
                if n < 139 then
                  Arm64.Instr.branchCond 0x8#4 0x0000000000000180#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x0a#5 0x02#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
        else
          if n < 148 then
            if n < 144 then
              if n < 142 then
                if n < 141 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x0c#5 (Arm64.Operand.shifted 0x07#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x0000000000000020#64)
              else
                if n < 143 then
                  Arm64.Instr.branchCond 0x3#4 0x00000000000000fc#64
                else
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000010#64)
            else
              if n < 146 then
                if n < 145 then
                  Arm64.Instr.branchCond 0x3#4 0x0000000000000020#64
                else
                  Arm64.Instr.memory true (Arm64.Size.q) 0x00#5 0x09#5 (Arm64.Address.post 0x0000000000000010#64)
              else
                if n < 147 then
                  Arm64.Instr.memory false (Arm64.Size.q) 0x00#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
                else
                  Arm64.Instr.memory true (Arm64.Size.q) 0x01#5 0x09#5 (Arm64.Address.post 0x0000000000000010#64)
          else
            if n < 152 then
              if n < 150 then
                if n < 149 then
                  Arm64.Instr.memory false (Arm64.Size.q) 0x01#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x02#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
              else
                if n < 151 then
                  Arm64.Instr.branchCond 0x3#4 0xffffffffffffffec#64
                else
                  Arm64.Instr.branch false 0x0000000000000140#64
            else
              if n < 154 then
                if n < 153 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x03#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x0000000000000010#64)
              else
                if n < 155 then
                  Arm64.Instr.branchCond 0x3#4 0x00000000000000cc#64
                else
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000008#64)
      else
        if n < 171 then
          if n < 163 then
            if n < 159 then
              if n < 157 then
                Arm64.Instr.branchCond 0x2#4 0x000000000000006c#64
              else
                if n < 158 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000001#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0x0000000000000078#64
            else
              if n < 161 then
                if n < 160 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000002#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0x000000000000007c#64
              else
                if n < 162 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000004#64)
                else
                  Arm64.Instr.branchCond 0x0#4 0x000000000000008c#64
          else
            if n < 167 then
              if n < 165 then
                if n < 164 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000000#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.b) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000000#64)
              else
                if n < 166 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000001#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.b) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000001#64)
            else
              if n < 169 then
                if n < 168 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000002#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.b) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000002#64)
              else
                if n < 170 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000003#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.b) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000003#64)
        else
          if n < 179 then
            if n < 175 then
              if n < 173 then
                if n < 172 then
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000003#64)
                else
                  Arm64.Instr.moveWide (Arm64.Width.x64) (Arm64.MoveWide.movz) 0x0d#5 0x0001#16 0
              else
                if n < 174 then
                  Arm64.Instr.moveWide (Arm64.Width.x64) (Arm64.MoveWide.movz) 0x0e#5 0x0004#16 0
                else
                  Arm64.Instr.select (Arm64.Width.x64) (Arm64.Select.csel) 0x0d#5 0x0d#5 0x0e#5 0x0#4
            else
              if n < 177 then
                if n < 176 then
                  Arm64.Instr.memory true (Arm64.Size.w) 0x0c#5 0x09#5 (Arm64.Address.reg 0x0d#5 (Arm64.Extend.uxtx) 0)
                else
                  Arm64.Instr.memory false (Arm64.Size.w) 0x0c#5 0x02#5 (Arm64.Address.offset 0x0000000000000004#64)
              else
                if n < 178 then
                  Arm64.Instr.moveWide (Arm64.Width.x64) (Arm64.MoveWide.movz) 0x0d#5 0x0008#16 0
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0d#5 0x0d#5 (Arm64.Operand.shifted 0x08#5 (Arm64.Shift.lsl) 0)
          else
            if n < 183 then
              if n < 181 then
                if n < 180 then
                  Arm64.Instr.moveWide (Arm64.Width.x64) (Arm64.MoveWide.movz) 0x0e#5 0x0002#16 0
                else
                  Arm64.Instr.select (Arm64.Width.x64) (Arm64.Select.csel) 0x0d#5 0x0e#5 0x0d#5 0x0#4
              else
                if n < 182 then
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x09#5 0x09#5 (Arm64.Operand.shifted 0x0d#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) false false 0x02#5 0x02#5 (Arm64.Operand.imm 0x0000000000000008#64)
            else
              if n < 185 then
                if n < 184 then
                  Arm64.Instr.memory true (Arm64.Size.x) 0x0c#5 0x09#5 (Arm64.Address.post 0x0000000000000008#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.x) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000008#64)
              else
                if n < 186 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x02#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x3#4 0xfffffffffffffff4#64
    else
      if n < 218 then
        if n < 202 then
          if n < 194 then
            if n < 190 then
              if n < 188 then
                Arm64.Instr.branch false 0x00000000000000b0#64
              else
                if n < 189 then
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000000#64)
                else
                  Arm64.Instr.vecDup 0x00#5 0x0c#5 none
            else
              if n < 192 then
                if n < 191 then
                  Arm64.Instr.branch false 0x000000000000002c#64
                else
                  Arm64.Instr.memory true (Arm64.Size.h) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000000#64)
              else
                if n < 193 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x0c#5 0x0c#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 16)
                else
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x0c#5 0x0c#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 32)
          else
            if n < 198 then
              if n < 196 then
                if n < 195 then
                  Arm64.Instr.vecIns 64 0x00#5 0x0c#5 0
                else
                  Arm64.Instr.vecIns 64 0x00#5 0x0c#5 1
              else
                if n < 197 then
                  Arm64.Instr.branch false 0x0000000000000014#64
                else
                  Arm64.Instr.memory true (Arm64.Size.w) 0x0c#5 0x09#5 (Arm64.Address.offset 0x0000000000000000#64)
            else
              if n < 200 then
                if n < 199 then
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x0c#5 0x0c#5 (Arm64.Operand.shifted 0x0c#5 (Arm64.Shift.lsl) 32)
                else
                  Arm64.Instr.vecIns 64 0x00#5 0x0c#5 0
              else
                if n < 201 then
                  Arm64.Instr.vecIns 64 0x00#5 0x0c#5 1
                else
                  Arm64.Instr.memory false (Arm64.Size.q) 0x00#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
        else
          if n < 210 then
            if n < 206 then
              if n < 204 then
                if n < 203 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x02#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x3#4 0xfffffffffffffff8#64
              else
                if n < 205 then
                  Arm64.Instr.branch false 0x000000000000006c#64
                else
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000010#64)
            else
              if n < 208 then
                if n < 207 then
                  Arm64.Instr.branchCond 0x3#4 0x0000000000000024#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x07#5 0x0a#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
              else
                if n < 209 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000010#64)
                else
                  Arm64.Instr.branchCond 0x3#4 0x0000000000000018#64
          else
            if n < 214 then
              if n < 212 then
                if n < 211 then
                  Arm64.Instr.memory true (Arm64.Size.q) 0x00#5 0x09#5 (Arm64.Address.post 0x0000000000000010#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.q) 0x00#5 0x02#5 (Arm64.Address.post 0x0000000000000010#64)
              else
                if n < 213 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x07#5 0x0a#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000010#64)
            else
              if n < 216 then
                if n < 215 then
                  Arm64.Instr.branchCond 0x2#4 0xfffffffffffffff0#64
                else
                  Arm64.Instr.addSub (Arm64.Width.w32) true true 0x1f#5 0x08#5 (Arm64.Operand.imm 0x0000000000000008#64)
              else
                if n < 217 then
                  Arm64.Instr.branchCond 0x3#4 0x0000000000000024#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x07#5 0x0a#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
      else
        if n < 234 then
          if n < 226 then
            if n < 222 then
              if n < 220 then
                if n < 219 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000008#64)
                else
                  Arm64.Instr.branchCond 0x3#4 0x0000000000000018#64
              else
                if n < 221 then
                  Arm64.Instr.memory true (Arm64.Size.x) 0x0c#5 0x09#5 (Arm64.Address.post 0x0000000000000008#64)
                else
                  Arm64.Instr.memory false (Arm64.Size.x) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000008#64)
            else
              if n < 224 then
                if n < 223 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x07#5 0x0a#5 (Arm64.Operand.shifted 0x02#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000008#64)
              else
                if n < 225 then
                  Arm64.Instr.branchCond 0x2#4 0xfffffffffffffff0#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x02#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
          else
            if n < 230 then
              if n < 228 then
                if n < 227 then
                  Arm64.Instr.branchCond 0x2#4 0x0000000000000014#64
                else
                  Arm64.Instr.memory true (Arm64.Size.b) 0x0c#5 0x09#5 (Arm64.Address.post 0x0000000000000001#64)
              else
                if n < 229 then
                  Arm64.Instr.memory false (Arm64.Size.b) 0x0c#5 0x02#5 (Arm64.Address.post 0x0000000000000001#64)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x02#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
            else
              if n < 232 then
                if n < 231 then
                  Arm64.Instr.branchCond 0x3#4 0xfffffffffffffff4#64
                else
                  Arm64.Instr.logical (Arm64.Width.x64) (Arm64.Logic.orr) false 0x02#5 0x1f#5 (Arm64.Operand.shifted 0x0a#5 (Arm64.Shift.lsl) 0)
              else
                if n < 233 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x00#5 (Arm64.Operand.shifted 0x01#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x3#4 0xfffffffffffffca8#64
        else
          if n < 242 then
            if n < 238 then
              if n < 236 then
                if n < 235 then
                  Arm64.Instr.moveWide (Arm64.Width.w32) (Arm64.MoveWide.movn) 0x00#5 0x0000#16 0
                else
                  Arm64.Instr.branchReg 0x1e#5 true
              else
                if n < 237 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x05#5 (Arm64.Operand.shifted 0x04#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.branchCond 0x0#4 0x0000000000000018#64
            else
              if n < 240 then
                if n < 239 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x07#5 (Arm64.Operand.imm 0x0000000000000005#64)
                else
                  Arm64.Instr.branchCond 0x3#4 0xffffffffffffffec#64
              else
                if n < 241 then
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x0c#5 0x02#5 (Arm64.Operand.shifted 0x05#5 (Arm64.Shift.lsl) 0)
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x0c#5 (Arm64.Operand.imm 0x000000000000000c#64)
          else
            if n < 246 then
              if n < 244 then
                if n < 243 then
                  Arm64.Instr.branchCond 0x3#4 0xffffffffffffffe0#64
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true false 0x00#5 0x02#5 (Arm64.Operand.shifted 0x04#5 (Arm64.Shift.lsl) 0)
              else
                if n < 245 then
                  Arm64.Instr.branchReg 0x1e#5 true
                else
                  Arm64.Instr.addSub (Arm64.Width.x64) true true 0x1f#5 0x01#5 (Arm64.Operand.imm 0x0000000000000001#64)
            else
              if n < 248 then
                if n < 247 then
                  Arm64.Instr.branchCond 0x1#4 0xffffffffffffffd0#64
                else
                  Arm64.Instr.memory true (Arm64.Size.b) 0x00#5 0x00#5 (Arm64.Address.offset 0x0000000000000000#64)
              else
                if n < 249 then
                  Arm64.Instr.compareBranch (Arm64.Width.w32) true 0x00#5 0xffffffffffffffc8#64
                else
                  Arm64.Instr.branchReg 0x1e#5 true

def decodedTable : List Arm64.Instr := (List.range 250).map decodedWord

def decodedLookup (n : Nat) : Option Arm64.Instr :=
  if n < 250 then some (decodedWord n) else none

theorem decoded_eq : words.map Arm64.decode = decodedTable.map some := by decide

theorem table_eq : decodedTable = instructions := by
  have h := congrArg (List.filterMap id) decoded_eq
  simpa only [List.filterMap_map, Function.comp_def, id_eq, List.filterMap_some,
    instructions] using h.symm

theorem lookup_eq (n : Nat) : instructions[n]? = decodedLookup n := by
  rw [← table_eq, decodedTable, List.getElem?_map]
  by_cases h : n < 250
  · rw [List.getElem?_range h]
    simp only [Option.map_some, decodedLookup, if_pos h]
  · have hn : (List.range 250).length ≤ n := by simpa using Nat.le_of_not_gt h
    rw [List.getElem?_eq_none hn]
    simp only [Option.map_none, decodedLookup, if_neg h]

theorem size_words : words.length = 250 := by decide

theorem decodes : words.map Arm64.decode = instructions.map some := by
  rw [← table_eq]
  exact decoded_eq

theorem size_instructions : instructions.length = 250 := by
  rw [← table_eq]
  rfl

#print axioms decoded_eq
#print axioms table_eq
#print axioms lookup_eq
#print axioms decodes
end Lz4W.Image
