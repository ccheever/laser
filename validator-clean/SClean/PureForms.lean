import SClean.Unwritten
import SClean.PositionSound

/-!
[inferred] Pure instructions in this image neither consume saved LR nor write
SP or LR. The checks inspect actual typed instruction effects and compiler
metadata, not producer annotations.
-- @ref LLP 0002.003#34-producers — expose the finite side conditions for live scalar interpretation.
-/
namespace SClean.PureForms
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def zeroValues : Nat → Term := fun _ => Expressions.zero

def check (instruction : Instr) : Bool :=
  match Scalar.compile instruction zeroValues with
  | none => true
  | some action =>
    (decide (action.destination.toNat < 31) || !action.stack) &&
    match SPromote.Static.effects instruction with
    | none => false
    | some summary => !summary.uses.contains 30 && !summary.definitions.contains 30

def rowCheck (index : Nat) : Bool := check (Position.source index) && (!Position.kept index || check (Position.target (Position.point index)))

def blockCheck (block : Nat) : Bool :=
  (Array.range (min 64 (8985-64*block))).all (fun offset => rowCheck (64*block+offset))

theorem no_stack (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (compiled : Scalar.compile instruction values = some action) (checked : check instruction = true) :
    ¬ ActionDemand.writes action 33 := by
  obtain ⟨zeroAction,zeroEq⟩ := PureDemand.compile_some instruction values zeroValues action compiled
  simp only [check,zeroEq,Bool.and_eq_true,Bool.or_eq_true,decide_eq_true_eq,Bool.not_eq_true'] at checked
  have zeroUnwritten : ¬ActionDemand.writes zeroAction 33 := by
    unfold ActionDemand.writes
    simp only [show (33 : Nat) ≠ 32 by decide,false_and,false_or]
    rcases checked.1 with physical | stack
    · rw [if_pos physical]
      have := zeroAction.destination.isLt
      omega
    · by_cases physical : zeroAction.destination.toNat < 31
      · rw [if_pos physical]
        have := zeroAction.destination.isLt
        omega
      · simp [physical,stack]
  exact fun written => zeroUnwritten ((Unwritten.shape instruction values zeroValues action zeroAction compiled zeroEq 33).mp written)

theorem no_link (instruction : Instr) (values : Nat → Term) (action : Scalar.Action) (summary : SPromote.Static.Effects)
    (compiled : Scalar.compile instruction values = some action) (effects : SPromote.Static.effects instruction = some summary)
    (checked : check instruction = true) : 30 ∉ summary.uses ∧ 30 ∉ summary.definitions := by
  obtain ⟨zeroAction,zeroEq⟩ := PureDemand.compile_some instruction values zeroValues action compiled
  simp only [check,zeroEq,effects,Bool.and_eq_true,Bool.not_eq_true'] at checked
  exact ⟨fun member => Bool.noConfusion ((List.contains_iff_mem.mpr member).symm.trans checked.2.1),
    fun member => Bool.noConfusion ((List.contains_iff_mem.mpr member).symm.trans checked.2.2)⟩

#eval show IO Unit from do
  let failed := (Array.range 141).filter (fun i => !blockCheck i)
  IO.println s!"Pure LR/SP forms: 141 chunks; failures {failed.toList}"

#print axioms no_stack
#print axioms no_link
end SClean.PureForms
