import STune.Split.Safety.StoreSupport

/-! [inferred] Prove byte preservation from active payload equality or the
actual dead private footprint. Address routing and indexed modes may differ;
all writes retain the same numerical address and width.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve demanded bytes without equating dead private data.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem ordinary_store_heap (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State) (heap : Heap run cursor.demand.memoryLive source target)
    (size : Size) (rt rn : Reg) (off : Addr) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory false size rt rn (.offset off)))
    (selected : Local.targetOption cursor.index = some (.memory false size otherRt otherRn otherMode))
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (ordinary : rt.toNat ≠ 30)
    (address : (Arm64.address source.machine rn (.offset off)).1 = (Arm64.address target.machine otherRn otherMode).1)
    (payloadCheck : rt.toNat = 30 ∧ otherRt.toNat = 30 ∨
      privatePayloadDead size rn (.offset off) otherRn otherMode cursor.demand.memoryOut = true ∨
      SClean.Expressions.read values.source rt = SClean.Expressions.read values.target otherRt) :
    Heap run cursor.demand.memoryOut (sourceStep cursor source) (targetStep cursor target) := by
  by_cases firstNeeded : Live.payloadNeeded (.memory false size rt rn (.offset off)) cursor.demand.memoryOut = true
  · by_cases secondNeeded : Live.payloadNeeded (.memory false size otherRt otherRn otherMode) cursor.demand.memoryOut = true
    · have terms : SClean.Expressions.read values.source rt = SClean.Expressions.read values.target otherRt := by
        rcases payloadCheck with saved | dead | equal
        · exact False.elim (ordinary saved.1)
        · have inactive := dead_private_inactive size rt rn (.offset off) otherRn otherMode cursor.demand.memoryOut dead
          rw [inactive] at firstNeeded
          contradiction
        · exact equal
      have payload := store_payload_value run cursor values environment source target size rt rn (.offset off) otherRt otherRn otherMode
        actual selected left right firstNeeded secondNeeded terms
      by_cases direct : size = .x ∧ rn = 6
      · obtain ⟨rfl,rfl⟩ := direct
        obtain ⟨_word,aligned,within⟩ := source_frame cursor false .x rt off actual
        have sourceAddress : (Arm64.address source.machine 6 (.offset off)).1 = run.a.frames+off := by
          change source.machine.x 6+off = _
          rw [heap.sourceBase]
        exact private_store_heap run cursor source target heap rt 6 off otherRt otherRn otherMode actual selected off aligned within
          sourceAddress (address.symm.trans sourceAddress) (Or.inl payload)
      · have sourceForm := memory_form false size rt rn (.offset off) (cursor.source_form _ actual)
        have targetForm := memory_form false size otherRt otherRn otherMode (cursor.target_form _ selected)
        rw [sourceStep,actual,targetStep,selected]
        exact heap_common_store run _ _ source target heap (memory_subset_store cursor size rt rn off actual direct)
          size rt rn otherRt otherRn (.offset off) otherMode sourceForm.1.1 rfl
          (mode_noWriteback target.machine otherRn otherMode targetForm.2) address payload
    · have inactive := Bool.eq_false_iff.mpr secondNeeded
      obtain ⟨chosen,rfl,rfl,modeEq,dead⟩ := inactive_private size otherRt otherRn otherMode cursor.demand.memoryOut inactive
      subst otherMode
      have bounds := Operands.private_bounds false otherRt chosen (Operands.target cursor.index cursor.bounds.2.2 _ selected)
      have targetAddress : (Arm64.address target.machine 6 (.offset chosen)).1 = run.a.frames+chosen := by
        change target.machine.x 6+chosen = _
        rw [heap.targetBase]
      exact private_store_heap run cursor source target heap rt rn off otherRt 6 (.offset chosen) actual selected chosen bounds.1 bounds.2
        (address.trans targetAddress) targetAddress (Or.inr dead)
  · have inactive := Bool.eq_false_iff.mpr firstNeeded
    obtain ⟨chosen,rfl,rfl,modeEq,dead⟩ := inactive_private size rt rn (.offset off) cursor.demand.memoryOut inactive
    have same : off = chosen := Address.offset.inj modeEq
    subst chosen
    obtain ⟨_word,aligned,within⟩ := source_frame cursor false .x rt off actual
    have sourceAddress : (Arm64.address source.machine 6 (.offset off)).1 = run.a.frames+off := by
      change source.machine.x 6+off = _
      rw [heap.sourceBase]
    exact private_store_heap run cursor source target heap rt 6 off otherRt otherRn otherMode actual selected off aligned within
      sourceAddress (address.symm.trans sourceAddress) (Or.inr dead)

theorem saved_store_heap (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (heap : Heap run cursor.demand.memoryLive source target) (off : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory false .x 30 6 (.offset off))) :
    Heap run cursor.demand.memoryOut (sourceStep cursor source) (targetStep cursor target) := by
  have selected := saved_target cursor false .x 6 off actual
  have original := saved_source cursor false off actual
  have link := (SClean.LinkForms.source cursor.index false off original cursor.link_forms).2.2
  have dead : off.toNat ∉ cursor.demand.memoryOut := by
    intro member
    exact (cursor.memory_out_bounds off.toNat member).2.2 link
  obtain ⟨_word,aligned,within⟩ := source_frame cursor false .x 30 off actual
  have firstAddress : (Arm64.address source.machine 6 (.offset off)).1 = run.a.frames+off := by
    change source.machine.x 6+off = _
    rw [heap.sourceBase]
  have secondAddress : (Arm64.address target.machine 6 (.offset off)).1 = run.a.frames+off := by
    change target.machine.x 6+off = _
    rw [heap.targetBase]
  exact private_store_heap run cursor source target heap 30 6 off 30 6 (.offset off) actual selected off aligned within firstAddress secondAddress (Or.inr dead)

end STune.Split.Safety
