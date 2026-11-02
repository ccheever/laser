import CheckCost.Lz4.Table

namespace CheckCost.Lz4
open Validator Arm64
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000

-- [inferred] Balanced numeric comparisons bound lookup to eight decisions.
def lookup (n : Nat) : Option Instr :=
  if n < 250 then some (if n < 125 then
      if n < 62 then
        if n < 31 then
          if n < 15 then
            if n < 7 then
              if n < 3 then
                if n < 1 then
                  Instr.moveWide (Width.x64) (MoveWide.movz) 0x0c#5 0x4000#16 16
                else
                  if n < 2 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x01#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x8#4 0x00000000000003a0#64
              else
                if n < 5 then
                  if n < 4 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x03#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x8#4 0x0000000000000398#64
                else
                  if n < 6 then
                    Instr.compareBranch (Width.x64) false 0x01#5 0x0000000000000394#64
                  else
                    Instr.compareBranch (Width.x64) false 0x03#5 0x00000000000003bc#64
            else
              if n < 11 then
                if n < 9 then
                  if n < 8 then
                    Instr.logical (Width.x64) (Logic.orr) false 0x04#5 0x1f#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.logical (Width.x64) (Logic.orr) false 0x05#5 0x1f#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                else
                  if n < 10 then
                    Instr.addSub (Width.x64) true false 0x10#5 0x01#5 (Operand.imm 0x0000000000000011#64)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x01#5 (Operand.imm 0x0000000000000011#64)
              else
                if n < 13 then
                  if n < 12 then
                    Instr.select (Width.x64) (Select.csel) 0x10#5 0x10#5 0x1f#5 0x2#4
                  else
                    Instr.addSub (Width.x64) false false 0x10#5 0x00#5 (Operand.shifted 0x10#5 (Shift.lsl) 0)
                else
                  if n < 14 then
                    Instr.addSub (Width.x64) true false 0x11#5 0x03#5 (Operand.imm 0x0000000000000020#64)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x03#5 (Operand.imm 0x0000000000000020#64)
          else
            if n < 23 then
              if n < 19 then
                if n < 17 then
                  if n < 16 then
                    Instr.select (Width.x64) (Select.csel) 0x11#5 0x11#5 0x1f#5 0x2#4
                  else
                    Instr.addSub (Width.x64) false false 0x11#5 0x02#5 (Operand.shifted 0x11#5 (Shift.lsl) 0)
                else
                  if n < 18 then
                    Instr.addSub (Width.x64) false false 0x01#5 0x00#5 (Operand.shifted 0x01#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) false false 0x03#5 0x02#5 (Operand.shifted 0x03#5 (Shift.lsl) 0)
              else
                if n < 21 then
                  if n < 20 then
                    Instr.memory true (Size.b) 0x06#5 0x00#5 (Address.post 0x0000000000000001#64)
                  else
                    Instr.bitfield (Width.w32) false 0x07#5 0x06#5 4 31
                else
                  if n < 22 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x07#5 (Operand.imm 0x000000000000000f#64)
                  else
                    Instr.branchCond 0x0#4 0x0000000000000078#64
            else
              if n < 27 then
                if n < 25 then
                  if n < 24 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x00#5 (Operand.shifted 0x10#5 (Shift.lsl) 0)
                  else
                    Instr.condCompare (Width.x64) true 0x02#5 (Operand.shifted 0x11#5 (Shift.lsl) 0) 0x9#4 0x2#4
                else
                  if n < 26 then
                    Instr.branchCond 0x2#4 0x000000000000009c#64
                  else
                    Instr.memory true (Size.q) 0x00#5 0x00#5 (Address.offset 0x0000000000000000#64)
              else
                if n < 29 then
                  if n < 28 then
                    Instr.memory false (Size.q) 0x00#5 0x02#5 (Address.offset 0x0000000000000000#64)
                  else
                    Instr.addSub (Width.x64) false false 0x00#5 0x00#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                else
                  if n < 30 then
                    Instr.addSub (Width.x64) false false 0x02#5 0x02#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                  else
                    Instr.memory true (Size.h) 0x08#5 0x00#5 (Address.post 0x0000000000000002#64)
        else
          if n < 46 then
            if n < 38 then
              if n < 34 then
                if n < 32 then
                  Instr.addSub (Width.x64) true false 0x0c#5 0x02#5 (Operand.shifted 0x04#5 (Shift.lsl) 0)
                else
                  if n < 33 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x08#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                  else
                    Instr.condCompare (Width.x64) true 0x08#5 (Operand.imm 0x0000000000000000#64) 0x9#4 0x4#4
              else
                if n < 36 then
                  if n < 35 then
                    Instr.branchCond 0x0#4 0x0000000000000320#64
                  else
                    Instr.addSub (Width.x64) true false 0x09#5 0x02#5 (Operand.shifted 0x08#5 (Shift.lsl) 0)
                else
                  if n < 37 then
                    Instr.logical (Width.x64) (Logic.and) false 0x07#5 0x06#5 (Operand.imm 0x000000000000000f#64)
                  else
                    Instr.logical (Width.x64) (Logic.orr) false 0x05#5 0x1f#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
            else
              if n < 42 then
                if n < 40 then
                  if n < 39 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x07#5 (Operand.imm 0x000000000000000f#64)
                  else
                    Instr.branchCond 0x0#4 0x0000000000000150#64
                else
                  if n < 41 then
                    Instr.addSub (Width.x64) false false 0x07#5 0x07#5 (Operand.imm 0x0000000000000004#64)
                  else
                    Instr.addSub (Width.x64) false false 0x0a#5 0x02#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
              else
                if n < 44 then
                  if n < 43 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000008#64)
                  else
                    Instr.branchCond 0x3#4 0x00000000000001b4#64
                else
                  if n < 45 then
                    Instr.memory true (Size.x) 0x0c#5 0x09#5 (Address.offset 0x0000000000000000#64)
                  else
                    Instr.memory false (Size.x) 0x0c#5 0x02#5 (Address.offset 0x0000000000000000#64)
          else
            if n < 54 then
              if n < 50 then
                if n < 48 then
                  if n < 47 then
                    Instr.memory true (Size.x) 0x0d#5 0x09#5 (Address.offset 0x0000000000000008#64)
                  else
                    Instr.memory false (Size.x) 0x0d#5 0x02#5 (Address.offset 0x0000000000000008#64)
                else
                  if n < 49 then
                    Instr.memory true (Size.h) 0x0c#5 0x09#5 (Address.offset 0x0000000000000010#64)
                  else
                    Instr.memory false (Size.h) 0x0c#5 0x02#5 (Address.offset 0x0000000000000010#64)
              else
                if n < 52 then
                  if n < 51 then
                    Instr.logical (Width.x64) (Logic.orr) false 0x02#5 0x1f#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                  else
                    Instr.branch false 0xffffffffffffff80#64
                else
                  if n < 53 then
                    Instr.addSub (Width.x64) true false 0x0d#5 0x03#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x00#5 (Operand.shifted 0x01#5 (Shift.lsl) 0)
            else
              if n < 58 then
                if n < 56 then
                  if n < 55 then
                    Instr.branchCond 0x2#4 0x00000000000002d0#64
                  else
                    Instr.memory true (Size.b) 0x0c#5 0x00#5 (Address.post 0x0000000000000001#64)
                else
                  if n < 57 then
                    Instr.addSub (Width.x64) true false 0x0e#5 0x0d#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.shifted 0x0d#5 (Shift.lsl) 0)
              else
                if n < 60 then
                  if n < 59 then
                    Instr.branchCond 0x8#4 0x00000000000002c0#64
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.shifted 0x0e#5 (Shift.lsl) 0)
                else
                  if n < 61 then
                    Instr.branchCond 0x8#4 0x00000000000002b8#64
                  else
                    Instr.addSub (Width.x64) false false 0x07#5 0x07#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
      else
        if n < 93 then
          if n < 77 then
            if n < 69 then
              if n < 65 then
                if n < 63 then
                  Instr.addSub (Width.w32) true true 0x1f#5 0x0c#5 (Operand.imm 0x00000000000000ff#64)
                else
                  if n < 64 then
                    Instr.branchCond 0x0#4 0xffffffffffffffd8#64
                  else
                    Instr.addSub (Width.x64) true false 0x0c#5 0x01#5 (Operand.shifted 0x00#5 (Shift.lsl) 0)
              else
                if n < 67 then
                  if n < 66 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x8#4 0x00000000000002a0#64
                else
                  if n < 68 then
                    Instr.addSub (Width.x64) true false 0x0d#5 0x03#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.shifted 0x0d#5 (Shift.lsl) 0)
            else
              if n < 73 then
                if n < 71 then
                  if n < 70 then
                    Instr.branchCond 0x8#4 0x0000000000000294#64
                  else
                    Instr.addSub (Width.x64) false false 0x0b#5 0x00#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                else
                  if n < 72 then
                    Instr.addSub (Width.x64) false false 0x0a#5 0x02#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true false 0x0c#5 0x0c#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
              else
                if n < 75 then
                  if n < 74 then
                    Instr.addSub (Width.x64) true false 0x0d#5 0x0d#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.imm 0x000000000000001f#64)
                else
                  if n < 76 then
                    Instr.condCompare (Width.x64) true 0x0d#5 (Operand.imm 0x000000000000001f#64) 0x8#4 0x0#4
                  else
                    Instr.branchCond 0x9#4 0x0000000000000028#64
          else
            if n < 85 then
              if n < 81 then
                if n < 79 then
                  if n < 78 then
                    Instr.memory true (Size.q) 0x00#5 0x00#5 (Address.post 0x0000000000000010#64)
                  else
                    Instr.memory true (Size.q) 0x01#5 0x00#5 (Address.post 0x0000000000000010#64)
                else
                  if n < 80 then
                    Instr.memory false (Size.q) 0x00#5 0x02#5 (Address.post 0x0000000000000010#64)
                  else
                    Instr.memory false (Size.q) 0x01#5 0x02#5 (Address.post 0x0000000000000010#64)
              else
                if n < 83 then
                  if n < 82 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x02#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x3#4 0xffffffffffffffec#64
                else
                  if n < 84 then
                    Instr.logical (Width.x64) (Logic.orr) false 0x00#5 0x1f#5 (Operand.shifted 0x0b#5 (Shift.lsl) 0)
                  else
                    Instr.logical (Width.x64) (Logic.orr) false 0x02#5 0x1f#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
            else
              if n < 89 then
                if n < 87 then
                  if n < 86 then
                    Instr.branch false 0x000000000000005c#64
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000010#64)
                else
                  if n < 88 then
                    Instr.branchCond 0x3#4 0x0000000000000018#64
                  else
                    Instr.memory true (Size.q) 0x00#5 0x00#5 (Address.post 0x0000000000000010#64)
              else
                if n < 91 then
                  if n < 90 then
                    Instr.memory false (Size.q) 0x00#5 0x02#5 (Address.post 0x0000000000000010#64)
                  else
                    Instr.addSub (Width.x64) true false 0x07#5 0x07#5 (Operand.imm 0x0000000000000010#64)
                else
                  if n < 92 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000010#64)
                  else
                    Instr.branchCond 0x2#4 0xfffffffffffffff0#64
        else
          if n < 109 then
            if n < 101 then
              if n < 97 then
                if n < 95 then
                  if n < 94 then
                    Instr.testBranch false 0x07#5 3 0x000000000000000c#64
                  else
                    Instr.memory true (Size.x) 0x0c#5 0x00#5 (Address.post 0x0000000000000008#64)
                else
                  if n < 96 then
                    Instr.memory false (Size.x) 0x0c#5 0x02#5 (Address.post 0x0000000000000008#64)
                  else
                    Instr.testBranch false 0x07#5 2 0x000000000000000c#64
              else
                if n < 99 then
                  if n < 98 then
                    Instr.memory true (Size.w) 0x0c#5 0x00#5 (Address.post 0x0000000000000004#64)
                  else
                    Instr.memory false (Size.w) 0x0c#5 0x02#5 (Address.post 0x0000000000000004#64)
                else
                  if n < 100 then
                    Instr.testBranch false 0x07#5 1 0x000000000000000c#64
                  else
                    Instr.memory true (Size.h) 0x0c#5 0x00#5 (Address.post 0x0000000000000002#64)
            else
              if n < 105 then
                if n < 103 then
                  if n < 102 then
                    Instr.memory false (Size.h) 0x0c#5 0x02#5 (Address.post 0x0000000000000002#64)
                  else
                    Instr.testBranch false 0x07#5 0 0x000000000000000c#64
                else
                  if n < 104 then
                    Instr.memory true (Size.b) 0x0c#5 0x00#5 (Address.post 0x0000000000000001#64)
                  else
                    Instr.memory false (Size.b) 0x0c#5 0x02#5 (Address.post 0x0000000000000001#64)
              else
                if n < 107 then
                  if n < 106 then
                    Instr.bitfield (Width.w32) false 0x07#5 0x06#5 4 31
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x00#5 (Operand.shifted 0x01#5 (Shift.lsl) 0)
                else
                  if n < 108 then
                    Instr.branchCond 0x0#4 0x0000000000000204#64
                  else
                    Instr.addSub (Width.x64) true false 0x0c#5 0x01#5 (Operand.shifted 0x00#5 (Shift.lsl) 0)
          else
            if n < 117 then
              if n < 113 then
                if n < 111 then
                  if n < 110 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.imm 0x0000000000000002#64)
                  else
                    Instr.branchCond 0x3#4 0x00000000000001f0#64
                else
                  if n < 112 then
                    Instr.memory true (Size.h) 0x08#5 0x00#5 (Address.post 0x0000000000000002#64)
                  else
                    Instr.addSub (Width.x64) true false 0x0c#5 0x02#5 (Operand.shifted 0x04#5 (Shift.lsl) 0)
              else
                if n < 115 then
                  if n < 114 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x08#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                  else
                    Instr.condCompare (Width.x64) true 0x08#5 (Operand.imm 0x0000000000000000#64) 0x9#4 0x4#4
                else
                  if n < 116 then
                    Instr.branchCond 0x0#4 0x00000000000001dc#64
                  else
                    Instr.addSub (Width.x64) true false 0x09#5 0x02#5 (Operand.shifted 0x08#5 (Shift.lsl) 0)
            else
              if n < 121 then
                if n < 119 then
                  if n < 118 then
                    Instr.logical (Width.x64) (Logic.orr) false 0x05#5 0x1f#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.logical (Width.x64) (Logic.and) false 0x07#5 0x06#5 (Operand.imm 0x000000000000000f#64)
                else
                  if n < 120 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x07#5 (Operand.imm 0x000000000000000f#64)
                  else
                    Instr.branchCond 0x0#4 0x000000000000000c#64
              else
                if n < 123 then
                  if n < 122 then
                    Instr.addSub (Width.x64) false false 0x07#5 0x07#5 (Operand.imm 0x0000000000000004#64)
                  else
                    Instr.branch false 0x0000000000000038#64
                else
                  if n < 124 then
                    Instr.moveWide (Width.x64) (MoveWide.movz) 0x07#5 0x0013#16 0
                  else
                    Instr.addSub (Width.x64) true false 0x0d#5 0x03#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
    else
      if n < 187 then
        if n < 156 then
          if n < 140 then
            if n < 132 then
              if n < 128 then
                if n < 126 then
                  Instr.addSub (Width.x64) true true 0x1f#5 0x00#5 (Operand.shifted 0x01#5 (Shift.lsl) 0)
                else
                  if n < 127 then
                    Instr.branchCond 0x2#4 0x00000000000001b0#64
                  else
                    Instr.memory true (Size.b) 0x0c#5 0x00#5 (Address.post 0x0000000000000001#64)
              else
                if n < 130 then
                  if n < 129 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.shifted 0x0d#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x8#4 0x00000000000001a4#64
                else
                  if n < 131 then
                    Instr.addSub (Width.x64) true false 0x0e#5 0x0d#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.shifted 0x0e#5 (Shift.lsl) 0)
            else
              if n < 136 then
                if n < 134 then
                  if n < 133 then
                    Instr.branchCond 0x8#4 0x0000000000000198#64
                  else
                    Instr.addSub (Width.x64) false false 0x07#5 0x07#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                else
                  if n < 135 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x0c#5 (Operand.imm 0x00000000000000ff#64)
                  else
                    Instr.branchCond 0x0#4 0xffffffffffffffd8#64
              else
                if n < 138 then
                  if n < 137 then
                    Instr.addSub (Width.x64) true false 0x0c#5 0x03#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.shifted 0x0c#5 (Shift.lsl) 0)
                else
                  if n < 139 then
                    Instr.branchCond 0x8#4 0x0000000000000180#64
                  else
                    Instr.addSub (Width.x64) false false 0x0a#5 0x02#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
          else
            if n < 148 then
              if n < 144 then
                if n < 142 then
                  if n < 141 then
                    Instr.addSub (Width.x64) true false 0x0c#5 0x0c#5 (Operand.shifted 0x07#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.imm 0x0000000000000020#64)
                else
                  if n < 143 then
                    Instr.branchCond 0x3#4 0x00000000000000fc#64
                  else
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000010#64)
              else
                if n < 146 then
                  if n < 145 then
                    Instr.branchCond 0x3#4 0x0000000000000020#64
                  else
                    Instr.memory true (Size.q) 0x00#5 0x09#5 (Address.post 0x0000000000000010#64)
                else
                  if n < 147 then
                    Instr.memory false (Size.q) 0x00#5 0x02#5 (Address.post 0x0000000000000010#64)
                  else
                    Instr.memory true (Size.q) 0x01#5 0x09#5 (Address.post 0x0000000000000010#64)
            else
              if n < 152 then
                if n < 150 then
                  if n < 149 then
                    Instr.memory false (Size.q) 0x01#5 0x02#5 (Address.post 0x0000000000000010#64)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x02#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                else
                  if n < 151 then
                    Instr.branchCond 0x3#4 0xffffffffffffffec#64
                  else
                    Instr.branch false 0x0000000000000140#64
              else
                if n < 154 then
                  if n < 153 then
                    Instr.addSub (Width.x64) true false 0x0c#5 0x03#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.imm 0x0000000000000010#64)
                else
                  if n < 155 then
                    Instr.branchCond 0x3#4 0x00000000000000cc#64
                  else
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000008#64)
        else
          if n < 171 then
            if n < 163 then
              if n < 159 then
                if n < 157 then
                  Instr.branchCond 0x2#4 0x000000000000006c#64
                else
                  if n < 158 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000001#64)
                  else
                    Instr.branchCond 0x0#4 0x0000000000000078#64
              else
                if n < 161 then
                  if n < 160 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000002#64)
                  else
                    Instr.branchCond 0x0#4 0x000000000000007c#64
                else
                  if n < 162 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000004#64)
                  else
                    Instr.branchCond 0x0#4 0x000000000000008c#64
            else
              if n < 167 then
                if n < 165 then
                  if n < 164 then
                    Instr.memory true (Size.b) 0x0c#5 0x09#5 (Address.offset 0x0000000000000000#64)
                  else
                    Instr.memory false (Size.b) 0x0c#5 0x02#5 (Address.offset 0x0000000000000000#64)
                else
                  if n < 166 then
                    Instr.memory true (Size.b) 0x0c#5 0x09#5 (Address.offset 0x0000000000000001#64)
                  else
                    Instr.memory false (Size.b) 0x0c#5 0x02#5 (Address.offset 0x0000000000000001#64)
              else
                if n < 169 then
                  if n < 168 then
                    Instr.memory true (Size.b) 0x0c#5 0x09#5 (Address.offset 0x0000000000000002#64)
                  else
                    Instr.memory false (Size.b) 0x0c#5 0x02#5 (Address.offset 0x0000000000000002#64)
                else
                  if n < 170 then
                    Instr.memory true (Size.b) 0x0c#5 0x09#5 (Address.offset 0x0000000000000003#64)
                  else
                    Instr.memory false (Size.b) 0x0c#5 0x02#5 (Address.offset 0x0000000000000003#64)
          else
            if n < 179 then
              if n < 175 then
                if n < 173 then
                  if n < 172 then
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000003#64)
                  else
                    Instr.moveWide (Width.x64) (MoveWide.movz) 0x0d#5 0x0001#16 0
                else
                  if n < 174 then
                    Instr.moveWide (Width.x64) (MoveWide.movz) 0x0e#5 0x0004#16 0
                  else
                    Instr.select (Width.x64) (Select.csel) 0x0d#5 0x0d#5 0x0e#5 0x0#4
              else
                if n < 177 then
                  if n < 176 then
                    Instr.memory true (Size.w) 0x0c#5 0x09#5 (Address.reg 0x0d#5 (Extend.uxtx) 0)
                  else
                    Instr.memory false (Size.w) 0x0c#5 0x02#5 (Address.offset 0x0000000000000004#64)
                else
                  if n < 178 then
                    Instr.moveWide (Width.x64) (MoveWide.movz) 0x0d#5 0x0008#16 0
                  else
                    Instr.addSub (Width.x64) true false 0x0d#5 0x0d#5 (Operand.shifted 0x08#5 (Shift.lsl) 0)
            else
              if n < 183 then
                if n < 181 then
                  if n < 180 then
                    Instr.moveWide (Width.x64) (MoveWide.movz) 0x0e#5 0x0002#16 0
                  else
                    Instr.select (Width.x64) (Select.csel) 0x0d#5 0x0e#5 0x0d#5 0x0#4
                else
                  if n < 182 then
                    Instr.addSub (Width.x64) false false 0x09#5 0x09#5 (Operand.shifted 0x0d#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) false false 0x02#5 0x02#5 (Operand.imm 0x0000000000000008#64)
              else
                if n < 185 then
                  if n < 184 then
                    Instr.memory true (Size.x) 0x0c#5 0x09#5 (Address.post 0x0000000000000008#64)
                  else
                    Instr.memory false (Size.x) 0x0c#5 0x02#5 (Address.post 0x0000000000000008#64)
                else
                  if n < 186 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x02#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x3#4 0xfffffffffffffff4#64
      else
        if n < 218 then
          if n < 202 then
            if n < 194 then
              if n < 190 then
                if n < 188 then
                  Instr.branch false 0x00000000000000b0#64
                else
                  if n < 189 then
                    Instr.memory true (Size.b) 0x0c#5 0x09#5 (Address.offset 0x0000000000000000#64)
                  else
                    Instr.vecDup 0x00#5 0x0c#5 none
              else
                if n < 192 then
                  if n < 191 then
                    Instr.branch false 0x000000000000002c#64
                  else
                    Instr.memory true (Size.h) 0x0c#5 0x09#5 (Address.offset 0x0000000000000000#64)
                else
                  if n < 193 then
                    Instr.logical (Width.x64) (Logic.orr) false 0x0c#5 0x0c#5 (Operand.shifted 0x0c#5 (Shift.lsl) 16)
                  else
                    Instr.logical (Width.x64) (Logic.orr) false 0x0c#5 0x0c#5 (Operand.shifted 0x0c#5 (Shift.lsl) 32)
            else
              if n < 198 then
                if n < 196 then
                  if n < 195 then
                    Instr.vecIns 64 0x00#5 0x0c#5 0
                  else
                    Instr.vecIns 64 0x00#5 0x0c#5 1
                else
                  if n < 197 then
                    Instr.branch false 0x0000000000000014#64
                  else
                    Instr.memory true (Size.w) 0x0c#5 0x09#5 (Address.offset 0x0000000000000000#64)
              else
                if n < 200 then
                  if n < 199 then
                    Instr.logical (Width.x64) (Logic.orr) false 0x0c#5 0x0c#5 (Operand.shifted 0x0c#5 (Shift.lsl) 32)
                  else
                    Instr.vecIns 64 0x00#5 0x0c#5 0
                else
                  if n < 201 then
                    Instr.vecIns 64 0x00#5 0x0c#5 1
                  else
                    Instr.memory false (Size.q) 0x00#5 0x02#5 (Address.post 0x0000000000000010#64)
          else
            if n < 210 then
              if n < 206 then
                if n < 204 then
                  if n < 203 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x02#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x3#4 0xfffffffffffffff8#64
                else
                  if n < 205 then
                    Instr.branch false 0x000000000000006c#64
                  else
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000010#64)
              else
                if n < 208 then
                  if n < 207 then
                    Instr.branchCond 0x3#4 0x0000000000000024#64
                  else
                    Instr.addSub (Width.x64) true false 0x07#5 0x0a#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                else
                  if n < 209 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000010#64)
                  else
                    Instr.branchCond 0x3#4 0x0000000000000018#64
            else
              if n < 214 then
                if n < 212 then
                  if n < 211 then
                    Instr.memory true (Size.q) 0x00#5 0x09#5 (Address.post 0x0000000000000010#64)
                  else
                    Instr.memory false (Size.q) 0x00#5 0x02#5 (Address.post 0x0000000000000010#64)
                else
                  if n < 213 then
                    Instr.addSub (Width.x64) true false 0x07#5 0x0a#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000010#64)
              else
                if n < 216 then
                  if n < 215 then
                    Instr.branchCond 0x2#4 0xfffffffffffffff0#64
                  else
                    Instr.addSub (Width.w32) true true 0x1f#5 0x08#5 (Operand.imm 0x0000000000000008#64)
                else
                  if n < 217 then
                    Instr.branchCond 0x3#4 0x0000000000000024#64
                  else
                    Instr.addSub (Width.x64) true false 0x07#5 0x0a#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
        else
          if n < 234 then
            if n < 226 then
              if n < 222 then
                if n < 220 then
                  if n < 219 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000008#64)
                  else
                    Instr.branchCond 0x3#4 0x0000000000000018#64
                else
                  if n < 221 then
                    Instr.memory true (Size.x) 0x0c#5 0x09#5 (Address.post 0x0000000000000008#64)
                  else
                    Instr.memory false (Size.x) 0x0c#5 0x02#5 (Address.post 0x0000000000000008#64)
              else
                if n < 224 then
                  if n < 223 then
                    Instr.addSub (Width.x64) true false 0x07#5 0x0a#5 (Operand.shifted 0x02#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000008#64)
                else
                  if n < 225 then
                    Instr.branchCond 0x2#4 0xfffffffffffffff0#64
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x02#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
            else
              if n < 230 then
                if n < 228 then
                  if n < 227 then
                    Instr.branchCond 0x2#4 0x0000000000000014#64
                  else
                    Instr.memory true (Size.b) 0x0c#5 0x09#5 (Address.post 0x0000000000000001#64)
                else
                  if n < 229 then
                    Instr.memory false (Size.b) 0x0c#5 0x02#5 (Address.post 0x0000000000000001#64)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x02#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
              else
                if n < 232 then
                  if n < 231 then
                    Instr.branchCond 0x3#4 0xfffffffffffffff4#64
                  else
                    Instr.logical (Width.x64) (Logic.orr) false 0x02#5 0x1f#5 (Operand.shifted 0x0a#5 (Shift.lsl) 0)
                else
                  if n < 233 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x00#5 (Operand.shifted 0x01#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x3#4 0xfffffffffffffca8#64
          else
            if n < 242 then
              if n < 238 then
                if n < 236 then
                  if n < 235 then
                    Instr.moveWide (Width.w32) (MoveWide.movn) 0x00#5 0x0000#16 0
                  else
                    Instr.branchReg 0x1e#5 true
                else
                  if n < 237 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x05#5 (Operand.shifted 0x04#5 (Shift.lsl) 0)
                  else
                    Instr.branchCond 0x0#4 0x0000000000000018#64
              else
                if n < 240 then
                  if n < 239 then
                    Instr.addSub (Width.x64) true true 0x1f#5 0x07#5 (Operand.imm 0x0000000000000005#64)
                  else
                    Instr.branchCond 0x3#4 0xffffffffffffffec#64
                else
                  if n < 241 then
                    Instr.addSub (Width.x64) true false 0x0c#5 0x02#5 (Operand.shifted 0x05#5 (Shift.lsl) 0)
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x0c#5 (Operand.imm 0x000000000000000c#64)
            else
              if n < 246 then
                if n < 244 then
                  if n < 243 then
                    Instr.branchCond 0x3#4 0xffffffffffffffe0#64
                  else
                    Instr.addSub (Width.x64) true false 0x00#5 0x02#5 (Operand.shifted 0x04#5 (Shift.lsl) 0)
                else
                  if n < 245 then
                    Instr.branchReg 0x1e#5 true
                  else
                    Instr.addSub (Width.x64) true true 0x1f#5 0x01#5 (Operand.imm 0x0000000000000001#64)
              else
                if n < 248 then
                  if n < 247 then
                    Instr.branchCond 0x1#4 0xffffffffffffffd0#64
                  else
                    Instr.memory true (Size.b) 0x00#5 0x00#5 (Address.offset 0x0000000000000000#64)
                else
                  if n < 249 then
                    Instr.compareBranch (Width.w32) true 0x00#5 0xffffffffffffffc8#64
                  else
                    Instr.branchReg 0x1e#5 true) else none

theorem tree_array : ∀ n : Fin 250, table.toList[n.val]? = lookup n.val := by decide

theorem lookup_eq (n : Nat) : Lz4W.Image.instructions[n]? = lookup n := by
  rw [← table_eq]
  by_cases h : n < 250
  · exact tree_array ⟨n, h⟩
  · have hn : table.toList.length ≤ n := by change 250 ≤ n; omega
    rw [List.getElem?_eq_none hn]
    simp only [lookup, if_neg h]

#print axioms tree_array
#print axioms lookup_eq
end CheckCost.Lz4
