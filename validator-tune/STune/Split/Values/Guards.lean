import STune.Split.Values.State

/-!
[inferred] Boolean branch recipes are interpreted on actual NZCV bits.
The complement rule excludes the two unconditional condition encodings.
-- @ref LLP 0002.003#34-producers — interpret checked Boolean branch recipes.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def flagTest (value : Addr) (condition : BitVec 4) : Bool :=
  Arm64.condition (Arm64.flagsOfBits (value.setWidth 4)) condition

def booleanValue (condition inverted : Bool) : Addr :=
  if condition != inverted then 0 else 1

theorem complement (value : Addr) (condition : BitVec 4) (bound : condition.toNat < 14) :
    flagTest value (condition ^^^ 1) = !(flagTest value condition) := by
  have finite : ∀ bits condition : BitVec 4, condition.toNat < 14 →
      Arm64.condition (Arm64.flagsOfBits bits) (condition ^^^ 1) =
        !(Arm64.condition (Arm64.flagsOfBits bits) condition) := by decide +kernel
  exact finite _ condition bound

theorem boolean_sound (value : Term) (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (found : Symbolic.boolean value = some (condition,flags,inverted)) (environment : Environment) :
    value.eval environment = booleanValue (flagTest (flags.eval environment) condition) inverted := by
  fun_induction Symbolic.boolean value generalizing condition flags inverted with
  | case1 cond a b =>
    simp only [Option.some.injEq,Prod.mk.injEq] at found
    rcases found with ⟨rfl,rfl,rfl⟩
    simp [Term.eval,Operation.eval,Arm64.Width.bits,booleanValue,flagTest]
  | case2 inner c d ih =>
    cases recursive : Symbolic.boolean inner with
    | none => simp [recursive] at found
    | some result =>
      rcases result with ⟨cond,fl,inv⟩
      simp only [recursive,Bind.bind,Option.bind,Pure.pure,Option.some.injEq,Prod.mk.injEq] at found
      rcases found with ⟨rfl,rfl,rfl⟩
      have prior := ih cond fl inv recursive
      simp only [Term.eval,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq]
      rw [prior]
      cases inv <;> cases flagTest (fl.eval environment) cond <;> rfl
  | case3 => contradiction

def guardValue (environment : Environment) : Symbolic.Guard → Bool
  | .literal value => value
  | .flag condition flags => flagTest (flags.eval environment) condition
  | .compare width nonzero value => ((value.eval environment).setWidth width.bits != 0) == nonzero
  | .bit nonzero bit value => (value.eval environment).getLsbD bit == nonzero

def machineTest (instruction : Instr) (state : Arm64.State) : Option Bool :=
  match instruction with
  | .branchCond condition _ => some (Arm64.condition state.flags condition)
  | .compareBranch width nonzero register _ => some ((state.read width register != 0) == nonzero)
  | .testBranch nonzero register bit _ => some ((state.readX register).getLsbD bit == nonzero)
  | _ => none

def guardSafe (instruction : Instr) (values : Nat → Term) : Bool :=
  match instruction with
  | .compareBranch _ _ register _ =>
    match Symbolic.boolean (read values register) with
    | some (condition,_,_) => decide (condition.toNat < 14)
    | none => true
  | _ => true

theorem flagGuard_value (condition : BitVec 4) (flags : Term) (environment : Environment) :
    guardValue environment (Symbolic.flagGuard condition flags) = flagTest (flags.eval environment) condition := by
  cases flags <;> rfl

theorem boolean_compare (width : Arm64.Width) (nonzero condition inverted : Bool) :
    (((booleanValue condition inverted).setWidth width.bits != 0) == nonzero) =
      if nonzero != inverted then !condition else condition := by
  cases width <;> cases nonzero <;> cases condition <;> cases inverted <;> decide +kernel

theorem guard_sound (instruction : Instr) (values : Nat → Term) (guard : Symbolic.Guard)
    (environment : Environment) (state : Arm64.State) (holds : Holds values environment state)
    (form : instructionForm instruction = true) (safe : guardSafe instruction values = true)
    (checked : Symbolic.guard instruction values = some guard) :
    machineTest instruction state = some (guardValue environment guard) := by
  cases instruction with
  | branchCond condition offset =>
    simp only [Symbolic.guard,Option.some.injEq] at checked
    subst guard
    rw [flagGuard_value]
    have flags := holds_view values environment state holds 32 (by simp) (by decide)
    simp only [SClean.Expressions.view,show ¬(32 : Nat) < 31 by decide,↓reduceDIte,↓reduceIte] at flags
    simp only [machineTest,flagTest,flags,SClean.Expressions.flags_roundtrip]
  | compareBranch width nonzero register offset =>
    have ordinary : register.toNat ≠ 30 := of_decide_eq_true form
    have readValue := read_holds values environment state holds register false ordinary
    simp only [Symbolic.guard] at checked
    split at checked
    · rename_i bits literal
      simp only [Option.some.injEq] at checked
      subst guard
      have actual : state.readX register = bits := by rw [←readValue,literal]; rfl
      simp only [machineTest,Arm64.State.read,actual,guardValue]
    · rename_i nonliteral
      split at checked
      · rename_i condition flags inverted boolean
        simp only [Option.some.injEq] at checked
        subst guard
        rw [flagGuard_value]
        have bound : condition.toNat < 14 := by
          simpa only [guardSafe,boolean,decide_eq_true_eq] using safe
        have actual : state.readX register = booleanValue (flagTest (flags.eval environment) condition) inverted :=
          readValue.symm.trans (boolean_sound _ _ _ _ boolean environment)
        simp only [machineTest,Arm64.State.read,actual,boolean_compare]
        split <;> simp_all only [complement]
      · simp only [Option.some.injEq] at checked
        subst guard
        simp only [machineTest,Arm64.State.read,guardValue,readValue]
  | testBranch nonzero register bit offset =>
    have ordinary : register.toNat ≠ 30 := of_decide_eq_true form
    simp only [Symbolic.guard,Option.some.injEq] at checked
    subst guard
    simp only [machineTest,guardValue,read_holds values environment state holds register false ordinary]
  | _ => contradiction

#print axioms boolean_sound
#print axioms guard_sound
end STune.Split.Values
