import SPromote.CallPlacement
import SPromote.ReturnResources
import SPromote.MemoryFrame

/-!
[inferred] A matched non-root RET restores the suspended caller's placement.
-- @ref LLP 0002.003#118-s4-the-route — compose real RET and caller reloads into the full boundary invariant.
-/
namespace SPromote.ReturnBoundary
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem execute (frame code host : Addr) (context index parent call : Nat)
    (source target : FragmentV1Machine.State) (position : Nat) (row : Context.Row)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (valid : Checked.RowValid position row (.branchReg 30 true))
    (selected : (Context.frame row.context).parent = some (parent,call))
    (next : (parent,call+1) ∈ row.successors) (callBound : call < 8967)
    (names : (Links.atRow context index).known.all (fun pair => OriginShape.allowed pair.1) = true)
    (linkEdge : Links.edgeCheck (Links.atRow context index) row (.branchReg 30 true) = true)
    (returnChecked : Links.returnCheck (Links.atRow context index) row (.branchReg 30 true) = true)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target) :
    Boundary.Related frame code host parent (call+1)
      (Word.exec (.branchReg 30 true) source)
      (Word.execute ((Transfers.reloads call).map Copy.instruction) (Word.exec (.branchReg 30 true) target)) := by
  let operations := Transfers.reloads call
  let returned := Word.exec (.branchReg 30 true) target
  let final := Word.execute (operations.map Copy.instruction) returned
  have transfer := ActualTransfers.valid call
  have placed := CallPlacement.returned position row frame source.machine target.machine parent call valid selected
    operations transfer.reloadPairs transfer.reloadSafe related.targetBase nowrap (parent,call+1) rfl next
    (by simpa only [rowAt,rowContext] using related.live)
  have sourcePointer := ReturnResources.pointer (Links.atRow context index) row (Links.sourceValue (code+72) host)
    frame source.machine parent call selected returnChecked related.sourceLinks
  have targetPointer := ReturnResources.pointer (Links.atRow context index) row (Links.targetValue code host)
    frame target.machine parent call selected returnChecked related.targetLinks
  have sourcePC : (Word.exec (.branchReg 30 true) source).machine.pc = (code+72)+BitVec.ofNat 64 (4*(call+1)) := by
    change source.machine.readX 30 = _
    simpa only [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.read_reg,Links.sourceValue,
      show call+1 ≠ 0 by omega,↓reduceIte] using sourcePointer
  have targetPC : returned.machine.pc = code+BitVec.ofNat 64 (4*Target.returnLanding call) := by
    change target.machine.readX 30 = _
    simpa only [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.read_reg,Links.targetValue,
      show call+1 ≠ 0 by omega,↓reduceIte,Nat.add_sub_cancel] using targetPointer
  have sourceOrigin : Links.Holds (Links.sourceValue (code+72) host) frame (Links.atRow context index)
      (Word.exec (.branchReg 30 true) source).machine := related.sourceLinks
  have targetOrigin : Links.Holds (Links.targetValue code host) frame (Links.atRow context index) returned.machine := related.targetLinks
  have reloadedOrigin := ReturnResources.origins call (Links.targetValue code host) frame (Links.atRow context index)
    returned.machine related.targetBase nowrap names targetOrigin
  have sourceNext := Links.edge_holds (Links.atRow context index) row (.branchReg 30 true)
    (Links.sourceValue (code+72) host) frame (Word.exec (.branchReg 30 true) source).machine linkEdge
    sourceOrigin (parent,call+1) next
  have targetNext := Links.edge_holds (Links.atRow context index) row (.branchReg 30 true)
    (Links.targetValue code host) frame final.machine linkEdge
    (by simpa only [final,operations,Word.execute_machine,Links.after,Links.Holds] using reloadedOrigin) (parent,call+1) next
  have constants := ReturnResources.constants position row valid parent (call+1) next
  have frameState := CopyRegisters.sequence_frame returned.machine operations
  have finalMachine : final.machine = Lower.execList (operations.map Copy.instruction) returned.machine := Word.execute_machine _ _
  rw [←finalMachine] at frameState
  have reserved (register : Fin 31) (avoids : ∀ operation ∈ operations, CopyRegisters.Avoids register operation) :
      final.machine.x register = target.machine.x register := by
    rw [finalMachine]
    exact CopyRegisters.sequence_register returned.machine operations register avoids
  have sourceMemory := MemoryFrame.no_stores (Boundary.DataByte frame code) (.branchReg 30 true) source rfl
  have retMemory := MemoryFrame.no_stores (Boundary.DataByte frame code) (.branchReg 30 true) target rfl
  have loadsMemory := MemoryFrame.copies_frame frame code returned operations related.targetBase nowrap transfer.reloadSafe
  have memory := MemoryFrame.pair_frame (Boundary.DataByte frame code) source target _ final
    (fun address member => ⟨related.memory address member,related.initialized address member⟩) sourceMemory
    (fun address member => ⟨(loadsMemory address member).1.trans (retMemory address member).1,
      (loadsMemory address member).2.trans (retMemory address member).2⟩)
  refine {
    sourcePC := sourcePC
    targetPC := ReturnResources.pc call code returned targetPC callBound
    live := by simpa only [rowContext,operations,final,Word.execute_machine,returned,Word.exec] using placed
    sourceBase := related.sourceBase
    targetBase := by
      rw [show (Word.execute (operations.map Copy.instruction) returned).machine =
        Lower.execList (operations.map Copy.instruction) returned.machine from Word.execute_machine _ _]
      exact (CopyMachine.execute_base returned.machine operations transfer.reloadSafe).trans related.targetBase
    stack := related.stack.trans frameState.1.symm
    vectors := related.vectors.trans frameState.2.1.symm
    reserved := ⟨related.reserved.1.trans (reserved 18 (fun operation member => (ReloadReserved.avoids call operation member).1)).symm,
      related.reserved.2.trans (reserved 29 (fun operation member => (ReloadReserved.avoids call operation member).2)).symm⟩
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
    apply Word.execute_initialized (operations.map Copy.instruction) returned
    have before : source.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true := by
      simpa only [Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,List.any_nil,Bool.or_false] using initialized
    have initial := related.retainedInit slot fixed byte bound before
    simpa only [returned,Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,List.any_nil,Bool.or_false] using initial
  · intro older site suspended location member byte bound
    have current : Stack.Suspended context older site := Stack.Suspended.older context parent call older site
      (by simpa only [rowContext] using selected) suspended
    have initial := related.suspendedInit older site current location member byte bound
    apply Word.execute_initialized (operations.map Copy.instruction) returned
    simpa only [returned,Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,List.any_nil,Bool.or_false] using initial

#print axioms execute
end SPromote.ReturnBoundary
