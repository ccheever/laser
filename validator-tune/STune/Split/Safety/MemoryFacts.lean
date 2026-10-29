import STune.Split.Safety.Demand
import STune.Split.Safety.Operands

/-! [inferred] Expose physical-register, address, carry and private-read
premises directly from the local typed checks.
-- @ref LLP 0002.003#34-producers — derive memory operands from the checked literal instructions.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem Cursor.source_bounds (cursor : Cursor) : RegisterBounds cursor.demand.sourceLive := by
  simpa only [Cursor.demand,cursor.coordinates.1,cursor.coordinates.2] using cursor.facts.sourceBounds

theorem Cursor.target_bounds (cursor : Cursor) : RegisterBounds cursor.demand.targetLive := by
  simpa only [Cursor.demand,cursor.coordinates.1,cursor.coordinates.2] using cursor.facts.targetBounds

theorem Cursor.source_out_bounds (cursor : Cursor) : RegisterBounds cursor.demand.sourceOut := by
  simpa only [Cursor.demand,cursor.coordinates.1,cursor.coordinates.2] using cursor.facts.sourceOutBounds

theorem Cursor.target_out_bounds (cursor : Cursor) : RegisterBounds cursor.demand.targetOut := by
  simpa only [Cursor.demand,cursor.coordinates.1,cursor.coordinates.2] using cursor.facts.targetOutBounds

theorem Cursor.memory_bounds (cursor : Cursor) : MemoryBounds cursor.demand.memoryLive := by
  simpa only [Cursor.demand,cursor.coordinates.1,cursor.coordinates.2] using cursor.facts.memoryBounds

theorem Cursor.memory_out_bounds (cursor : Cursor) : MemoryBounds cursor.demand.memoryOut := by
  simpa only [Cursor.demand,cursor.coordinates.1,cursor.coordinates.2] using cursor.facts.memoryOutBounds

theorem memory_form (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (checked : Forms.instruction (.memory load size rt rn mode) = true) :
    (size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31) ∧ Forms.mode mode = true := by
  simpa only [Forms.instruction,Bool.and_eq_true,decide_eq_true_eq] using checked

theorem mode_noWriteback (state : Arm64.State) (base : Reg) (mode : Address) (checked : Forms.mode mode = true) :
    (Arm64.address state base mode).2 = none := by
  cases mode with
  | offset _ => rfl
  | reg _ _ _ => rfl
  | pre _ | post _ => contradiction

theorem address_live (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some (.memory load size rt rn mode)) live out memoryLive memoryOut = true) :
    ∀ q ∈ SPromote.Static.register rn ++ SPromote.Static.addressInputs mode, q ∈ live :=
  subset_sound _ _ (Bool.and_eq_true_iff.mp checked).1

theorem load_carry (size : Size) (rt rn : Reg) (mode : Address) (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some (.memory true size rt rn mode)) live out memoryLive memoryOut = true) :
    ∀ q ∈ out, q ≠ rt.toNat → q ∈ live :=
  carry_sound out live rt.toNat (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).2).1

theorem store_carry (size : Size) (rt rn : Reg) (mode : Address) (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some (.memory false size rt rn mode)) live out memoryLive memoryOut = true) :
    ∀ q ∈ out, q ∈ live :=
  subset_sound _ _ (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).2).1

theorem load_memory (size : Size) (rt rn : Reg) (mode : Address) (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some (.memory true size rt rn mode)) live out memoryLive memoryOut = true) :
    Live.loadMemory size rt rn mode out memoryLive = true :=
  (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).2).2

theorem store_payload (size : Size) (rt rn : Reg) (mode : Address) (live out memoryLive memoryOut : List Nat)
    (checked : Live.side (some (.memory false size rt rn mode)) live out memoryLive memoryOut = true)
    (needed : Live.payloadNeeded (.memory false size rt rn mode) memoryOut = true) :
    ∀ q ∈ SPromote.Static.register rt, q ∈ live := by
  have payload := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp checked).2).2
  rw [needed,Bool.not_true,Bool.false_or] at payload
  exact subset_sound _ _ payload

theorem source_frame (cursor : Cursor) (load : Bool) (size : Size) (rt : Reg) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt 6 (.offset offset))) :
    size = .x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 := by
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  unfold Forms.site at checked
  rw [actual] at checked
  simp only [↓reduceIte,Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.2.1.1

theorem frame_target (cursor : Cursor) (load : Bool) (size : Size) (rt : Reg) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory load size rt 6 (.offset offset)))
    (otherLoad : Bool) (otherSize : Size) (otherRt otherRn : Reg) (otherMode : Address)
    (selected : Local.targetOption cursor.index = some (.memory otherLoad otherSize otherRt otherRn otherMode)) :
    otherRn = 6 ∧ otherMode = .offset offset := by
  have checked := Forms.checked cursor.index cursor.bounds.2.2
  unfold Forms.site at checked
  rw [actual,selected] at checked
  simp only [↓reduceIte,Bool.and_eq_true] at checked
  have mode := checked.2.1.2
  cases otherMode with
  | offset other =>
    have same : otherRn = 6 ∧ offset = other := of_decide_eq_true mode
    exact ⟨same.1,congrArg Address.offset same.2.symm⟩
  | reg _ _ _ | pre _ | post _ => contradiction

end STune.Split.Safety
