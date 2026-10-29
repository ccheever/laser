import STune.Split.Safety.ValueSteps
import STune.Split.Safety.GuardMeaning
import STune.Split.Safety.Demand

/-! [inferred] A local table is restarted from its actual incoming scalar and
Boolean relations. The shared load names and target flags have already been
interpreted before any incoming Boolean claim is used here.
-- @ref LLP 0002.003#34-producers — justify local replay entry and predecessor Boolean claims.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

structure Start (a : EntryInput) (block : SClean.BlockData.Block) (source target : Arm64.State) : Prop where
  stack : source.sp = target.sp
  common : ∀ q, q ∈ (Local.rowAt block.context block.start).sourceLive →
    q ∈ (Local.rowAt block.context block.start).targetLive →
    SClean.Interpretation.valid q = true →
    SClean.Interpretation.view a.frames source q = SClean.Interpretation.view a.frames target q
  flags : (Local.tuneBlock block).flagsEqual = true → source.flags = target.flags
  claims : ∀ claim ∈ (Local.tuneBlock block).claims,
    SClean.Interpretation.view a.frames source claim.1 =
      if Arm64.condition target.flags (BitVec.ofNat 4 claim.2) then 0 else 1

def initialEnvironment (a : EntryInput) (source target : Arm64.State) : Variable → Addr := fun symbol =>
  if symbol.kind = 0 then SClean.Interpretation.view a.frames source symbol.location else
  if symbol.kind = 1 then SClean.Interpretation.view a.frames target symbol.location else
  if symbol.kind = 3 then a.imageBase else
  if symbol.kind = 4 then adrValue a symbol.index else 0

theorem initial_bases (a : EntryInput) (source target : Arm64.State) : Bases a (initialEnvironment a source target) := by
  exact ⟨rfl,fun _ => rfl⟩

theorem start_flags (a : EntryInput) (block : SClean.BlockData.Block) (source target : Arm64.State)
    (start : Start a block source target) :
    (if (Local.tuneBlock block).flagsEqual || decide (32 = 33 ∨
      (32 ∈ (Local.rowAt block.context block.start).sourceLive ∧ 32 ∈ (Local.rowAt block.context block.start).targetLive))
     then Replay.atom 0 0 32 else Replay.atom 1 0 32).eval (initialEnvironment a source target) =
      SPromote.WordView.flagsWord target.flags := by
  split
  · rename_i shared
    rcases Bool.or_eq_true_iff.mp shared with flags | common
    · have equal := start.flags flags
      simp [Replay.atom,Term.eval,initialEnvironment,SClean.Interpretation.view,SPromote.WordView.view,equal]
    · have member : 32 ∈ (Local.rowAt block.context block.start).sourceLive ∧
          32 ∈ (Local.rowAt block.context block.start).targetLive := by simpa using common
      exact start.common 32 member.1 member.2 (by decide)
  · rfl

theorem start_value (a : EntryInput) (block : SClean.BlockData.Block) (source target : Arm64.State)
    (start : Start a block source target) (q : Nat) :
    (let first := Local.rowAt block.context block.start
     let tune := Local.tuneBlock block
     let flags := if tune.flagsEqual || decide (32 = 33 ∨ (32 ∈ first.sourceLive ∧ 32 ∈ first.targetLive))
       then Replay.atom 0 0 32 else Replay.atom 1 0 32
     match tune.claims.find? (fun (claim : Nat × Nat) => claim.1 == q) with
     | none => Replay.atom 0 0 q
     | some claim => Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero flags).eval
       (initialEnvironment a source target) = SClean.Interpretation.view a.frames source q := by
  dsimp only
  cases found : (Local.tuneBlock block).claims.find? (fun (claim : Nat × Nat) => claim.1 == q) with
  | none => rfl
  | some claim =>
    have member := List.mem_of_find?_eq_some found
    have tested : (claim.1 == q) = true := List.find?_some (p := fun (item : Nat × Nat) => item.1 == q) (a := claim) found
    have equal : claim.1 = q := beq_iff_eq.mp tested
    have value := start.claims claim member
    rw [equal] at value
    unfold Symbolic.norm
    rw [Term.normalize_eval,apply_eval]
    simp only [Operation.eval,Arm64.Width.bits,Term.eval,zero,start_flags a block source target start,flags_roundtrip]
    exact value.symm

theorem initial_meaning (a : EntryInput) (block : SClean.BlockData.Block) (source target : Arm64.State)
    (start : Start a block source target) :
    Meaning (Local.rowAt block.context block.start).sourceLive (Replay.initial block).source
      (initialEnvironment a source target) a.frames source ∧
    Meaning (Local.rowAt block.context block.start).targetLive (Replay.initial block).target
      (initialEnvironment a source target) a.frames target := by
  have flags := start_flags a block source target start
  have value := start_value a block source target start
  constructor
  · intro q member allowed
    change (if q = 32 ∧ (Local.tuneBlock block).flagsEqual = true then _ else _ : Term).eval _ = _
    split
    · rename_i isFlags
      obtain ⟨rfl,shared⟩ := isFlags
      rw [flags]
      have equal := start.flags shared
      simp only [SClean.Interpretation.view,SPromote.WordView.flags]
      rw [equal]
      simp only [show (32 : Nat) ≠ 33 by decide,↓reduceIte]
    · exact value q
  · intro q member allowed
    change (if q = 32 then _ else if q = 33 ∨
      (q ∈ (Local.rowAt block.context block.start).sourceLive ∧ q ∈ (Local.rowAt block.context block.start).targetLive)
      then _ else _ : Term).eval _ = _
    split
    · rename_i isFlags
      subst q
      exact flags
    · split
      · rename_i common
        have current := value q
        dsimp only at current ⊢
        apply Eq.trans current
        rcases common with rfl | common
        · exact start.stack
        · exact start.common q common.1 common.2 allowed
      · rfl

theorem boolean_value (term : Term) (environment : Variable → Addr) (checked : Replay.boolean term = true) :
    term.eval environment = 0 ∨ term.eval environment = 1 := by
  cases term with
  | literal value => exact of_decide_eq_true checked
  | input symbol => contradiction
  | apply operation a b c d =>
    cases found : Symbolic.boolean (.apply operation a b c d) with
    | none => simp only [Replay.boolean,found,Option.isSome_none,Bool.false_eq_true] at checked
    | some result =>
      obtain ⟨condition,flags,inverted⟩ := result
      exact Guards.boolean_values _ environment condition flags inverted found

theorem incoming_claim (values : Replay.Pair) (environment : Variable → Addr) (q condition : Nat)
    (physical : q < 31) (boolean : Replay.boolean (values.source q) = true)
    (guard : Guards.guard (.compareBranch .x64 false (BitVec.ofNat 5 q) 0) values.source =
      some (Symbolic.flagGuard (BitVec.ofNat 4 condition) (values.target 32)))
    (flags : (values.target 32).eval environment = SPromote.WordView.flagsWord targetFlags) :
    (values.source q).eval environment = if Arm64.condition targetFlags (BitVec.ofNat 4 condition) then 0 else 1 := by
  have register : (BitVec.ofNat 5 q).toNat = q := by rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  obtain ⟨equal,bounded⟩ := GuardMeaning.checked_compare .x64 false (BitVec.ofNat 5 q) 0 values.source _ guard
  have evaluated := congrArg (Guards.eval environment) equal
  rw [Guards.flagGuard_eval,flags,flags_roundtrip,
    GuardMeaning.comparison_eval .x64 false _ environment bounded] at evaluated
  have read : SClean.Expressions.read values.source (BitVec.ofNat 5 q) = values.source q := by
    simp only [SClean.Expressions.read,register,physical,↓reduceIte]
  rw [read] at evaluated
  simp only [Arm64.Width.bits,BitVec.setWidth_eq] at evaluated
  rcases boolean_value (values.source q) environment boolean with zero | one
  · rw [zero] at evaluated ⊢
    have taken : Arm64.condition targetFlags (BitVec.ofNat 4 condition) = true := by exact evaluated
    simp only [taken,↓reduceIte]
  · rw [one] at evaluated ⊢
    have untaken : Arm64.condition targetFlags (BitVec.ofNat 4 condition) = false := by exact evaluated
    simp only [untaken,Bool.false_eq_true,↓reduceIte]

end STune.Split.Safety
