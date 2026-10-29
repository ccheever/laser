import STune.Split.Safety.MemoryLoads
import STune.Split.Safety.MemoryOrigins

/-! [inferred] Compose actual source provenance, numerical address equality,
read interpretation, saved-link semantics and the generic load rule.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the retained-load machine obligation.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem load_reads (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (heap : Heap run cursor.demand.memoryLive source target)
    (size : Size) (rt rn : Reg) (offset : Addr) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory true size rt rn (.offset offset)))
    (selected : Local.targetOption cursor.index = some (.memory true size otherRt otherRn otherMode))
    (oldValues : SClean.Symbolic.Pair)
    (oldChecked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some oldValues)
    (address : (Arm64.address source.machine rn (.offset offset)).1 = (Arm64.address target.machine otherRn otherMode).1)
    (demanded : otherRt.toNat ∈ cursor.demand.targetOut) :
    (source.machine.mem.readLE (Arm64.address source.machine rn (.offset offset)).1 size.bytes).setWidth 64 =
      (target.machine.mem.readLE (Arm64.address target.machine otherRn otherMode).1 size.bytes).setWidth 64 := by
  by_cases direct : rn = 6
  · subst rn
    exact congrArg (BitVec.setWidth 64) (direct_read run cursor source target heap size rt offset otherRt otherRn otherMode actual selected demanded)
  · have form := memory_form true size rt rn (.offset offset) (cursor.source_form _ actual)
    let input : Fin 31 := ⟨rt.toNat,form.1.2.1⟩
    let base : Fin 31 := ⟨rn.toNat,form.1.2.2⟩
    have inputEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt form.1.2.1
    have baseEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn form.1.2.2
    have nonframe : base.val ≠ 6 := by
      intro equal
      apply direct
      apply BitVec.eq_of_toNat_eq
      exact equal
    have rewritten := actual
    rw [inputEq,baseEq] at rewritten
    have classified := indirect_read_class old cursor sources source invariant size input base offset nonframe form.1.1 rewritten oldValues oldChecked
    rw [sameInput] at classified
    have live := cursor.target_live
    rw [selected] at live
    have checked := load_memory size otherRt otherRn otherMode _ _ _ _ live
    have sourceAddress : (Arm64.address source.machine rn (.offset offset)).1 = source.machine.x base+offset := by
      rw [baseEq]
      simp only [Arm64.address,Arm64.State.readX,Recipe.reg_toNat,base.isLt,↓reduceDIte]
    have value := read_of_class run cursor.demand.memoryLive cursor.demand.targetOut source target heap size _ otherRt otherRn otherMode classified
      (sourceAddress.symm.trans address) demanded checked
    rw [sourceAddress]
    exact congrArg (BitVec.setWidth 64) value

theorem load_origins (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (heap : Heap run cursor.demand.memoryLive source target) (origins : Origins run cursor target)
    (size : Size) (rt rn : Reg) (offset : Addr) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory true size rt rn (.offset offset)))
    (selected : Local.targetOption cursor.index = some (.memory true size otherRt otherRn otherMode)) :
    AfterOrigins run cursor (targetStep cursor target) := by
  by_cases saved : rt.toNat = 30
  · have register : rt = 30 := BitVec.eq_of_toNat_eq saved
    subst rt
    obtain ⟨rfl,rfl,_⟩ := saved_form cursor true size 30 rn (.offset offset) actual rfl
    exact saved_origins run cursor source target heap origins true offset actual
  · have targetOrdinary := memory_destination cursor true size rt rn offset true size otherRt otherRn otherMode actual selected saved
    have form := memory_form true size otherRt otherRn otherMode (cursor.target_form _ selected)
    have after := memory_after cursor true size rt rn (.offset offset) actual saved
    have preserved := origins_load (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index) target.machine
      size otherRt otherRn otherMode form.1.1 form.1.2.1 targetOrdinary
      (mode_noWriteback target.machine otherRn otherMode form.2)
      (SClean.ClassifiedOrigins.names _ cursor.row cursor.links) origins
    rw [targetStep,selected]
    intro q tag known
    rw [after q] at known
    exact preserved q tag known

theorem retained_load (run : Run) (old : SClean.Split.Run) (sameInput : old.a = run.a)
    (cursor : Cursor) (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State)
    (source target : FragmentV1Machine.State) (before : Replay.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (active : Active run cursor before source target)
    (size : Size) (rt rn : Reg) (offset : Addr) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory true size rt rn (.offset offset)))
    (selected : Local.targetOption cursor.index = some (.memory true size otherRt otherRn otherMode))
    (prior : Replay.prior cursor.index (Replay.interpret before) = true)
    (terms : ∃ term, Symbolic.address rn (.offset offset) (Replay.interpret before).source = some term ∧
      Symbolic.address otherRn otherMode (Replay.interpret before).target = some term)
    (sourceSafe : OptionalSafe (Local.sourceOption cursor.index) source)
    (oldValues : SClean.Symbolic.Pair)
    (oldChecked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some oldValues) :
    RawResult run cursor
      ⟨Replay.update (Replay.interpret before).source rt.toNat (if rt.toNat = 30 then zero else Replay.atom 2 cursor.index 0),
       Replay.update (Replay.interpret before).target otherRt.toNat (if rt.toNat = 30 then zero else Replay.atom 2 cursor.index 0)⟩ source target := by
  obtain ⟨environment,left,right,_bases⟩ := active.values
  have address := memory_address cursor (Replay.interpret before) environment run source target true size rt rn (.offset offset) otherRt otherRn otherMode
    actual selected left right terms
  have sourcePC := invariant.pcs.2
  rw [sameInput] at sourcePC
  apply row_load run cursor before source target active size rt rn (.offset offset) otherRt otherRn otherMode actual selected prior terms sourceSafe
  · intro saved
    have register : rt = 30 := BitVec.eq_of_toNat_eq saved
    have kept := saved_target cursor true size rn offset (register ▸ actual)
    have same := Option.some.inj (selected.symm.trans kept)
    exact congrArg BitVec.toNat (congrArg (fun instruction => match instruction with | .memory _ _ destination _ _ => destination | _ => 31) same)
  · exact load_reads run old sameInput cursor sources source target invariant active.heap size rt rn offset otherRt otherRn otherMode
      actual selected oldValues oldChecked address
  · exact load_origins run cursor source target active.heap active.origins size rt rn offset otherRt otherRn otherMode actual selected
  · exact sourcePC

theorem deleted_load (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (size : Size) (rt rn : Reg) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.memory true size rt rn (.offset offset)))
    (deleted : Local.targetOption cursor.index = none)
    (prior : Replay.prior cursor.index (Replay.interpret before) = true)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor
      ⟨Replay.update (Replay.interpret before).source rt.toNat (Replay.atom 2 cursor.index 0),(Replay.interpret before).target⟩ source target := by
  by_cases saved : rt.toNat = 30
  · have register : rt = 30 := BitVec.eq_of_toNat_eq saved
    have kept := saved_target cursor true size rn offset (register ▸ actual)
    rw [deleted] at kept
    contradiction
  · have after := memory_after cursor true size rt rn (.offset offset) actual saved
    apply row_load_deleted run cursor before source target active size rt rn (.offset offset) actual deleted prior
    · rw [targetStep,deleted]
      intro q tag known
      rw [after q] at known
      exact active.origins q tag known
    · exact sourcePC

end STune.Split.Safety
