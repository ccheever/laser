import STune.ScalarSound

/-!
[inferred] Boolean/NZCV conversion needs actual evaluation, including the
condition-code inverse law. All constants are interpreted by the fixed ISA.
-- @ref LLP 0002.003#34-producers — interpret selected branch guards in machine states.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def guardValue (environment : Variable → Addr) : Symbolic.Guard → Bool
  | .literal value => value
  | .flag condition value => Arm64.condition (Arm64.flagsOfBits ((value.eval environment).setWidth 4)) condition
  | .compare width nonzero value => (((value.eval environment).setWidth width.bits != 0) == nonzero)
  | .bit nonzero bit value => ((value.eval environment).getLsbD bit == nonzero)

def predicate (instruction : Instr) (state : Arm64.State) : Option Bool :=
  match instruction with
  | .branchCond condition _ => some (Arm64.condition state.flags condition)
  | .compareBranch width nonzero register _ => some ((state.read width register != 0) == nonzero)
  | .testBranch nonzero register bit _ => some ((state.readX register).getLsbD bit == nonzero)
  | _ => none

theorem inverse_condition (flags : Arm64.Flags) (condition : BitVec 4)
    (bound : condition.toNat < 14) :
    Arm64.condition flags (condition ^^^ 1) = !Arm64.condition flags condition := by
  rcases flags with ⟨n,z,c,v⟩
  have alternatives : condition = 0 ∨ condition = 1 ∨ condition = 2 ∨ condition = 3 ∨
      condition = 4 ∨ condition = 5 ∨ condition = 6 ∨ condition = 7 ∨ condition = 8 ∨
      condition = 9 ∨ condition = 10 ∨ condition = 11 ∨ condition = 12 ∨ condition = 13 := by bv_omega
  rcases alternatives with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;>
    cases n <;> cases z <;> cases c <;> cases v <;> decide +kernel

theorem flag_guard_value (environment : Variable → Addr) (condition : BitVec 4) (value : Term) :
    guardValue environment (Symbolic.flagGuard condition value) =
      Arm64.condition (Arm64.flagsOfBits ((value.eval environment).setWidth 4)) condition := by
  cases value <;> rfl

/-- The only Boolean constructors recognized by the frozen checker. -/
inductive BooleanTerm : Term → Prop
  | cset (condition : BitVec 4) (flags : Term) (bound : condition.toNat < 14) :
      BooleanTerm (.apply (.select .x64 .csinc condition) (.literal 0) (.literal 0) zero flags)
  | invert (inner : Term) (boolean : BooleanTerm inner) :
      BooleanTerm (.apply (.logic .x64 .eor false false) inner (.literal 1) zero zero)

theorem boolean_value (value : Term) (boolean : BooleanTerm value)
    (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (found : Symbolic.boolean value = some (condition,flags,inverted)) (environment : Variable → Addr) :
    condition.toNat < 14 ∧
    value.eval environment =
      (if (Arm64.condition (Arm64.flagsOfBits ((flags.eval environment).setWidth 4)) condition) != inverted then 0 else 1) := by
  induction boolean generalizing condition flags inverted with
  | cset c f bound =>
    change some (c,f,false) = some (condition,flags,inverted) at found
    simp only [Option.some.injEq,Prod.mk.injEq] at found
    rcases found with ⟨rfl,rfl,rfl⟩
    refine ⟨bound,?_⟩
    simp only [Term.eval,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq,zero]
    split <;> simp_all <;> rfl
  | invert inner boolean ih =>
    change (Symbolic.boolean inner).bind (fun (c,f,inv) => some (c,f,!inv)) = some (condition,flags,inverted) at found
    cases innerFound : Symbolic.boolean inner with
    | none => simp [innerFound] at found
    | some triple =>
      obtain ⟨c,f,inv⟩ := triple
      simp only [innerFound,Bind.bind,Option.bind,Pure.pure,Option.some.injEq,Prod.mk.injEq] at found
      rcases found with ⟨rfl,rfl,rfl⟩
      obtain ⟨bound,equal⟩ := ih c f inv innerFound
      refine ⟨bound,?_⟩
      rw [Term.eval,equal]
      cases inv <;> cases cond : Arm64.condition (Arm64.flagsOfBits ((f.eval environment).setWidth 4)) c <;>
        simp [Operation.eval,Arm64.Width.bits,Term.eval,cond]

theorem boolean_compare (value : Term) (boolean : BooleanTerm value)
    (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (found : Symbolic.boolean value = some (condition,flags,inverted))
    (environment : Variable → Addr) (width : Arm64.Width) (nonzero : Bool) :
    (((value.eval environment).setWidth width.bits != 0) == nonzero) =
      guardValue environment (Symbolic.flagGuard
        (if nonzero != inverted then condition ^^^ 1 else condition) flags) := by
  obtain ⟨bound,equal⟩ := boolean_value value boolean condition flags inverted found environment
  rw [flag_guard_value,equal]
  have inverse := inverse_condition (Arm64.flagsOfBits ((flags.eval environment).setWidth 4)) condition bound
  cases width <;> cases nonzero <;> cases inverted <;>
    cases cond : Arm64.condition (Arm64.flagsOfBits ((flags.eval environment).setWidth 4)) condition <;>
    simp_all [Arm64.Width.bits]

theorem guard_sound (instruction : Instr) (values : Nat → Term)
    (environment : Variable → Addr) (state : Arm64.State)
    (holds : Holds values environment state)
    (booleans : ∀ register, (Symbolic.boolean (read values register)).isSome = true →
      BooleanTerm (read values register)) (guard : Symbolic.Guard)
    (found : Symbolic.guard instruction values = some guard) :
    predicate instruction state = some (guardValue environment guard) := by
  cases instruction <;> simp only [Symbolic.guard] at found
  case branchCond condition off =>
    cases found
    rw [predicate,flag_guard_value,holds 32 (by simp)]
    simp [view,flags_roundtrip]
  case compareBranch width nonzero register off =>
    generalize termEq : read values register = term at found
    cases term with
    | literal bits =>
      cases found
      have actual := read_eval values environment state holds register false
      rw [termEq] at actual
      simpa only [predicate,guardValue,Term.eval,Arm64.State.read,←actual] using rfl
    | input v =>
      change some (.compare width nonzero (.input v)) = some guard at found
      cases found
      simp only [predicate,guardValue,←read_eval values environment state holds register false,termEq,Arm64.State.read]
    | apply op a b c d =>
      cases boolFound : Symbolic.boolean (.apply op a b c d) with
      | none =>
        simp only [boolFound] at found
        cases found
        simp only [predicate,guardValue,←read_eval values environment state holds register false,termEq,Arm64.State.read]
      | some triple =>
        obtain ⟨condition,flags,inverted⟩ := triple
        simp only [boolFound] at found
        cases found
        have boolean := booleans register (by rw [termEq,boolFound]; rfl)
        rw [termEq] at boolean
        have equal := boolean_compare _ boolean condition flags inverted boolFound environment width nonzero
        simpa only [predicate,Arm64.State.read,←read_eval values environment state holds register false,termEq] using congrArg some equal
  case testBranch nonzero register bit off =>
    cases found
    simp only [predicate,guardValue,read_eval values environment state holds register false]
  all_goals contradiction

#print axioms boolean_value
#print axioms guard_sound
end STune.Split.Control
