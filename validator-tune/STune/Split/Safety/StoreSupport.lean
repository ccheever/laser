import STune.Split.Safety.MemoryOrigins

/-! [inferred] A dead private payload may be unrepresented. If either routed
store exposes that case, frame the actual write away from the live data
rather than manufacturing GP equality from a syntactic payload name.
-- @ref LLP 0002.003#34-producers — derive exact active payload and private-frame store obligations.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem inactive_private (size : Size) (rt rn : Reg) (mode : Address) (out : List Nat)
    (inactive : Live.payloadNeeded (.memory false size rt rn mode) out = false) :
    ∃ offset, size = .x ∧ rn = 6 ∧ mode = .offset offset ∧ offset.toNat ∉ out := by
  dsimp only [Live.payloadNeeded] at inactive
  split at inactive
  · rename_i direct
    obtain ⟨rfl,rfl⟩ := direct
    cases mode with
    | offset offset => exact ⟨offset,rfl,rfl,rfl,of_decide_eq_false inactive⟩
    | reg _ _ _ | pre _ | post _ => contradiction
  · contradiction

theorem memory_carry_private (run : Run) (cursor : Cursor) (source : FragmentV1Machine.State)
    (rt rn : Reg) (off chosen : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory false .x rt rn (.offset off)))
    (base : source.machine.x 6 = run.a.frames)
    (address : (Arm64.address source.machine rn (.offset off)).1 = run.a.frames+chosen) :
    ∀ cell ∈ cursor.demand.memoryOut, cell ≠ chosen.toNat → cell ∈ cursor.demand.memoryLive := by
  have checked := cursor.memory_live
  rw [actual] at checked
  dsimp only [Live.memory] at checked
  by_cases direct : rn = 6
  · rw [if_pos ⟨rfl,direct⟩] at checked
    subst rn
    change source.machine.x 6+off = run.a.frames+chosen at address
    rw [base] at address
    have same : off = chosen := by bv_omega
    rw [same] at checked
    exact fun cell member => of_decide_eq_true (List.all_eq_true.mp checked cell member)
  · rw [if_neg (by rintro ⟨_,same⟩; exact direct same)] at checked
    exact fun cell member _ => subset_sound _ _ checked cell member

theorem memory_subset_store (cursor : Cursor) (size : Size) (rt rn : Reg) (off : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory false size rt rn (.offset off)))
    (nonprivate : ¬(size = .x ∧ rn = 6)) :
    ∀ cell ∈ cursor.demand.memoryOut, cell ∈ cursor.demand.memoryLive := by
  have checked := cursor.memory_live
  rw [actual] at checked
  simp only [Live.memory,if_neg nonprivate] at checked
  exact subset_sound _ _ checked

theorem store_payload_value (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State) (size : Size) (rt rn : Reg) (mode : Address) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory false size rt rn mode))
    (selected : Local.targetOption cursor.index = some (.memory false size otherRt otherRn otherMode))
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (firstNeeded : Live.payloadNeeded (.memory false size rt rn mode) cursor.demand.memoryOut = true)
    (secondNeeded : Live.payloadNeeded (.memory false size otherRt otherRn otherMode) cursor.demand.memoryOut = true)
    (terms : SClean.Expressions.read values.source rt = SClean.Expressions.read values.target otherRt) :
    source.machine.readX rt = target.machine.readX otherRt := by
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [selected] at targetLive
  have first := meaning_read _ _ environment run.a.frames source.machine left rt false
    (store_payload size rt rn mode _ _ _ _ sourceLive firstNeeded)
  have second := meaning_read _ _ environment run.a.frames target.machine right otherRt false
    (store_payload size otherRt otherRn otherMode _ _ _ _ targetLive secondNeeded)
  rw [terms] at first
  exact first.symm.trans second

theorem dead_private_inactive (size : Size) (rt rn : Reg) (mode : Address) (otherRn : Reg) (otherMode : Address) (out : List Nat)
    (dead : privatePayloadDead size rn mode otherRn otherMode out = true) :
    Live.payloadNeeded (.memory false size rt rn mode) out = false := by
  unfold privatePayloadDead at dead
  split at dead
  · rename_i offset other
    have facts := of_decide_eq_true dead
    simpa [Live.payloadNeeded] using facts.2
  · contradiction

theorem private_store_heap (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (heap : Heap run cursor.demand.memoryLive source target) (rt rn : Reg) (off : Addr) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory false .x rt rn (.offset off)))
    (selected : Local.targetOption cursor.index = some (.memory false .x otherRt otherRn otherMode))
    (chosen : Addr) (aligned : chosen.toNat%8 = 0) (within : chosen.toNat+8 ≤ 25904)
    (firstAddress : (Arm64.address source.machine rn (.offset off)).1 = run.a.frames+chosen)
    (secondAddress : (Arm64.address target.machine otherRn otherMode).1 = run.a.frames+chosen)
    (payload : source.machine.readX rt = target.machine.readX otherRt ∨ chosen.toNat ∉ cursor.demand.memoryOut) :
    Heap run cursor.demand.memoryOut (sourceStep cursor source) (targetStep cursor target) := by
  have form := memory_form false .x otherRt otherRn otherMode (cursor.target_form _ selected)
  rw [sourceStep,actual,targetStep,selected]
  exact heap_private_store run _ _ source target heap cursor.memory_out_bounds rt rn otherRt otherRn (.offset off) otherMode chosen aligned within
    rfl (mode_noWriteback target.machine otherRn otherMode form.2) firstAddress secondAddress
    (memory_carry_private run cursor source rt rn off chosen actual heap.sourceBase firstAddress) payload

end STune.Split.Safety
