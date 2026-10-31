import SDscan.Split.HelperIdent.CallerCopyFacts
import SDscan.Split.HelperIdent.CallerLocated

/-! [inferred] Each literal caller copy block transfers against its actual
source prefix, with initialization recovered independently of value equality.
-- @ref LLP 0002.003#34-producers — compose small checked caller regions.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure CallerCopiesResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (ops : List (Copy 3238)) (outputs : List Nat) (rest : List Instr) : Prop where
  split : code = ops.map Copy.instruction++rest
  sourceTail : Tail run rest (Word.execute (ops.map Copy.instruction) source)
  sourceLocated : Word.Located SShape.shapedImage (ops.map Copy.instruction) source
  targetLocated : Word.Located localImage (ops.map Copy.instruction) target
  targetSafe : Word.Safe (ops.map Copy.instruction) target
  paired : GateMeta run (Word.execute (ops.map Copy.instruction) source) (Word.execute (ops.map Copy.instruction) target)
  values : ∀ q ∈ outputs,
    SPromote.WordView.view 3238 run.a.frames (Word.execute (ops.map Copy.instruction) source).machine q =
    SPromote.WordView.view 3238 run.a.frames (Word.execute (ops.map Copy.instruction) target).machine q

 theorem caller_copies_transfer (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source)
    (ops : List (Copy 3238)) (member : ops ∈ callerBlocks) (outputs : List Nat)
    (offset count : Nat) (literal : ops.map Copy.instruction = callerSlice offset count) (bound : offset+count ≤ 118)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*(2127+offset)))
    (targetPC : target.machine.pc = target.entry.input.imageBase+BitVec.ofNat 64 (4*(2127+offset)))
    (related : ∀ q ∈ copyNeeds ops outputs,
      SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q)
    (ghosts : ∀ off ∈ copyLoads ops, ∀ j, j < 8 →
      source.initialized (run.a.frames+BitVec.ofNat 64 off+BitVec.ofNat 64 j) =
      target.initialized (run.a.frames+BitVec.ofNat 64 off+BitVec.ofNat 64 j)) :
    ∃ rest, CallerCopiesResult run code source target ops outputs rest := by
  have check := caller_blocks_checked ops member
  have ll := caller_copy_located SShape.shapedImage caller_in_source SShape.DecodeFacts.instruction_count source offset count ops literal bound check.2.2.2 sourcePC
  have rl := caller_copy_located localImage caller_in_target local_instruction_count target offset count ops literal bound check.2.2.2 targetPC
  obtain ⟨rest,split,next,safe⟩ := Tail.consume run code (ops.map Copy.instruction) source tail ll
  have safeTarget := target_copy_safe run source target ops paired.sourceBase paired.targetBase (paired.targetRegion run source target)
    check.1 check.2.1 check.2.2.1 ll safe ghosts
  have result := copies_pair run.a source target ops outputs paired.sourceBase paired.targetBase run.entry.frameNoWrap check.1 paired.memory related
  exact ⟨rest,split,next,ll,rl,safeTarget,paired.after run source target _ _ ll rl result.1,result.2⟩

 theorem caller_foreign_ghosts (run : Run 0) (source target : FragmentV1Machine.State) (paired : GateMeta run source target)
    (ops : List (Copy 3238)) (member : ops ∈ [callerAtCopies,callerHelperCopies]) :
    ∀ off ∈ copyLoads ops, ∀ j, j < 8 →
      source.initialized (run.a.frames+BitVec.ofNat 64 off+BitVec.ofNat 64 j) =
      target.initialized (run.a.frames+BitVec.ofNat 64 off+BitVec.ofNat 64 j) := by
  intro off loaded j jb
  have selected := caller_common_loads ops member off loaded
  have bounds : off%8 = 0 ∧ off+8 ≤ 25904 ∧ off ∉ ignoredSlots := by
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at selected
    rcases selected with rfl | rfl <;> decide +kernel
  exact (paired.memory _ (frame_common run off bounds.1 bounds.2.1 bounds.2.2 j jb)).2

#print axioms caller_copies_transfer
end SDscan.Split.HelperIdent.Contextual
