import STune.Split.Memory.Metadata

/-!
[inferred] Checked symbolic branch predicates denote actual Arm64 branch
choices, including a Boolean CSET replaced by an NZCV condition.
-- @ref LLP 0002.003#34-producers — lift checked Boolean branch recipes to actual conditions.
-/
namespace STune.Split.Memory.GuardSound
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions SClean.Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def eval (environment : Environment) : Symbolic.Guard → Bool
  | .literal value => value
  | .flag condition term => Arm64.condition (flagsOfBits ((term.eval environment).setWidth 4)) condition
  | .compare width nonzero term => (((term.eval environment).setWidth width.bits) != 0) == nonzero
  | .bit nonzero bit term => ((term.eval environment).getLsbD bit) == nonzero

theorem flag (environment : Environment) (condition : BitVec 4) (term : Term) :
    eval environment (Symbolic.flagGuard condition term) =
      Arm64.condition (flagsOfBits ((term.eval environment).setWidth 4)) condition := by
  cases term <;> rfl

def comparison (nonzero : Bool) (value : Term) : Symbolic.Guard :=
  match value with
  | .literal bits => .literal ((bits != 0) == nonzero)
  | _ => match Symbolic.boolean value with
    | some (condition,flags,inverted) =>
      Symbolic.flagGuard (if nonzero != inverted then condition ^^^ 1 else condition) flags
    | none => .compare .x64 nonzero value

theorem boolean_shape (term : Term) (allowed : Metadata.booleanForm term = true)
    (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (computed : Symbolic.boolean term = some (condition,flags,inverted)) :
    ∃ c middle f, term = .apply (.select .x64 .csinc c) zero zero middle f ∧ c.toNat < 14 := by
  unfold Metadata.booleanForm at allowed
  split at allowed
  · exact ⟨_,_,_,rfl,of_decide_eq_true allowed⟩
  · rw [computed] at allowed
    contradiction

theorem comparison_eval (environment : Environment) (nonzero : Bool) (value : Term)
    (allowed : Metadata.booleanForm value = true) :
    eval environment (comparison nonzero value) = ((value.eval environment != 0) == nonzero) := by
  cases computed : Symbolic.boolean value with
  | none =>
    cases value <;> simp [comparison,computed,eval,Term.eval,Arm64.Width.bits]
  | some named =>
    obtain ⟨condition,flags,inverted⟩ := named
    obtain ⟨c,middle,f,rfl,bound⟩ := boolean_shape value allowed condition flags inverted computed
    have actual : Symbolic.boolean (.apply (.select .x64 .csinc c) zero zero middle f) = some (c,f,false) := by rfl
    have chosen : comparison nonzero (.apply (.select .x64 .csinc c) zero zero middle f) =
        Symbolic.flagGuard (if nonzero then c ^^^ 1 else c) f := by
      change (match Symbolic.boolean (.apply (.select .x64 .csinc c) zero zero middle f) with
        | some (condition,flags,inverted) => Symbolic.flagGuard (if nonzero != inverted then condition ^^^ 1 else condition) flags
        | none => Symbolic.Guard.compare .x64 nonzero (.apply (.select .x64 .csinc c) zero zero middle f)) = _
      rw [actual]
      cases nonzero <;> rfl
    rw [chosen,flag]
    cases nonzero <;>
      simp only [Bool.false_eq_true,↓reduceIte,Term.eval,zero,Operation.eval,
        Arm64.Width.bits,BitVec.setWidth_eq,Boolean.condition_flip _ c bound]
    all_goals cases selected : Arm64.condition (flagsOfBits ((f.eval environment).setWidth 4)) c <;> rfl

theorem compare (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : ScalarMeaning.Represents values environment frame state)
    (nonzero : Bool) (r : Reg) (offset : Addr) (notLink : r.toNat ≠ 30)
    (allowed : Metadata.guardForm (.compareBranch .x64 nonzero r offset) values = true)
    (guard : Symbolic.Guard) (computed : Symbolic.guard (.compareBranch .x64 nonzero r offset) values = some guard) :
    eval environment guard = ((state.read .x64 r != 0) == nonzero) := by
  have shape : Symbolic.guard (.compareBranch .x64 nonzero r offset) values =
      some (comparison nonzero (SClean.Expressions.read values r)) := by
    dsimp only [Symbolic.guard]
    cases term : SClean.Expressions.read values r with
    | literal bits => simp [comparison,Arm64.Width.bits]
    | input location => simp [comparison,Symbolic.boolean]
    | apply operation a b c d =>
      dsimp only [comparison]
      generalize Symbolic.boolean (.apply operation a b c d) = named
      cases named with
      | none => rfl
      | some named =>
        obtain ⟨condition,flags,inverted⟩ := named
        rfl

  have equal := Option.some.inj (shape.symm.trans computed)
  rw [←equal,comparison_eval environment nonzero _ allowed,
    ScalarMeaning.read values environment frame state holds r false notLink]
  rfl

theorem flags_roundtrip (bits : Arm64.Flags) :
    flagsOfBits ((SPromote.WordView.flagsWord bits).setWidth 4) = bits := by
  cases bits with
  | mk n z c v => cases n <;> cases z <;> cases c <;> cases v <;> rfl

theorem condition (values : Nat → Term) (environment : Environment) (frame : Addr) (state : Arm64.State)
    (holds : ScalarMeaning.Represents values environment frame state) (condition : BitVec 4) (offset : Addr)
    (guard : Symbolic.Guard) (computed : Symbolic.guard (.branchCond condition offset) values = some guard) :
    eval environment guard = Arm64.condition state.flags condition := by
  have represented := holds 32 (by simp [ScalarMeaning.Data]) (by decide +kernel)
  change (values 32).eval environment = SPromote.WordView.flagsWord state.flags at represented
  have shape : Symbolic.flagGuard condition (values 32) = guard := by
    simpa only [Symbolic.guard,Option.some.injEq] using computed
  rw [←shape,flag,represented,flags_roundtrip]

#print axioms comparison_eval
#print axioms compare
end STune.Split.Memory.GuardSound
