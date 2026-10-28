import SPromote.Chunk
import SPromote.MainSafety

/-!
[inferred] All target chunks are data-safe. Added stores initialize call
spills; returns reload only slots protected by the suspended-frame invariant.
-- @ref LLP 0002.003#118-s4-the-route — prove actual target safety through every expansion form.
-/
namespace SPromote.ChunkSafe
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem copies (frame : Addr) (target : FragmentV1Machine.State) (operations : List (Copy 3238))
    (runtime : FrameRuntime.Valid frame target) (base : target.machine.x 6 = frame)
    (baseSafe : ∀ operation ∈ operations, operation.baseSafe)
    (needed : ∀ operation ∈ operations, CopySafety.Needs frame target operation) :
    Word.Safe (operations.map Copy.instruction) target := by
  apply CopySafety.execute_safe lexerS3 target.entry.input target operations (base.trans runtime.inputFrames.symm)
    runtime.member runtime.nowrap (by rw [FrameRuntime.extent]; omega) baseSafe
  simpa only [runtime.inputFrames] using needed

theorem call (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target) (offset : Addr) (actual : Context.sourceInstruction index = .branch true offset) :
    Word.Safe (InstanceCall.code index) target := by
  have saves := copies frame target (Transfers.saves index) runtime related.targetBase (Transfers.saves_base_safe index)
    (by intro operation member; obtain ⟨input,slot,rfl⟩ := CallResources.save_is_store index operation member; trivial)
  apply (Word.safe_append _ _ target).mpr
  refine ⟨saves,?_,trivial⟩
  intro event member
  rw [ActualMain.call index (SuccessorBounds.source context index bounds) offset actual] at member
  contradiction

theorem resume (frame code host : Addr) (context index parent call : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target) (actual : Context.sourceInstruction index = .branchReg 30 true)
    (selected : (Context.frame context).parent = some (parent,call)) :
    Word.Safe (Target.instructionAt (Target.point index)::(Transfers.reloads call).map Copy.instruction) target := by
  have main := InstanceReturn.main index (SuccessorBounds.source context index bounds) actual
  rw [main]
  refine ⟨?_,?_⟩
  · intro event member
    contradiction
  · have afterRuntime := FrameRuntime.after frame target [.branchReg 30 true] runtime
    apply copies frame (Word.exec (.branchReg 30 true) target) (Transfers.reloads call) afterRuntime related.targetBase
      (ActualTransfers.valid call).reloadSafe
    apply FrameSafe.reload_needs call frame (Word.exec (.branchReg 30 true) target)
    intro location member byte bound
    apply Word.execute_initialized [.branchReg 30 true] target
    exact related.suspendedInit parent call (.parent context parent call selected) location member byte bound

theorem chunk (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (bounds : SuccessorBounds.Valid context index) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target) (regions : SafetyTransfer.Regions source target)
    (sourceSafe : ∀ event ∈ Lower.accesses (Context.sourceInstruction index) source.machine, FragmentV1Machine.AccessAllowed source event)
    (primitive : AccessClass.Primitive frame code Context.proposal.taken (Context.sourceInstruction index) source)
    (instructions : List Arm64.Instr) (chunk : Chunk.Code context index instructions) : Word.Safe instructions target := by
  cases chunk with
  | single notCall => exact ⟨MainSafety.safe frame code host context index source target bounds related runtime regions notCall primitive sourceSafe,trivial⟩
  | call offset actual => exact call frame code host context index source target bounds related runtime offset actual
  | resume parent call actual selected => exact resume frame code host context index parent call source target bounds related runtime actual selected

#print axioms chunk
end SPromote.ChunkSafe
