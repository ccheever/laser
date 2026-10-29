import SShape.Split.Values.MacroPaths

-- @ref LLP 0002.003#34-producers — name the four fixed macro interfaces and their total input-class specification.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def macroStart : Nat → Nat | 0 => 3362 | 1 => 3390 | 2 => 1844 | _ => 3934
def macroStop : Nat → Nat | 0 => 3376 | 1 => 3413 | 2 => 1867 | _ => 3967
def macroSrc : Nat → Fin 31 | 0 => 12 | 1 => 4 | 2 => 12 | _ => 4
def macroDst : Nat → Fin 31 | 3 => 7 | _ => 0

def classBool (number band : Nat) : Bool :=
  if number = 0 then decide (band ∈ [3,5,7]) else decide (band ∈ [1,3,5,7])

def classValue (number band : Nat) : Addr := if classBool number band then 1 else 0

def macroPredicate (number : Nat) (x : Addr) : Bool := if number = 0 then initialPredicate x else wordPredicate x

def macroInfo (number : Nat) : Certificate.Macro := Certificate.proposal.macros[number]?.getD default

theorem info_checked : ∀ number : Fin 4,
    (macroInfo number.val).start = macroStart number.val ∧ (macroInfo number.val).stop = macroStop number.val ∧
    (macroInfo number.val).src = (macroSrc number.val).val ∧ (macroInfo number.val).dst = (macroDst number.val).val := by decide +kernel

def initialNat (x : Nat) : Prop := ((65 ≤ x ∧ x ≤ 90) ∨ (97 ≤ x ∧ x ≤ 122)) ∨ x = 95
def wordNat (x : Nat) : Prop := initialNat x ∨ (48 ≤ x ∧ x ≤ 57)

theorem initial_nat (x : Addr) : initialPredicate x = true ↔ initialNat x.toNat := by
  simp only [initialPredicate,initialNat,Bool.or_eq_true,Bool.and_eq_true,BitVec.ule_eq_decide,
    Asm.beq_nat,decide_eq_true_eq]
  rfl

theorem word_nat (x : Addr) : wordPredicate x = true ↔ wordNat x.toNat := by
  simp only [wordPredicate,wordNat,Bool.or_eq_true,Bool.and_eq_true,initial_nat,BitVec.ule_eq_decide,decide_eq_true_eq]
  rfl

end SShape.Split.Values
