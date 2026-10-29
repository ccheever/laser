import STune.Split.Values.FlowFacts
import STune.Split.Values.Coordinates
import STune.Split.Values.RootExits

/-!
[inferred] Bounded direct destinations use the checked shrinking map. A
non-return data site cannot be the final literal RET of the source image.
-- @ref LLP 0002.003#34-producers — connect actual PCs to checked source coordinates.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal

theorem last_source : Certificate.source 6026 = .branchReg 30 true := by decide +kernel

theorem nonterminal (index : Nat) (instruction : Instr) (bound : index < 6027)
    (actual : Certificate.source index = instruction) (ordinary : notReturn instruction = true) : index+1 < 6027 := by
  by_cases inside : index+1 < 6027
  · exact inside
  · have final : index = 6026 := by omega
    rw [final,last_source] at actual
    rw [←actual] at ordinary
    contradiction

theorem root_exit (index : Nat) (bound : index < 1251) (actual : Certificate.source index = .branchReg 30 true) :
    nexts index = [] := by
  have checked := Array.all_eq_true.mp root_exits_checked index (by simpa using bound)
  rw [Array.getElem_range,if_pos actual] at checked
  exact of_decide_eq_true checked

theorem advance (base : Addr) (index : Nat) :
    (base+BitVec.ofNat 64 (4*index))+4 = base+BitVec.ofNat 64 (4*(index+1)) := by
  simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem deleted_advance (base : Addr) (index : Nat) (bound : index < 6027) (kept : Certificate.kept index = false) :
    base+BitVec.ofNat 64 (4*Certificate.point index) = base+BitVec.ofNat 64 (4*Certificate.point (index+1)) := by
  rw [Sound.step index bound,kept]
  simp

theorem relative_pc (base : Addr) (index next : Nat) (offset : Addr) (bound : next < 6027)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    (base+BitVec.ofNat 64 (4*Certificate.point index))+Certificate.displacement index offset =
      base+BitVec.ofNat 64 (4*Certificate.point next) := by
  rw [Sound.relative,destination]
  unfold Certificate.bytePoint
  rw [if_pos (by omega)]
  have quotient : 4*next/4 = next := by omega
  have remainder : 4*next%4 = 0 := by omega
  simp only [quotient,remainder,Nat.add_zero]

theorem source_relative (base : Addr) (state : Arm64.State) (index next : Nat) (offset : Addr)
    (position : state.pc = base+BitVec.ofNat 64 (4*index))
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    state.pc+offset = base+BitVec.ofNat 64 (4*next) := by
  have value := congrArg (BitVec.ofNat 64) destination
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq] at value
  rw [position,BitVec.add_assoc,value]

theorem sequential_pc (instruction : Instr) (state : Arm64.State) (data : Checker.internal instruction = true) :
    (Arm64.exec instruction state).pc = state.pc+4 := by
  cases instruction <;> simp only [Checker.internal] at data <;> first | contradiction | rfl

theorem conditional_pc (instruction : Instr) (state : Arm64.State) (offset : Addr) (taken : Bool)
    (relative : branchOffset instruction = some offset) (condition : machineTest instruction state = some taken) :
    (Arm64.exec instruction state).pc = if taken then state.pc+offset else state.pc+4 := by
  cases instruction <;> simp only [branchOffset,machineTest] at relative condition <;> try contradiction
  all_goals cases Option.some.inj relative
  all_goals cases Option.some.inj condition
  all_goals rfl

#print axioms relative_pc
end STune.Split.Values
