import SClean.Split.Safety.TwinComplete
import SClean.Split.Safety.TwinRelation

/-!
[inferred] The finite masks expose actual physical-register inputs and
carries. They assert no value equality without the twin machine relation.
-- @ref LLP 0002.003#34-producers — interpret the checked source relocation masks.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem twin_live_register (index : Nat) (register : Fin 31) :
    register.val ∈ twinLive index ↔ register.val ≠ 30 ∧
      (register.val ≠ 1 ∨ poolTemporary index = false) ∧ (register.val ≠ 0 ∨ index ≠ 4996) := by
  simp only [twinLive,List.mem_append,List.mem_filter,List.mem_range,List.mem_singleton,
    Bool.and_eq_true,Bool.or_eq_true,Bool.not_eq_true',decide_eq_true_eq]
  have bound := register.isLt
  simp only [bound,show register.val ≠ 32 by omega,true_and,or_false,and_assoc]

theorem twin_carry (index : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction) (effects : SPromote.Static.Effects)
    (found : SPromote.Static.effects instruction = some effects)
    (next : Nat) (member : next ∈ twinSuccessors index instruction)
    (register : Nat) (live : register ∈ twinLive next) :
    register ∈ effects.definitions ∨ register ∈ twinLive index := by
  have checked := (twin_row_checked index bound).2
  unfold twinCarry at checked
  rw [actual,found] at checked
  have edge := List.all_eq_true.mp checked next member
  have result := List.all_eq_true.mp edge register live
  simpa only [Bool.or_eq_true,List.contains_iff_mem] using result

def twinInstructionForm (index : Nat) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .memory _ _ _ _ (.offset _) => !poolTemporary index
  | .branch _ _ | .branchCond _ _ => true
  | .compareBranch _ _ register _ | .testBranch _ register _ _ =>
    decide (register.toNat ≠ 30) && (!poolTemporary index || decide (register.toNat ≠ 1))
  | .branchReg register returned => decide (register = 30 ∧ returned = true)
  | instruction => SPromote.PureSound.supported instruction &&
    match SPromote.Static.effects instruction with
    | none => false
    | some effects => !effects.uses.contains 30 && (!poolTemporary index || !effects.uses.contains 1)

theorem twin_instruction_form (index : Nat) (bound : index < 8985) (instruction : Arm64.Instr)
    (actual : Position.source index = instruction)
    (ordinary : ¬(index = 4994 ∨ index = 4995 ∨ index = 4996)) :
    twinInstructionForm index instruction = true := by
  have checked := (twin_row_checked index bound).1
  change (if index = 4994 ∨ index = 4995 ∨ index = 4996 then true else
    twinInstructionForm index (Position.source index)) = true at checked
  rw [if_neg ordinary,actual] at checked
  exact checked

theorem twin_pure_reads (index : Nat) (instruction : Arm64.Instr) (effects : SPromote.Static.Effects)
    (eligible : SPromote.PureSound.supported instruction = true)
    (form : twinInstructionForm index instruction = true)
    (found : SPromote.Static.effects instruction = some effects) :
    effects.uses.contains 30 = false ∧
      (poolTemporary index = false ∨ effects.uses.contains 1 = false) := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible
  all_goals first
    | contradiction
    | simpa only [twinInstructionForm,SPromote.PureSound.supported,found,Bool.true_and,
        Bool.and_eq_true,Bool.or_eq_true,Bool.not_eq_true'] using form

theorem twin_pure_inputs (run : Run) (index : Nat) (source other : FragmentV1Machine.State)
    (related : TwinRelated run index source other) (instruction : Arm64.Instr) (effects : SPromote.Static.Effects)
    (eligible : SPromote.PureSound.supported instruction = true)
    (form : twinInstructionForm index instruction = true)
    (found : SPromote.Static.effects instruction = some effects) (notPoolLoad : index ≠ 4996) :
    SPromote.PureSound.EqualInputs effects.uses source.machine other.machine := by
  have reads := twin_pure_reads index instruction effects eligible form found
  constructor
  · intro register member
    apply related.registers register
    apply (twin_live_register index register).mpr
    refine ⟨?_,?_,Or.inr notPoolLoad⟩
    · intro same
      have present : effects.uses.contains 30 = true := List.contains_iff_mem.mpr (same ▸ member)
      rw [reads.1] at present
      contradiction
    · rcases reads.2 with noPool | noOne
      · exact Or.inr noPool
      · apply Or.inl
        intro same
        have present : effects.uses.contains 1 = true := List.contains_iff_mem.mpr (same ▸ member)
        rw [noOne] at present
        contradiction
  · intro _
    exact related.flags

end SClean.Split.Safety
