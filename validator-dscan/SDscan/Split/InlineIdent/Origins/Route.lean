import SDscan.Split.InlineIdent.Origins.ControlPC

/-! [inferred] A non-returning instruction selects one of the checked graph successors.
-- @ref LLP 0002.003#34-producers — choose the edge from actual flags and register values.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def originNextFor (context : List Nat) (index : Nat) (instruction : Instr) : List (List Nat × Nat) :=
  let destination := fun off : Addr => (BitVec.ofNat 64 (4*index)+off).toNat/4
  match instruction with
  | .branch true off => [(context++[index],destination off)]
  | .branch false off => [(context,destination off)]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
      [(context,index+1),(context,destination off)]
  | .branchReg .. => match context.reverse with
    | [] => []
    | call::_ => [(context.dropLast,call+1)]
  | _ => [(context,index+1)]

def originChooseEdge (instruction : Instr) (s : Arm64.State) : Nat :=
  match instruction with
  | .branchCond .. | .compareBranch .. | .testBranch .. => if originTaken instruction s then 1 else 0
  | _ => 0

theorem origin_next_for (context : List Nat) (index : Nat) :
    originNext context index = originNextFor context index (SShape.Certificate.target index) := rfl

theorem origin_fall_index (index : Nat) (bound : index < 4359) :
    ((BitVec.ofNat 64 (4*index) : Addr)+4).toNat/4 = index+1 := by
  have word : (BitVec.ofNat 64 (4*index) : Addr)+4 = BitVec.ofNat 64 (4*(index+1)) := by
    rw [Nat.mul_add,BitVec.ofNat_add]
    rfl
  rw [word,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  omega

theorem origin_nonreturn_choice (base : Addr) (context : List Nat) (index : Nat) (instruction : Instr)
    (s : Arm64.State) (bound : index < 4359)
    (nonreturn : ∀ r returned, instruction ≠ .branchReg r returned) :
    ∃ nextContext,
      (originNextFor context index instruction)[originChooseEdge instruction s]? =
        some (nextContext,(originRelativePC base index instruction s).toNat/4) := by
  have fall := origin_fall_index index bound
  have fallNumeric : (4*index+4)%18446744073709551616/4 = index+1 := by omega
  cases instruction with
  | branch link offset =>
    cases link <;> simp only [originNextFor,originChooseEdge,originRelativePC,List.getElem?_cons_zero,Option.some.injEq]
    all_goals exact ⟨_,rfl⟩
  | branchCond cond offset =>
    simp only [originNextFor,originChooseEdge,originRelativePC,originTaken]
    split <;> simp_all [fallNumeric]
  | compareBranch width nonzero r offset =>
    simp only [originNextFor,originChooseEdge,originRelativePC,originTaken]
    split <;> simp_all [fallNumeric]
  | testBranch nonzero r bit offset =>
    simp only [originNextFor,originChooseEdge,originRelativePC,originTaken]
    split <;> simp_all [fallNumeric]
  | branchReg r returned => exact False.elim (nonreturn r returned rfl)
  | _ => simp [originNextFor,originChooseEdge,originRelativePC,fallNumeric]

theorem origin_edge_after (a : EntryInput) (host : Addr) (facts : OriginState)
    (instruction : Instr) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host (Word.exec instruction s)) :
    (originEdge instruction (originChooseEdge instruction s.machine == 1) facts).Holds a host (Word.exec instruction s) ∧
      originEdgePossible instruction (originChooseEdge instruction s.machine == 1) facts = true := by
  cases instruction with
  | branchCond cond offset =>
    have selected : (originChooseEdge (.branchCond cond offset) s.machine == 1) =
        Arm64.condition s.machine.flags cond := by
      cases choice : Arm64.condition s.machine.flags cond <;> simp [originChooseEdge,originTaken,choice]
    rw [selected]
    exact ⟨origin_cond_edge_holds a host facts _ holds cond offset _ rfl,rfl⟩
  | compareBranch width nonzero r offset =>
    cases width with
    | w32 => exact ⟨holds,rfl⟩
    | x64 =>
      have selected : (originChooseEdge (.compareBranch .x64 nonzero r offset) s.machine == 1) =
          ((s.machine.readX r != 0) == nonzero) := by
        simp only [originChooseEdge,originTaken,Arm64.State.read,Arm64.Width.bits,BitVec.setWidth_eq]
        split <;> simp_all [Arm64.Width.bits]
      rw [selected]
      exact ⟨origin_compare_edge_holds a host facts _ holds nonzero r offset _ rfl,
        origin_compare_possible a host facts _ (origin_core_of_holds a host facts _ holds) nonzero r offset _ rfl⟩
  | _ => exact ⟨holds,rfl⟩

#print axioms origin_nonreturn_choice
#print axioms origin_edge_after
end SDscan.Split.InlineIdent
