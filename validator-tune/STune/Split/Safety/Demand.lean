import STune.Split.Safety.LiveComplete
import STune.Split.Safety.Meaning

/-! [inferred] The direct finite support checks become explicit input and
carry premises for the actual scalar ISA theorem.
-- @ref LLP 0002.003#34-producers — interpret liveness only after checked demand closure.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem subset_sound (before after : List Nat) (checked : Live.subset before after = true) :
    ∀ q ∈ before, q ∈ after := fun q member => of_decide_eq_true (List.all_eq_true.mp checked q member)

theorem carry_sound (out live : List Nat) (defined : Nat) (checked : Live.carry out live defined = true) :
    ∀ q ∈ out, q ≠ defined → q ∈ live := fun q member => of_decide_eq_true (List.all_eq_true.mp checked q member)

theorem Cursor.source_live (cursor : Cursor) :
    Live.side (Local.sourceOption cursor.index) cursor.demand.sourceLive cursor.demand.sourceOut
      cursor.demand.memoryLive cursor.demand.memoryOut = true := by
  have checked := cursor.live_checked
  unfold Live.row at checked
  rw [cursor.coordinates.1,cursor.coordinates.2] at checked
  exact (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).1

theorem Cursor.target_live (cursor : Cursor) :
    Live.side (Local.targetOption cursor.index) cursor.demand.targetLive cursor.demand.targetOut
      cursor.demand.memoryLive cursor.demand.memoryOut = true := by
  have checked := cursor.live_checked
  unfold Live.row at checked
  rw [cursor.coordinates.1,cursor.coordinates.2] at checked
  exact (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).2

theorem Cursor.memory_live (cursor : Cursor) :
    Live.memory (Local.sourceOption cursor.index) cursor.demand.memoryLive cursor.demand.memoryOut = true := by
  have checked := cursor.live_checked
  unfold Live.row at checked
  rw [cursor.coordinates.1,cursor.coordinates.2] at checked
  exact (Bool.and_eq_true_iff.mp checked).2

theorem Cursor.source_form (cursor : Cursor) (instruction : Instr)
    (actual : Local.sourceOption cursor.index = some instruction) : Forms.instruction instruction = true := by
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  change ((Local.sourceOption cursor.index).toList.all Forms.instruction &&
    (Local.targetOption cursor.index).toList.all Forms.instruction && _) = true at checked
  have first := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).1
  rw [actual] at first
  exact List.all_eq_true.mp first instruction (by simp)

theorem Cursor.target_form (cursor : Cursor) (instruction : Instr)
    (actual : Local.targetOption cursor.index = some instruction) : Forms.instruction instruction = true := by
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  change ((Local.sourceOption cursor.index).toList.all Forms.instruction &&
    (Local.targetOption cursor.index).toList.all Forms.instruction && _) = true at checked
  have second := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).1).2
  rw [actual] at second
  exact List.all_eq_true.mp second instruction (by simp)

theorem scalar_compiled (instruction : Instr) (values next : Nat → Term)
    (checked : Symbolic.scalar instruction values = some next) :
    SClean.Symbolic.executeScalar instruction values = some next := by
  unfold Symbolic.scalar at checked
  cases found : SClean.Scalar.compile instruction values with
  | none => simp only [found,Bind.bind,Option.bind] at checked; contradiction
  | some action => simpa only [SClean.Symbolic.executeScalar,found,Bind.bind,Option.bind,Pure.pure] using checked

theorem scalar_supported (instruction : Instr) (values next : Nat → Term)
    (checked : Symbolic.scalar instruction values = some next) :
    SPromote.PureSound.supported instruction = true :=
  SClean.Split.Control.scalar_supported instruction values next (scalar_compiled instruction values next checked)

theorem side_scalar (instruction : Instr) (live out memoryLive memoryOut : List Nat)
    (supported : SPromote.PureSound.supported instruction = true) :
    Live.side (some instruction) live out memoryLive memoryOut = Live.scalar live out instruction := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl

theorem pure_form (instruction : Instr) (supported : SPromote.PureSound.supported instruction = true)
    (checked : Forms.instruction instruction = true) : SClean.PureForms.check instruction = true := by
  have equal : Forms.instruction instruction = (SClean.PureForms.check instruction && SPromote.PureSound.supported instruction) := by
    cases instruction <;> simp only [SPromote.PureSound.supported] at supported <;> first | contradiction | rfl
  rw [equal] at checked
  exact (Bool.and_eq_true_iff.mp checked).1

theorem scalar_demand (live out : List Nat) (instruction : Instr)
    (accepted : Live.scalar live out instruction = true) :
    SClean.DemandSound.CheckedEffects (Forms.scalarRow live out instruction) instruction := by
  simp only [Live.scalar,Bool.and_eq_true] at accepted
  refine ⟨of_decide_eq_true accepted.1.1,subset_sound _ _ accepted.1.2,?_⟩
  intro q member
  exact of_decide_eq_true (List.all_eq_true.mp accepted.2 q member)

theorem Cursor.source_scalar (cursor : Cursor) (instruction : Instr) (values next : Nat → Term)
    (actual : Local.sourceOption cursor.index = some instruction)
    (checked : Symbolic.scalar instruction values = some next) :
    SClean.DemandSound.CheckedEffects (Forms.scalarRow cursor.demand.sourceLive cursor.demand.sourceOut instruction) instruction := by
  have live := cursor.source_live
  rw [actual,side_scalar instruction _ _ _ _ (scalar_supported instruction values next checked)] at live
  exact scalar_demand _ _ instruction live

theorem Cursor.target_scalar (cursor : Cursor) (instruction : Instr) (values next : Nat → Term)
    (actual : Local.targetOption cursor.index = some instruction)
    (checked : Symbolic.scalar instruction values = some next) :
    SClean.DemandSound.CheckedEffects (Forms.scalarRow cursor.demand.targetLive cursor.demand.targetOut instruction) instruction := by
  have live := cursor.target_live
  rw [actual,side_scalar instruction _ _ _ _ (scalar_supported instruction values next checked)] at live
  exact scalar_demand _ _ instruction live

end STune.Split.Safety
