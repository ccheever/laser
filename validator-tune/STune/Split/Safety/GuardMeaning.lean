import STune.Split.Safety.Meaning
import STune.Split.Safety.Guards

/-! [inferred] A shared checked guard denotes the same actual branch decision.
Only Boolean expressions receive the CSET/NZCV rewrite; AL/NV inversion is
excluded by the local guard checker.
-- @ref LLP 0002.003#34-producers — give checked branch recipes their exact ISA predicate.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace GuardMeaning

def predicate (instruction : Instr) (state : Arm64.State) : Bool :=
  match instruction with
  | .branchCond condition _ => Arm64.condition state.flags condition
  | .compareBranch width nonzero register _ => ((state.read width register != 0) == nonzero)
  | .testBranch nonzero register bit _ => ((state.readX register).getLsbD bit == nonzero)
  | _ => false

def comparison (width : Arm64.Width) (nonzero : Bool) (value : Term) : Symbolic.Guard :=
  match value with
  | .literal bits => .literal (((bits.setWidth width.bits) != 0) == nonzero)
  | _ => match Symbolic.boolean value with
    | none => .compare width nonzero value
    | some (condition,flags,inverted) =>
      Symbolic.flagGuard (if nonzero != inverted then condition ^^^ 1 else condition) flags

theorem compare_guard (width : Arm64.Width) (nonzero : Bool) (register : Reg) (offset : Addr) (values : Nat → Term) :
    Symbolic.guard (.compareBranch width nonzero register offset) values =
      some (comparison width nonzero (SClean.Expressions.read values register)) := by
  dsimp only [Symbolic.guard]
  cases value : SClean.Expressions.read values register with
  | literal bits => rfl
  | input symbol => rfl
  | apply operation a b c d =>
    cases found : Symbolic.boolean (.apply operation a b c d) with
    | none => simp only [comparison,found]
    | some result =>
      obtain ⟨condition,flags,inverted⟩ := result
      simp only [comparison,found]

theorem boolean_narrow (value : Term) (environment : Variable → Addr) (width : Arm64.Width)
    (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (checked : Symbolic.boolean value = some (condition,flags,inverted)) :
    ((value.eval environment).setWidth width.bits != 0) = (value.eval environment != 0) := by
  rcases Guards.boolean_values value environment condition flags inverted checked with zero | one
  · rw [zero]; cases width <;> rfl
  · rw [one]; cases width <;> rfl

theorem comparison_eval (width : Arm64.Width) (nonzero : Bool) (value : Term) (environment : Variable → Addr)
    (bounded : ∀ condition flags inverted, Symbolic.boolean value = some (condition,flags,inverted) → condition.toNat < 14) :
    Guards.eval environment (comparison width nonzero value) = (((value.eval environment).setWidth width.bits != 0) == nonzero) := by
  cases value with
  | literal bits => rfl
  | input symbol => rfl
  | apply operation a b c d =>
    cases found : Symbolic.boolean (.apply operation a b c d) with
    | none => simp only [comparison,found,Guards.eval]
    | some result =>
      obtain ⟨condition,flags,inverted⟩ := result
      simp only [comparison,found]
      rw [boolean_narrow _ environment width condition flags inverted found]
      exact (Guards.boolean_compare _ environment condition flags inverted nonzero found (bounded _ _ _ found)).symm

theorem checked_compare (width : Arm64.Width) (nonzero : Bool) (register : Reg) (offset : Addr)
    (values : Nat → Term) (result : Symbolic.Guard)
    (checked : Guards.guard (.compareBranch width nonzero register offset) values = some result) :
    result = comparison width nonzero (SClean.Expressions.read values register) ∧
      ∀ condition flags inverted,
        Symbolic.boolean (SClean.Expressions.read values register) = some (condition,flags,inverted) → condition.toNat < 14 := by
  unfold Guards.guard at checked
  cases found : Symbolic.boolean (SClean.Expressions.read values register) with
  | none =>
    simp only [found] at checked
    rw [compare_guard] at checked
    refine ⟨(Option.some.inj checked).symm,?_⟩
    intro condition flags inverted equal
    contradiction
  | some result =>
    obtain ⟨condition,flags,inverted⟩ := result
    simp only [found] at checked
    split at checked
    · rename_i bound
      rw [compare_guard] at checked
      refine ⟨(Option.some.inj checked).symm,?_⟩
      intro otherCondition otherFlags otherInverted equal
      cases Option.some.inj equal
      exact bound
    · contradiction

theorem sound (live : List Nat) (values : Nat → Term) (environment : Variable → Addr)
    (frame : Addr) (state : Arm64.State) (instruction : Instr) (result : Symbolic.Guard)
    (holds : Meaning live values environment frame state)
    (needed : ∀ summary, SPromote.Static.effects instruction = some summary → ∀ q ∈ summary.uses, q ∈ live)
    (checked : Guards.guard instruction values = some result) :
    Guards.eval environment result = predicate instruction state := by
  cases instruction with
  | branchCond condition offset =>
    have member : 32 ∈ live := needed ⟨[32],[]⟩ rfl 32 (by simp)
    have flags := holds 32 (Or.inl member) (by decide)
    change (values 32).eval environment = SPromote.WordView.flagsWord state.flags at flags
    simp only [Guards.guard,Symbolic.guard,Option.some.injEq] at checked
    rw [←checked,Guards.flagGuard_eval,flags,flags_roundtrip]
    rfl
  | compareBranch width nonzero register offset =>
    have read := meaning_read live values environment frame state holds register false (by
      intro q member
      apply needed (SPromote.Static.normalize ⟨SPromote.Static.register register,[]⟩) rfl q
      simpa only [SPromote.SummarySound.mem_normalize_uses] using member)
    obtain ⟨same,bounded⟩ := checked_compare width nonzero register offset values result checked
    rw [same,comparison_eval width nonzero _ environment bounded,read]
    rfl
  | testBranch nonzero register bit offset =>
    have read := meaning_read live values environment frame state holds register false (by
      intro q member
      apply needed (SPromote.Static.normalize ⟨SPromote.Static.register register,[]⟩) rfl q
      simpa only [SPromote.SummarySound.mem_normalize_uses] using member)
    simp only [Guards.guard,Symbolic.guard,Option.some.injEq] at checked
    rw [←checked]
    change (((SClean.Expressions.read values register).eval environment).getLsbD bit == nonzero) = _
    rw [read]
    rfl
  | _ => simp only [Guards.guard,Symbolic.guard] at checked; contradiction

end GuardMeaning
end STune.Split.Safety
