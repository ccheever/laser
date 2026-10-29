import STune.Split.Safety.StoreHeap
import STune.Split.Safety.Plain

/-! [inferred] Store permission is transferred from the actual clean access;
byte/ghost preservation and protected saved-link semantics are established
independently before advancing the safety simulation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close actual routed store semantics.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem ordinary_store_outside (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (heap : Heap run cursor.demand.memoryLive source target)
    (size : Size) (rt rn : Reg) (off : Addr) (ordinary : rt.toNat ≠ 30)
    (actual : Local.sourceOption cursor.index = some (.memory false size rt rn (.offset off)))
    (oldValues : SClean.Symbolic.Pair)
    (oldChecked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some oldValues) :
    SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address source.machine rn (.offset off)).1 size.bytes := by
  by_cases direct : rn = 6
  · subst rn
    obtain ⟨rfl,aligned,within⟩ := source_frame cursor false size rt off actual
    have raw : rt ≠ 30 := by intro equal; exact ordinary (congrArg BitVec.toNat equal)
    have notLink := direct_nonlink cursor false rt off raw actual
    change SPromote.Scope.Outside run.a.frames SPromote.Context.links (source.machine.x 6+off) 8
    rw [heap.sourceBase]
    exact private_outside run.a.frames run.entry.frameNoWrap off aligned within notLink
  · have form := memory_form false size rt rn (.offset off) (cursor.source_form _ actual)
    let input : Fin 31 := ⟨rt.toNat,form.1.2.1⟩
    let base : Fin 31 := ⟨rn.toNat,form.1.2.2⟩
    have inputEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt form.1.2.1
    have baseEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn form.1.2.2
    have nonframe : base.val ≠ 6 := by intro equal; apply direct; apply BitVec.eq_of_toNat_eq; exact equal
    have rewritten := actual
    rw [inputEq,baseEq] at rewritten
    have outside := indirect_store_outside old cursor sources source invariant size input base off nonframe form.1.1 rewritten oldValues oldChecked
    rw [sameInput] at outside
    rw [baseEq]
    simpa only [Arm64.address,Arm64.State.readX,Recipe.reg_toNat,base.isLt,↓reduceDIte] using outside

theorem row_store (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (size : Size) (rt rn : Reg) (mode : Address) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory false size rt rn mode))
    (selected : Local.targetOption cursor.index = some (.memory false size otherRt otherRn otherMode))
    (sourceSafe : OptionalSafe (Local.sourceOption cursor.index) source)
    (address : (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine otherRn otherMode).1)
    (nextHeap : Heap run cursor.demand.memoryOut (sourceStep cursor source) (targetStep cursor target))
    (afterOrigins : AfterOrigins run cursor (targetStep cursor target))
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor (Replay.interpret before) source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  have sourceForm := memory_form false size rt rn mode (cursor.source_form _ actual)
  have targetForm := memory_form false size otherRt otherRn otherMode (cursor.target_form _ selected)
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [selected] at targetLive
  refine ⟨?_,⟨environment,?_,?_,bases⟩,nextHeap,afterOrigins,
    sequential_pc run cursor source target sourcePC active.pc ?_ ?_⟩
  · rw [selected]
    intro candidate member
    cases List.mem_singleton.mp member
    apply memory_safe source target false size rt rn otherRt otherRn mode otherMode active.heap.regions active.heap.ghosts address
    exact sourceSafe _ (by rw [actual]; simp)
  · rw [sourceStep,actual]
    exact meaning_store _ _ _ environment run.a.frames source.machine size rt rn mode left cursor.source_out_bounds
      (store_carry size rt rn mode _ _ _ _ sourceLive) sourceForm.1.1 (mode_noWriteback source.machine rn mode sourceForm.2)
  · rw [targetStep,selected]
    exact meaning_store _ _ _ environment run.a.frames target.machine size otherRt otherRn otherMode right cursor.target_out_bounds
      (store_carry size otherRt otherRn otherMode _ _ _ _ targetLive) targetForm.1.1 (mode_noWriteback target.machine otherRn otherMode targetForm.2)
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · intro candidate member
    rw [selected] at member
    cases List.mem_singleton.mp member
    rfl

theorem retained_store (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (before : Replay.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (active : Active run cursor before source target)
    (size : Size) (rt rn : Reg) (off : Addr) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory false size rt rn (.offset off)))
    (selected : Local.targetOption cursor.index = some (.memory false size otherRt otherRn otherMode))
    (sourceSafe : OptionalSafe (Local.sourceOption cursor.index) source)
    (terms : ∃ term, Symbolic.address rn (.offset off) (Replay.interpret before).source = some term ∧
      Symbolic.address otherRn otherMode (Replay.interpret before).target = some term)
    (payloadCheck : rt.toNat = 30 ∧ otherRt.toNat = 30 ∨
      privatePayloadDead size rn (.offset off) otherRn otherMode cursor.demand.memoryOut = true ∨
      SClean.Expressions.read (Replay.interpret before).source rt = SClean.Expressions.read (Replay.interpret before).target otherRt)
    (oldValues : SClean.Symbolic.Pair)
    (oldChecked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some oldValues) :
    RawResult run cursor (Replay.interpret before) source target := by
  obtain ⟨environment,left,right,_bases⟩ := active.values
  have address := memory_address cursor (Replay.interpret before) environment run source target false size rt rn (.offset off) otherRt otherRn otherMode
    actual selected left right terms
  have sourcePC := invariant.pcs.2
  rw [sameInput] at sourcePC
  apply row_store run cursor before source target active size rt rn (.offset off) otherRt otherRn otherMode actual selected sourceSafe address
  · by_cases saved : rt.toNat = 30
    · have register : rt = 30 := BitVec.eq_of_toNat_eq saved
      subst rt
      obtain ⟨rfl,rfl,_⟩ := saved_form cursor false size 30 rn (.offset off) actual rfl
      exact saved_store_heap run cursor source target active.heap off actual
    · exact ordinary_store_heap run cursor (Replay.interpret before) environment source target active.heap size rt rn off otherRt otherRn otherMode
        actual selected left right saved address payloadCheck
  · by_cases saved : rt.toNat = 30
    · have register : rt = 30 := BitVec.eq_of_toNat_eq saved
      subst rt
      obtain ⟨rfl,rfl,_⟩ := saved_form cursor false size 30 rn (.offset off) actual rfl
      exact saved_origins run cursor source target active.heap active.origins false off actual
    · have outside := ordinary_store_outside run old sameInput cursor sources source target invariant active.heap size rt rn off saved actual oldValues oldChecked
      rw [address] at outside
      have form := memory_form false size otherRt otherRn otherMode (cursor.target_form _ selected)
      have preserved := origins_store (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index) target.machine
        size otherRt otherRn otherMode form.1.1 (mode_noWriteback target.machine otherRn otherMode form.2) outside
        (SClean.ClassifiedOrigins.names _ cursor.row cursor.links) active.origins
      have after := memory_after cursor false size rt rn (.offset off) actual saved
      rw [targetStep,selected]
      intro q tag known
      rw [after q] at known
      exact preserved q tag known
  · exact sourcePC

end STune.Split.Safety
