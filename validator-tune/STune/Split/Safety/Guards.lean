import STune.ScalarSound

/-!
[inferred] Give the syntactic Boolean/NZCV guard its actual ISA meaning.
Conditions AL/NV are deliberately excluded from Boolean inversion: toggling
their low bit does not negate the Arm condition predicate.
-- @ref LLP 0002.003#34-producers — interpret flag-branch recipes rather than assuming flag equality.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

namespace Guards

def eval (environment : Variable → Addr) : Symbolic.Guard → Bool
  | .literal value => value
  | .flag condition value => Arm64.condition (flagsOfBits ((value.eval environment).setWidth 4)) condition
  | .compare width nonzero value => (((value.eval environment).setWidth width.bits != 0) == nonzero)
  | .bit nonzero bit value => ((value.eval environment).getLsbD bit == nonzero)

def guard (instruction : Instr) (values : Nat → Term) : Option Symbolic.Guard :=
  match instruction with
  | .compareBranch _ _ register _ =>
    match Symbolic.boolean (read values register) with
    | some (condition,_,_) => if condition.toNat < 14 then Symbolic.guard instruction values else none
    | none => Symbolic.guard instruction values
  | _ => Symbolic.guard instruction values

theorem flagGuard_eval (environment : Variable → Addr) (condition : BitVec 4) (value : Term) :
    eval environment (Symbolic.flagGuard condition value) =
      Arm64.condition (flagsOfBits ((value.eval environment).setWidth 4)) condition := by
  cases value <;> rfl

theorem inverse_condition (flags : Flags) (condition : BitVec 4) (bound : condition.toNat < 14) :
    Arm64.condition flags (condition ^^^ 1) = !Arm64.condition flags condition := by
  have checked : ∀ n z c v : Bool, ∀ q : Fin 14,
      Arm64.condition ⟨n,z,c,v⟩ ((BitVec.ofNat 4 q.val) ^^^ 1) =
        !Arm64.condition ⟨n,z,c,v⟩ (BitVec.ofNat 4 q.val) := by decide +kernel
  simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
    checked flags.n flags.z flags.c flags.v ⟨condition.toNat,bound⟩

theorem boolean_eval (value : Term) (environment : Variable → Addr)
    (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (checked : Symbolic.boolean value = some (condition,flags,inverted)) :
    value.eval environment = if Arm64.condition (flagsOfBits ((flags.eval environment).setWidth 4)) condition != inverted
      then 0 else 1 := by
  induction value generalizing condition flags inverted with
  | input location => simp [Symbolic.boolean] at checked
  | literal value => simp [Symbolic.boolean] at checked
  | apply operation a b c d iha ihb ihc ihd =>
    unfold Symbolic.boolean at checked
    split at checked
    · rename_i matched selectedCondition ignored selectedFlags equal
      cases equal
      simp only [Option.some.injEq,Prod.mk.injEq] at checked
      obtain ⟨rfl,rfl,rfl⟩ := checked
      simp [Term.eval,Operation.eval,Arm64.Width.bits]
    · rename_i matched inner ignored extra equal
      cases equal
      cases found : Symbolic.boolean a with
      | none => simp only [found,Bind.bind,Option.bind] at checked; contradiction
      | some result =>
        obtain ⟨otherCondition,otherFlags,otherInverted⟩ := result
        simp only [found,Bind.bind,Option.bind,Pure.pure,Option.some.injEq,Prod.mk.injEq] at checked
        obtain ⟨rfl,rfl,rfl⟩ := checked
        have actual := iha otherCondition otherFlags otherInverted found
        simp only [Term.eval,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq,actual]
        cases otherInverted <;>
          cases pred : Arm64.condition (flagsOfBits ((otherFlags.eval environment).setWidth 4)) otherCondition <;>
          simp [pred]
    · contradiction

theorem boolean_values (value : Term) (environment : Variable → Addr)
    (condition : BitVec 4) (flags : Term) (inverted : Bool)
    (checked : Symbolic.boolean value = some (condition,flags,inverted)) :
    value.eval environment = 0 ∨ value.eval environment = 1 := by
  rw [boolean_eval value environment condition flags inverted checked]
  split <;> simp

theorem boolean_compare (value : Term) (environment : Variable → Addr)
    (condition : BitVec 4) (flags : Term) (inverted nonzero : Bool)
    (checked : Symbolic.boolean value = some (condition,flags,inverted))
    (bound : condition.toNat < 14) :
    (((value.eval environment) != 0) == nonzero) =
      eval environment (Symbolic.flagGuard (if nonzero != inverted then condition ^^^ 1 else condition) flags) := by
  rw [boolean_eval value environment condition flags inverted checked,flagGuard_eval]
  cases inverted <;> cases nonzero <;>
    simp only [Bool.false_eq_true,Bool.not_false,Bool.not_true,Bool.bne_false,Bool.bne_true,
      ↓reduceIte,inverse_condition _ condition bound]
  all_goals cases pred : Arm64.condition (flagsOfBits ((flags.eval environment).setWidth 4)) condition <;> decide +kernel

end Guards
end STune.Split.Safety
