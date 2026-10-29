import STune.Split.Control.Address
import STune.Split.Control.LocalPredicates
import STune.Split.Control.Replay

/-!
[inferred] Checked incoming expressions yield concrete data equalities and
Boolean claims in the next actual block entry.
-- @ref LLP 0002.003#34-producers — discharge the machine meaning of block-edge assumptions.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] proposal controlLive bundle SClean.bundle

theorem incoming_common (block : Block) (values : Symbolic.Pair) (environment : Variable → Addr)
    (source target : Arm64.State) (left : DataHolds values.source environment source)
    (right : DataHolds values.target environment target) (checked : replayIncoming block values = true) :
    ∀ q, dataLocation q → entryCommon block q → view source q = view target q := by
  simp only [replayIncoming,Bool.and_eq_true] at checked
  intro q valid common
  have bound : q < 34 := by rcases valid.1 with physical | rfl | rfl <;> omega
  have equal := List.all_eq_true.mp checked.1.1 q (List.mem_range.mpr bound)
  simp [valid,common] at equal
  exact (left q valid).symm.trans ((congrArg (fun term : Term => term.eval environment) equal).trans (right q valid))

theorem incoming_flags (block : Block) (values : Symbolic.Pair) (environment : Variable → Addr)
    (source target : Arm64.State) (left : DataHolds values.source environment source)
    (right : DataHolds values.target environment target) (checked : replayIncoming block values = true)
    (equal : block.flagsEqual = true) : source.flags = target.flags := by
  simp only [replayIncoming,Bool.and_eq_true] at checked
  have incoming := checked.1.2
  simp only [Symbolic.incomingCheck,Bool.and_eq_true,equal,Bool.not_true,Bool.false_or,decide_eq_true_eq] at incoming
  have word : SPromote.WordView.flagsWord source.flags = SPromote.WordView.flagsWord target.flags :=
    (left 32 (by simp [dataLocation])).symm.trans
      ((congrArg (fun term : Term => term.eval environment) incoming.1).trans (right 32 (by simp [dataLocation])))
  have flags := congrArg (fun word : Addr => Arm64.flagsOfBits (word.setWidth 4)) word
  simpa only [flags_roundtrip] using flags

theorem read_physical (values : Nat → Term) (q : Nat) (bound : q < 31) :
    read values (BitVec.ofNat 5 q) = values q := by
  simp only [SClean.Expressions.read,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show q < 2^5 by omega),bound,↓reduceIte]

theorem bit_boolean (value : Term) (checked : bitCheck value = true)
    (recognized : (Symbolic.boolean value).isSome = true) : BooleanTerm value := by
  cases value with
  | literal bits => cases recognized
  | input symbol => cases checked
  | apply op a b c d => exact boolean_check_sound _ checked

theorem incoming_claims (block : Block) (values : Symbolic.Pair) (environment : Variable → Addr)
    (source target : Arm64.State) (left : DataHolds values.source environment source)
    (right : DataHolds values.target environment target) (checked : replayIncoming block values = true)
    (bounds : ∀ claim ∈ block.claims, claim.1 < 31)
    (ordinary : ∀ claim ∈ block.claims, claim.1 ≠ 30) : EntryClaims block source target := by
  simp only [replayIncoming,Bool.and_eq_true] at checked
  have incoming := checked.1.2
  simp only [Symbolic.incomingCheck,Bool.and_eq_true] at incoming
  intro claim member
  have bound := bounds claim member
  have data := ordinary claim member
  have guard := of_decide_eq_true (List.all_eq_true.mp incoming.2 claim member)
  have bits := List.all_eq_true.mp checked.2 claim member
  have actual := guard_sound_data_local (.compareBranch .x64 false (BitVec.ofNat 5 claim.1) 0)
    values.source environment source left (by
      change (BitVec.ofNat 5 claim.1).toNat ≠ 30
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show claim.1 < 2^5 by omega)] using data)
    (by
      intro recognized
      rw [read_physical values.source claim.1 bound] at recognized ⊢
      exact bit_boolean _ bits recognized)
    (Symbolic.flagGuard (BitVec.ofNat 4 claim.2) (values.target 32)) guard
  have flags : guardValue environment (Symbolic.flagGuard (BitVec.ofNat 4 claim.2) (values.target 32)) =
      Arm64.condition target.flags (BitVec.ofNat 4 claim.2) := by
    rw [flag_guard_value,right 32 (by simp [dataLocation])]
    simp only [view,show ¬ (32 : Nat) < 31 by decide,↓reduceDIte,↓reduceIte,flags_roundtrip]
  rw [flags] at actual
  have bit := bit_check_sound _ bits environment
  have value := read_data values.source environment source left (BitVec.ofNat 5 claim.1) false
    (by
      change (BitVec.ofNat 5 claim.1).toNat ≠ 30
      simpa only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show claim.1 < 2^5 by omega)] using data)
  rw [read_physical values.source claim.1 bound] at value
  rw [value] at bit
  simp only [predicate,Arm64.State.read,Arm64.Width.bits,BitVec.setWidth_eq,Option.some.injEq] at actual
  cases selected : Arm64.condition target.flags (BitVec.ofNat 4 claim.2) <;>
    rcases bit with zero | one <;> simp_all [Arm64.Width.bits]

end STune.Split.Control
