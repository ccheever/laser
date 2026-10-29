import STune.Split.Values.Entry
import STune.Split.Values.ReplayChecks

/-!
[inferred] A symbolic boundary agreement gives actual common register values.
Boolean values are established before their zero tests become NZCV claims.
-- @ref LLP 0002.003#34-producers — restart actual block interpretations from checked output claims.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] common

theorem booleanTerm_sound (value : Term) (environment : Environment) (checked : booleanTerm value = true) :
    value.eval environment = 0 ∨ value.eval environment = 1 := by
  fun_induction booleanTerm value with
  | case1 bits => exact of_decide_eq_true checked
  | case2 condition c d =>
    simp only [Term.eval,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq]
    split
    · exact Or.inl rfl
    · exact Or.inr rfl
  | case3 inner c d ih =>
    simp only [Term.eval,Operation.eval,Arm64.Width.bits,BitVec.setWidth_eq]
    rcases ih checked with zero | one
    · rw [zero]
      exact Or.inr rfl
    · rw [one]
      exact Or.inl rfl
  | case4 => contradiction

theorem boolean_determined (value flags : Addr) (condition : BitVec 4)
    (boolean : value = 0 ∨ value = 1)
    (tested : ((value != 0) == false) = flagTest flags condition) : value = cset condition flags := by
  rw [cset_value]
  rcases boolean with rfl | rfl <;> cases result : flagTest flags condition <;> simp_all [booleanValue]

theorem view_register (state : Arm64.State) (q : Nat) (bound : q < 31) :
    state.readX (BitVec.ofNat 5 q) = SClean.Expressions.view state q := by
  have numeric : (BitVec.ofNat 5 q).toNat = q := by rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  simp only [Arm64.State.readX,numeric,bound,↓reduceDIte,SClean.Expressions.view]

theorem common_values (values : Symbolic.Pair) (environment : Environment) (source target : Arm64.State)
    (left : Holds values.source environment source) (right : Holds values.target environment target)
    (q : Nat) (valid : q < 31 ∨ q = 32 ∨ q = 33) (ordinary : q ≠ 30)
    (same : values.source q = values.target q) :
    SClean.Expressions.view source q = SClean.Expressions.view target q := by
  rw [←holds_view values.source environment source left q valid ordinary,
    ←holds_view values.target environment target right q valid ordinary,same]

theorem incoming_claim (block : Certificate.Block) (values : Symbolic.Pair) (environment : Environment)
    (source target : Arm64.State) (left : Holds values.source environment source)
    (right : Holds values.target environment target) (claim : Nat × Nat) (member : claim ∈ block.claims)
    (valid : block.claims.all (fun claim => decide (claim.1 < 31 ∧ claim.1 ≠ 30 ∧ claim.2 < 14)) = true)
    (incoming : Symbolic.incomingCheck block values = true) (booleans : booleanClaims block values = true)
    (safe : incomingSafe block values = true) :
    SClean.Expressions.view source claim.1 = cset (BitVec.ofNat 4 claim.2) (SClean.Expressions.view target 32) := by
  have bounds := of_decide_eq_true (List.all_eq_true.mp valid claim member)
  have sourceView := holds_view values.source environment source left claim.1 (Or.inl bounds.1) bounds.2.1
  have targetFlags := holds_view values.target environment target right 32 (by simp) (by decide)
  have boolean := booleanTerm_sound (values.source claim.1) environment (List.all_eq_true.mp booleans claim member)
  rw [sourceView] at boolean
  simp only [Symbolic.incomingCheck,Bool.and_eq_true] at incoming
  have checked := of_decide_eq_true (List.all_eq_true.mp incoming.2 claim member)
  have safe := List.all_eq_true.mp safe claim member
  let instruction := Instr.compareBranch .x64 false (BitVec.ofNat 5 claim.1) 0
  have numeric : (BitVec.ofNat 5 claim.1).toNat = claim.1 := by
    rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  have form : instructionForm instruction = true := by
    change decide ((BitVec.ofNat 5 claim.1).toNat ≠ 30) = true
    simp only [numeric,decide_eq_true_eq]
    exact bounds.2.1
  have interpreted := guard_sound instruction values.source _ environment source left form safe checked
  simp only [instruction,machineTest,Arm64.State.read,Arm64.Width.bits,BitVec.setWidth_eq,
    view_register source claim.1 bounds.1] at interpreted
  rw [flagGuard_value,targetFlags] at interpreted
  exact boolean_determined _ _ _ boolean (Option.some.inj interpreted)

theorem restart (block : Certificate.Block) (values : Symbolic.Pair) (environment : Environment)
    (source target : Arm64.State) (left : Holds values.source environment source)
    (right : Holds values.target environment target)
    (claimsValid : block.claims.all (fun claim => decide (claim.1 < 31 ∧ claim.1 ≠ 30 ∧ claim.2 < 14)) = true)
    (commonValid : ∀ q ∈ common block.start, q < 31 ∨ q = 32 ∨ q = 33)
    (commonOrdinary : ∀ q ∈ common block.start, q ≠ 30)
    (commonEqual : ∀ q ∈ common block.start, values.source q = values.target q)
    (stack : values.source 33 = values.target 33)
    (incoming : Symbolic.incomingCheck block values = true) (booleans : booleanClaims block values = true)
    (safe : incomingSafe block values = true) : EntryInvariant block source target := by
  refine ⟨?_,?_,?_,?_⟩
  · intro q member
    exact common_values values environment source target left right q (commonValid q member)
      (commonOrdinary q member) (commonEqual q member)
  · have equal := common_values values environment source target left right 33 (by simp) (by decide) stack
    simpa [SClean.Expressions.view] using equal
  · intro flags
    have checked := incoming
    simp only [Symbolic.incomingCheck,flags,Bool.not_true,Bool.false_or,Bool.and_eq_true,decide_eq_true_eq] at checked
    exact common_values values environment source target left right 32 (by simp) (by decide) checked.1
  · intro claim member
    exact incoming_claim block values environment source target left right claim member claimsValid incoming booleans safe

#print axioms restart
end STune.Split.Values
