/- [observed] Local adaptation of the concurrent helper lane byte-at proof, 2026-10-31; checked independently in this directory. -/
import SDscan.Split.Line.Prior.ByteAt.FrameWords

/-! [inferred] The unchanged byte-at entry stores its own return address,
loads the actual argument and capacity, and takes the checked unsigned guard.
-- @ref LLP 0002.003#34-producers — expose individual scalar helper effects.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Values.Asm SShape.Split.Values.ProjectionAsm
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

@[simp] theorem store_x (s : Arm64.State) (rt rn : Reg) (offset : Addr) :
    Arm64.exec (.memory false .x rt rn (.offset offset)) s =
      {s with mem := s.mem.writeLE (s.readX rn true+offset) 8 (s.readX rt), pc := s.pc+4} := by
  rw [Lower.exec_memory]
  simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,BitVec.setWidth_setWidth_of_le]

@[simp] theorem load_x_state (s : Arm64.State) (rt rn : Reg) (offset : Addr) :
    Arm64.exec (.memory true .x rt rn (.offset offset)) s =
      {s.writeX rt (s.mem.readLE (s.readX rn true+offset) 8) with pc := s.pc+4} := by
  rw [Lower.exec_memory]
  simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes]

 theorem at_head_fields (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (∀ q : Fin 31, (Lower.execList atHead s).x q =
      if q.val = 1 then atCapacity s else if q.val = 9 then atIndex s else if q.val = 12 then atCapacity s else s.x q) ∧
    (Lower.execList atHead s).mem = s.mem.writeLE (s.x 6+2808) 8 (s.x 30) ∧
    (Lower.execList atHead s).pc = if (atCapacity s).toNat ≤ (atIndex s).toNat then s.pc+36 else s.pc+24 := by
  have arg := frame_read_2808 s nowrap 2224 (by simp)
  have cap := frame_read_2808 s nowrap 2280 (by simp)
  simp only [↓reduceIte,show (2224 : Nat) ≠ 2808 by decide,show (2280 : Nat) ≠ 2808 by decide] at arg cap
  have code : atHead = [.memory false .x (30#5) (6#5) (.offset (2808#64)),
      .memory true .x (9#5) (6#5) (.offset (2224#64)),
      .memory true .x (12#5) (6#5) (.offset (2280#64)),
      .logical .x64 .orr false (1#5) (31#5) (.shifted (12#5) .lsl 0),
      .addSub .x64 true true (31#5) (9#5) (.shifted (12#5) .lsl 0),.branchCond (2#4) (16#64)] := by decide +kernel
  rw [code]
  constructor
  · intro q
    simp only [Lower.execList_cons,Lower.execList_nil,store_x,load_x_state,orr_reg_r,cmp_reg_bits,
      Lower.exec_branchCond,State.readX,State.writeX,Nat.reduceLT,↓reduceDIte,↓reduceIte,
      BitVec.reduceToNat,arg,cap,atCapacity,atIndex,BitVec.zero_or]
    simp_all [atCapacity,atIndex]
    by_cases one : q.val = 1 <;> by_cases nine : q.val = 9 <;> by_cases twelve : q.val = 12 <;> simp_all
  · constructor
    · simp only [Lower.execList_cons,Lower.execList_nil,store_x,load_x_state,orr_reg_r,cmp_reg_bits,
        Lower.exec_branchCond,State.readX,State.writeX,Nat.reduceLT,↓reduceDIte,↓reduceIte,BitVec.reduceToNat]
      rfl
    · simp only [Lower.execList_cons,Lower.execList_nil,store_x,load_x_state,orr_reg_r,cmp_reg_bits,
        Lower.exec_branchCond,State.readX,State.writeX,Nat.reduceLT,↓reduceDIte,↓reduceIte,
        BitVec.reduceToNat,arg,cap,cond2,atCapacity,atIndex,BitVec.zero_or]
      simp_all [atCapacity,atIndex]
      split <;> (try simp_all) <;> bv_omega

#print axioms at_head_fields
end SDscan.Split.Line.Prior.ByteAt
