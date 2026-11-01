import Lz4W.Paths.PFinish

/-! [inferred] Fixed-width scalar forms keep the comparison facts visible
while executing P's guards. These equations introduce no execution premise.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — small-copy dispatch and capacity guards.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

@[simp] theorem p136_exec (s : State) : exec (pword 136) s =
    {s.writeX 12 (s.x 3 - s.x 2) with pc := s.pc + 4} := by
  simp [pword, execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, Lower.sub_value]

@[simp] theorem p137_exec (s : State) : exec (pword 137) s =
    {s with flags := Machine.cmpFlags (s.x 7) (s.x 12), pc := s.pc + 4} := by
  simp [pword, execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p139_exec (s : State) : exec (pword 139) s =
    {s.writeX 10 (s.x 2 + s.x 7) with pc := s.pc + 4} := by
  simp [pword, execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, Lower.add_value]

@[simp] theorem p140_exec (s : State) : exec (pword 140) s =
    {s.writeX 12 (s.x 12 - s.x 7) with pc := s.pc + 4} := by
  simp [pword, execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, Lower.sub_value]

@[simp] theorem p141_exec (s : State) : exec (pword 141) s =
    {s with flags := Machine.cmpFlags (s.x 12) 32, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p143_exec (s : State) : exec (pword 143) s =
    {s with flags := Machine.cmpFlags ((s.x 8).setWidth 32) 16, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p152_exec (s : State) : exec (pword 152) s =
    {s.writeX 12 (s.x 3 - s.x 10) with pc := s.pc + 4} := by
  simp [pword, execAdd, operand, shift, State.read, State.write, Width.bits,
    State.readX, Lower.sub_value]

@[simp] theorem p153_exec (s : State) : exec (pword 153) s =
    {s with flags := Machine.cmpFlags (s.x 12) 16, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p155_exec (s : State) : exec (pword 155) s =
    {s with flags := Machine.cmpFlags ((s.x 8).setWidth 32) 8, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p157_exec (s : State) : exec (pword 157) s =
    {s with flags := Machine.cmpFlags ((s.x 8).setWidth 32) 1, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p159_exec (s : State) : exec (pword 159) s =
    {s with flags := Machine.cmpFlags ((s.x 8).setWidth 32) 2, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p161_exec (s : State) : exec (pword 161) s =
    {s with flags := Machine.cmpFlags ((s.x 8).setWidth 32) 4, pc := s.pc + 4} := by
  simp [pword, execAdd, operand, State.read, State.write, Width.bits,
    State.readX, State.writeX, Machine.cmpFlags]

@[simp] theorem p138_exec (s : State) : exec (pword 138) s =
    {s with pc := if condition s.flags 8 then s.pc + 384 else s.pc + 4} := rfl

@[simp] theorem p142_exec (s : State) : exec (pword 142) s =
    {s with pc := if condition s.flags 3 then s.pc + 252 else s.pc + 4} := rfl

@[simp] theorem p144_exec (s : State) : exec (pword 144) s =
    {s with pc := if condition s.flags 3 then s.pc + 32 else s.pc + 4} := rfl

@[simp] theorem p154_exec (s : State) : exec (pword 154) s =
    {s with pc := if condition s.flags 3 then s.pc + 204 else s.pc + 4} := rfl

@[simp] theorem p156_exec (s : State) : exec (pword 156) s =
    {s with pc := if condition s.flags 2 then s.pc + 108 else s.pc + 4} := rfl

@[simp] theorem p158_exec (s : State) : exec (pword 158) s =
    {s with pc := if condition s.flags 0 then s.pc + 120 else s.pc + 4} := rfl

@[simp] theorem p160_exec (s : State) : exec (pword 160) s =
    {s with pc := if condition s.flags 0 then s.pc + 124 else s.pc + 4} := rfl

@[simp] theorem p162_exec (s : State) : exec (pword 162) s =
    {s with pc := if condition s.flags 0 then s.pc + 140 else s.pc + 4} := rfl

@[simp] theorem p136_accesses (s : State) : accesses (pword 136) s = [] := rfl

@[simp] theorem p137_accesses (s : State) : accesses (pword 137) s = [] := rfl

@[simp] theorem p138_accesses (s : State) : accesses (pword 138) s = [] := rfl

@[simp] theorem p139_accesses (s : State) : accesses (pword 139) s = [] := rfl

@[simp] theorem p140_accesses (s : State) : accesses (pword 140) s = [] := rfl

@[simp] theorem p141_accesses (s : State) : accesses (pword 141) s = [] := rfl

@[simp] theorem p142_accesses (s : State) : accesses (pword 142) s = [] := rfl

@[simp] theorem p143_accesses (s : State) : accesses (pword 143) s = [] := rfl

@[simp] theorem p144_accesses (s : State) : accesses (pword 144) s = [] := rfl

@[simp] theorem p152_accesses (s : State) : accesses (pword 152) s = [] := rfl

@[simp] theorem p153_accesses (s : State) : accesses (pword 153) s = [] := rfl

@[simp] theorem p154_accesses (s : State) : accesses (pword 154) s = [] := rfl

@[simp] theorem p155_accesses (s : State) : accesses (pword 155) s = [] := rfl

@[simp] theorem p156_accesses (s : State) : accesses (pword 156) s = [] := rfl

@[simp] theorem p157_accesses (s : State) : accesses (pword 157) s = [] := rfl

@[simp] theorem p158_accesses (s : State) : accesses (pword 158) s = [] := rfl

@[simp] theorem p159_accesses (s : State) : accesses (pword 159) s = [] := rfl

@[simp] theorem p160_accesses (s : State) : accesses (pword 160) s = [] := rfl

@[simp] theorem p161_accesses (s : State) : accesses (pword 161) s = [] := rfl

@[simp] theorem p162_accesses (s : State) : accesses (pword 162) s = [] := rfl

end Lz4W.Paths.P
