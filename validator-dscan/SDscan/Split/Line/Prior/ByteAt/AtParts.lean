/- [observed] Local adaptation of the concurrent helper lane byte-at proof, 2026-10-31; checked independently in this directory. -/
import SDscan.Split.Line.Prior.ByteAt.AtHead

/-! [inferred] The byte-at read arm and return tail have small literal
summaries. Private saved LR and result words are proved disjoint separately.
-- @ref LLP 0002.003#34-producers — use checked per-region scalar execution.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 theorem at_read_fields (s : Arm64.State) :
    (Lower.execList atRead s).x 10 = (s.mem.readLE (atSource s+s.x 9) 1).setWidth 64 ∧
    (Lower.execList atRead s).mem = s.mem ∧
    (Lower.execList atRead s).x 6 = s.x 6 ∧
    (Lower.execList atRead s).pc = s.pc+16 := by
  have code : atRead = [.memory true .x (1#5) (6#5) (.offset (2272#64)),
      .memory true .b (10#5) (1#5) (.reg (9#5) .uxtx 0),.branch false (8#64)] := by decide +kernel
  rw [code]
  simp [Lower.execList,load_x_state,Arm64.execMemory,Arm64.address,Arm64.writeback,
    State.readX,State.writeX,Arm64.extend,atSource,Arm64.Size.bytes,BitVec.setWidth_eq,show (10 : Fin 31).val = 10 from rfl,show (6 : Fin 31).val = 6 from rfl]
  bv_omega

 theorem at_zero_fields (s : Arm64.State) :
    (Lower.execList atZero s).x 10 = 0 ∧ (Lower.execList atZero s).mem = s.mem ∧
    (Lower.execList atZero s).x 6 = s.x 6 ∧ (Lower.execList atZero s).pc = s.pc+4 := by
  have code : atZero = [.moveWide .x64 .movz (10#5) (0#16) 0] := by decide +kernel
  rw [code]
  simp [Lower.execList,constant_r,State.writeX,Arm64.execMoveWide,State.write,Arm64.Width.bits,show (10 : Fin 31).val = 10 from rfl,show (6 : Fin 31).val = 6 from rfl]

@[simp] theorem at_ret (s : Arm64.State) : Arm64.exec (.branchReg (30#5) true) s = {s with pc := s.readX (30#5)} := rfl

 theorem at_tail_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList atTail s).x 0 = s.x 10 ∧
    (Lower.execList atTail s).mem = s.mem.writeLE (s.x 6+2288) 8 (s.x 10) ∧
    (Lower.execList atTail s).pc = s.mem.readLE (s.x 6+2808) 8 := by
  have disjoint := frame_read_store_at (s.x 6) s.mem nowrap 2288 2808
    (by decide) (by decide) (by decide) (by decide) (s.x 10)
  rw [if_neg (by decide : (2288 : Nat) ≠ 2808)] at disjoint
  have code : atTail = [.logical .x64 .orr false (0#5) (31#5) (.shifted (10#5) .lsl 0),
      .memory false .x (10#5) (6#5) (.offset (2288#64)),.branch false (4#64),
      .memory true .x (30#5) (6#5) (.offset (2808#64)),.branchReg (30#5) true] := by decide +kernel
  rw [code]
  simp only [Lower.execList_cons,Lower.execList_nil,orr_reg_r,store_x,load_x_state,
    Lower.exec_branch,at_ret,State.readX,State.writeX,BitVec.reduceToNat,Nat.reduceLT,↓reduceDIte,↓reduceIte]
  simp_all

#print axioms at_read_fields
#print axioms at_tail_fields
end SDscan.Split.Line.Prior.ByteAt
