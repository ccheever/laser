import SDscan.Split.HelperIdent.HelperReturn

/-! [inferred] The complete separately callable identifier helper transfers
its actual execution, including prologue, changed body, result store and LR
restore, under entry resources recovered independently by its caller.
-- @ref LLP 0002.003#34-producers — compose the exact helper at its real call/return boundary.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure HelperCallResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (left right rest : List Instr) : Prop where
  split : code = left++rest
  sourceTail : Tail run rest (Word.execute left source)
  sourceLocated : Word.Located SShape.shapedImage left source
  targetLocated : Word.Located localImage right target
  targetSafe : Word.Safe right target
  sourcePC : (Word.execute left source).machine.pc = source.machine.x 30
  targetPC : (Word.execute right target).machine.pc = source.machine.x 30
  memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) (Word.execute left source) (Word.execute right target)
  cell : Contextual.CellPair run.a 8440 (Word.execute left source) (Word.execute right target)

theorem helper_call (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (tail : Tail run code source) (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (targetEntry : target.entry = run.target.entry)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+(7312#64)) (targetPC : target.machine.pc = target.entry.input.imageBase+(7312#64))
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target)
    (cells : ∀ offset ∈ helperInputs, Contextual.CellPair run.a offset source target)
    (initialized : ∀ offset ∈ helperInputs, SlotInitialized source (run.a.frames+BitVec.ofNat 64 offset))
    (lr : source.machine.x 30 = target.machine.x 30)
    (bound : (source.machine.mem.readLE (run.a.frames+(8384#64)) 8).toNat ≤ run.a.n) :
    ∃ left right rest, HelperCallResult run code source target left right rest := by
  let beforeSource := Word.execute (helperPrologue.map Copy.instruction) source
  let beforeTarget := Word.execute (helperPrologue.map Copy.instruction) target
  obtain ⟨rest1,entry⟩ := helper_entry_aux run code source target beforeSource beforeTarget rfl rfl tail sourceBase targetBase targetEntry sourcePC targetPC memory cells initialized lr bound
  obtain ⟨lcode,rcode,rest2,scan⟩ := helper_scan run code source target beforeSource beforeTarget rest1 entry
  have region : Recipe.frameRegion lexerS3 run.a ∈ (Word.execute rcode beforeTarget).entry.regions := by
    rw [Word.execute_entry]
    change Recipe.frameRegion lexerS3 run.a ∈ (Word.execute (helperPrologue.map Copy.instruction) target).entry.regions
    rw [Word.execute_entry,targetEntry,run.entry.canonical]
    exact privateFrameRegion_mem lexerS3 run.a
  obtain ⟨rest3,returned⟩ := helper_return run rest2 (Word.execute lcode beforeSource) (Word.execute rcode beforeTarget) (source.machine.x 30)
    scan.sourceTail scan.sourceBase scan.targetBase region
    (by rw [Word.execute_entry]; exact scan.comparison.sourcePC) (by rw [Word.execute_entry]; exact scan.comparison.targetPC)
    scan.sourceLR scan.targetLR scan.initializedLR scan.comparison.cursor scan.memory
  let left := helperPrologue.map Copy.instruction++lcode++epilogue
  let right := helperPrologue.map Copy.instruction++rcode++epilogue
  refine ⟨left,right,rest3,?_,?_,?_,?_,?_,?_,?_,?_,?_⟩
  · rw [entry.split,scan.split,returned.split]
    simp only [left,List.append_assoc]
  · simpa only [left,Word.execute_append] using returned.sourceTail
  · dsimp only [left]
    rw [Word.located_append,Word.located_append]
    exact ⟨⟨entry.sourceLocated,scan.comparison.sourceLocated⟩,returned.sourceLocated⟩
  · dsimp only [right]
    rw [Word.located_append,Word.located_append]
    exact ⟨⟨entry.targetLocated,scan.comparison.targetLocated⟩,returned.targetLocated⟩
  · dsimp only [right]
    rw [Word.safe_append,Word.safe_append]
    exact ⟨⟨entry.targetSafe,scan.comparison.targetSafe⟩,returned.targetSafe⟩
  · simpa only [left,Word.execute_append] using returned.sourcePC
  · simpa only [right,Word.execute_append] using returned.targetPC
  · simpa only [left,right,Word.execute_append] using returned.memory
  · simpa only [left,right,Word.execute_append] using returned.cell

#print axioms helper_call
end SDscan.Split.HelperIdent
