import SPromote.CallPlacement
import SPromote.CallResources
import SPromote.ControlLocations
import SPromote.MemoryFrame

/-!
[inferred] Complete BL boundary preservation. Sequential real saves establish
the new caller-spill initialization obligation before entering the child plan.
The source and target LR values are independently interpreted code pointers.
-- @ref LLP 0002.003#118-s4-the-route — compose actual calls, data placement, ghosts and relocated return addresses.
-/
namespace SPromote.CallBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index child entry : Nat) (offset : Addr)
    (source target : FragmentV1Machine.State) (position : Nat) (row : Context.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context) (rowIndex : row.index = index)
    (valid : Checked.RowValid position row (.branch true offset))
    (selected : Context.child row.context row.index = some child)
    (parent : (Context.frame child).parent = some (context,index))
    (next : (child,entry) ∈ row.successors) (entryBound : entry < 8967)
    (destination : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*entry))
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row (.branch true offset) = true)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host child entry
      (Word.exec (.branch true offset) source)
      (Word.exec (.branch true (TargetCheck.relocatedOffset index
        (Target.point index+(Target.callAt index).length) offset))
        (Word.execute ((Transfers.saves index).map Copy.instruction) target)) := by
  let operations := Transfers.saves index
  let saved := Word.execute (operations.map Copy.instruction) target
  let relocated := TargetCheck.relocatedOffset index (Target.point index+(Target.callAt index).length) offset
  let final := Word.exec (.branch true relocated) saved
  have safe := Transfers.saves_base_safe index
  have pairs : operations.map Copy.pair = Context.saves row.index := by
    rw [rowIndex]
    exact (ActualTransfers.valid index).savePairs
  have placed := CallPlacement.call position row frame source.machine target.machine offset child valid selected
    operations pairs safe related.targetBase nowrap (child,entry) rfl next
    (by simpa only [rowAt,rowContext] using related.live)
  have placed : Placement.Related (Context.plan child) (Context.rowAt child entry).live
      (WordView.view 3238 frame (Arm64.exec (.branch true offset) source.machine))
      (WordView.view 3238 frame final.machine) := by
    simpa only [rowIndex,operations,Transfers.save_length,Word.execute_machine,Word.exec,saved,final,relocated,TargetCheck.relocated] using placed
  have savedPC := CallResources.save_pc index code target related.targetPC
  have sourcePointer := LinksSound.source_call_pointer (code+72) host source.machine index related.sourcePC
  have sourceAfter := LinksSound.call_after (Links.sourceValue (code+72) host) frame
    (Links.atRow context index) row source.machine offset related.sourceLinks
    (by simpa only [rowIndex] using sourcePointer)
  have savedOrigin := CallResources.preserves_origins index (Links.targetValue code host) frame
    (Links.atRow context index) target.machine related.targetBase nowrap names related.targetLinks
  have savedOrigin : Links.Holds (Links.targetValue code host) frame (Links.atRow context index) saved.machine := by
    simpa only [saved,operations,Word.execute_machine] using savedOrigin
  have targetPointer := LinksSound.target_call_pointer code host saved.machine index savedPC
  have targetAfter := LinksSound.call_after (Links.targetValue code host) frame
    (Links.atRow context index) row saved.machine relocated savedOrigin
    (by simpa only [rowIndex] using targetPointer)
  have sourceNext := Links.edge_holds (Links.atRow context index) row (.branch true offset)
    (Links.sourceValue (code+72) host) frame (Arm64.exec (.branch true offset) source.machine)
    linkEdge sourceAfter (child,entry) next
  have targetNext := Links.edge_holds (Links.atRow context index) row (.branch true offset)
    (Links.targetValue code host) frame final.machine linkEdge targetAfter (child,entry) next
  have constants := CallResources.call_constants position row offset valid child entry next
  have savedMachine : saved.machine = Lower.execList (operations.map Copy.instruction) target.machine :=
    Word.execute_machine _ _
  have savedFrame := CopyRegisters.sequence_frame target.machine operations
  rw [←savedMachine] at savedFrame
  have savedRegister (register : Fin 31) : saved.machine.x register = target.machine.x register := by
    rw [show saved.machine = Lower.execList (operations.map Copy.instruction) target.machine from Word.execute_machine _ _]
    exact CopyRegisters.sequence_register target.machine operations register (CopyRegisters.saves_avoid index register)
  have leftFrame := CallResources.branch_frame source.machine offset
  have rightFrame := CallResources.branch_frame saved.machine relocated
  have sourceMemory := MemoryFrame.no_stores (Boundary.DataByte frame code) (.branch true offset) source rfl
  have savedMemory := MemoryFrame.copies_frame frame code target operations related.targetBase nowrap safe
  have mainMemory := MemoryFrame.no_stores (Boundary.DataByte frame code) (.branch true relocated) saved rfl
  have memory := MemoryFrame.pair_frame (Boundary.DataByte frame code) source target
    (Word.exec (.branch true offset) source) final
    (fun address member => ⟨related.memory address member,related.initialized address member⟩) sourceMemory
    (fun address member => ⟨(mainMemory address member).1.trans (savedMemory address member).1,
      (mainMemory address member).2.trans (savedMemory address member).2⟩)
  refine {
    sourcePC := ControlLocations.source_branch source.machine code index entry offset related.sourcePC destination
    targetPC := ControlLocations.target_branch saved.machine code index _ entry offset savedPC destination entryBound
    live := placed
    sourceBase := (leftFrame.2.2 6 (by decide)).trans related.sourceBase
    targetBase := (rightFrame.2.2 6 (by decide)).trans ((savedRegister 6).trans related.targetBase)
    stack := leftFrame.1.trans (related.stack.trans (savedFrame.1.symm.trans rightFrame.1.symm))
    vectors := leftFrame.2.1.trans (related.vectors.trans (savedFrame.2.1.symm.trans rightFrame.2.1.symm))
    reserved := ⟨(leftFrame.2.2 18 (by decide)).trans
        (related.reserved.1.trans ((savedRegister 18).symm.trans (rightFrame.2.2 18 (by decide)).symm)),
      (leftFrame.2.2 29 (by decide)).trans
        (related.reserved.2.trans ((savedRegister 29).symm.trans (rightFrame.2.2 29 (by decide)).symm))⟩
    memory := fun address member => (memory address member).1
    initialized := fun address member => (memory address member).2
    retainedInit := ?_
    suspendedInit := ?_
    reachable := constants.1
    linkReachable := sourceNext.1
    sourceLinks := sourceNext.2
    targetLinks := targetNext.2
    constants := AbstractFlow.empty_holds _ _ constants.2 }
  · intro slot fixed byte bound initialized
    have sourceInit := MemoryFrame.no_stores (fun _ => True) (.branch true offset) source rfl
    have before : source.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true := by
      rw [←(sourceInit _ trivial).2]
      exact initialized
    have initial := related.retainedInit slot fixed byte bound before
    have stored := Word.execute_initialized (operations.map Copy.instruction) target _ initial
    change (Word.exec (.branch true relocated) saved).initialized _ = true
    simp only [Word.exec]
    rw [show saved.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true from stored]
    rfl
  · intro older call suspended location member byte bound
    rcases CallResources.push_cases child context index older call parent suspended with ⟨sameParent,sameCall⟩ | suspended
    · rw [sameCall] at member
      have stored := CallResources.initializes index frame target related.targetBase location member byte bound
      change (Word.exec (.branch true relocated) saved).initialized _ = true
      simp only [Word.exec]
      rw [show saved.initialized (frame+BitVec.ofNat 64 (location-100000)+BitVec.ofNat 64 byte) = true from stored]
      rfl
    · have initial := related.suspendedInit older call suspended location member byte bound
      have stored := Word.execute_initialized (operations.map Copy.instruction) target _ initial
      change (Word.exec (.branch true relocated) saved).initialized _ = true
      simp only [Word.exec]
      rw [show saved.initialized (frame+BitVec.ofNat 64 (location-100000)+BitVec.ofNat 64 byte) = true from stored]
      rfl

#print axioms execute
end SPromote.CallBoundary
