import SPromote.Chunk

/-!
[inferred] Every target chunk is a located path through the exact image.
Calls include real saves, and matched returns land on their real reload rows.
-- @ref LLP 0002.003#118-s4-the-route — derive actual target fetch locations for all expansion forms.
-/
namespace SPromote.ChunkLocated
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem word (index : Nat) (bound : index < 8985) (target : FragmentV1Machine.State)
    (pc : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    Word.Located promotedImage [Target.instructionAt index] target := by
  refine ⟨⟨index,?_,ActualTransfers.lookup_some index bound _ rfl,pc⟩,trivial⟩
  rw [DecodeFacts.instruction_count]
  exact bound

theorem single (index : Nat) (bound : index < 8967) (target : FragmentV1Machine.State)
    (pc : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*Target.point index)) :
    Word.Located promotedImage [Target.instructionAt (Target.point index)] target := by
  apply word (Target.point index) _ target pc
  have inside := (Points.point_bounds index bound).1
  omega

theorem call (index : Nat) (bound : index < 8967) (target : FragmentV1Machine.State)
    (pc : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*Target.point index)) :
    Word.Located promotedImage (InstanceCall.code index) target := by
  apply (Word.located_append promotedImage _ _ target).mpr
  refine ⟨ActualTransfers.saves_located index bound target pc,?_⟩
  have saved := CallResources.save_pc index target.entry.input.imageBase target pc
  apply word (Target.point index+(Target.callAt index).length) (Points.point_bounds index bound).1 _
  simpa only [Word.execute_entry] using saved

theorem resume (frame code host : Addr) (context index parent call : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index)
    (actual : Context.sourceInstruction index = .branchReg 30 true)
    (selected : (Context.frame context).parent = some (parent,call))
    (entryCode : target.entry.input.imageBase = code)
    (related : Boundary.Related frame code host context index source target) :
    Word.Located promotedImage (Target.instructionAt (Target.point index)::(Transfers.reloads call).map Copy.instruction) target := by
  obtain ⟨position,valid,rowContext,rowIndex⟩ := ContextLookup.at_row context index bounds.contextBound bounds.lower bounds.upper
  rw [actual] at valid
  have selectedRow : (Context.frame (Context.rowAt context index).context).parent = some (parent,call) := by rw [rowContext]; exact selected
  have member : (parent,call+1) ∈ (Context.rowAt context index).successors := by
    rw [valid.successors]
    change (parent,call+1) ∈ (match (Context.frame (Context.rowAt context index).context).parent with
      | some (context,index) => [(context,index+1)] | none => [])
    rw [selectedRow]
    exact List.mem_cons_self
  have nextBounds := SuccessorBounds.checked _ valid.edge parent (call+1) member
  have nextInside := SuccessorBounds.source parent (call+1) nextBounds
  have callInside : call < 8967 := by omega
  have links := CheckedEdges.links context index bounds.contextBound bounds.lower bounds.upper related.linkReachable
  rw [actual] at links
  have pointer := ReturnResources.pointer (Links.atRow context index) _ (Links.targetValue code host) frame target.machine parent call
    selectedRow links.2.1 related.targetLinks
  have main := InstanceReturn.main index (SuccessorBounds.source context index bounds) actual
  refine ⟨(single index (SuccessorBounds.source context index bounds) target (by rw [entryCode]; exact related.targetPC)).1,?_⟩
  rw [main]
  have limit : Target.returnLanding call+(Transfers.reloads call).length ≤ 8985 := by
    rw [Transfers.reload_length]
    have endpoint := (Points.point_bounds call callInside).2
    have upper := (Points.point_bounds (call+1) nextInside).1
    unfold Target.returnLanding
    omega
  have pc : (Word.exec (.branchReg 30 true) target).machine.pc =
      (Word.exec (.branchReg 30 true) target).entry.input.imageBase+BitVec.ofNat 64 (4*Target.returnLanding call) := by
    change target.machine.readX 30 = target.entry.input.imageBase+BitVec.ofNat 64 (4*Target.returnLanding call)
    rw [entryCode]
    simpa only [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,Recipe.read_reg,Links.targetValue,
      show call+1 ≠ 0 by omega,ite_false,Nat.add_sub_cancel] using pointer
  exact ActualTransfers.located (Target.returnLanding call) (Transfers.reloads call) (Word.exec (.branchReg 30 true) target)
    limit (ActualTransfers.valid call).reloadCode pc

theorem chunk (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index) (entryCode : target.entry.input.imageBase = code)
    (related : Boundary.Related frame code host context index source target)
    (instructions : List Arm64.Instr) (chunk : Chunk.Code context index instructions) :
    Word.Located promotedImage instructions target := by
  cases chunk with
  | single notCall => exact single index (SuccessorBounds.source context index bounds) target (by rw [entryCode]; exact related.targetPC)
  | call offset actual => exact call index (SuccessorBounds.source context index bounds) target (by rw [entryCode]; exact related.targetPC)
  | resume parent call actual selected => exact resume frame code host context index parent call source target bounds actual selected entryCode related

#print axioms chunk
end SPromote.ChunkLocated
