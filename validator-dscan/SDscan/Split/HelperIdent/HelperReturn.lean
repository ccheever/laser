import SDscan.Split.HelperIdent.HelperScan

/-! [inferred] Both helper bodies execute their unchanged result-store/LR
restore epilogue and return with equal initialized result words.
-- @ref LLP 0002.003#34-producers — close the helper's real result and physical return interface.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure HelperReturnResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (savedLR : Addr) (rest : List Instr) : Prop where
  split : code = epilogue++rest
  sourceTail : Tail run rest (Word.execute epilogue source)
  sourceLocated : Word.Located SShape.shapedImage epilogue source
  targetLocated : Word.Located localImage epilogue target
  targetSafe : Word.Safe epilogue target
  sourcePC : (Word.execute epilogue source).machine.pc = savedLR
  targetPC : (Word.execute epilogue target).machine.pc = savedLR
  memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) (Word.execute epilogue source) (Word.execute epilogue target)
  cell : Contextual.CellPair run.a 8440 (Word.execute epilogue source) (Word.execute epilogue target)

theorem helper_return (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (savedLR : Addr)
    (tail : Tail run code source) (sourceBase : source.machine.x 6 = run.a.frames) (targetBase : target.machine.x 6 = run.a.frames)
    (region : Recipe.frameRegion lexerS3 run.a ∈ target.entry.regions)
    (sourcePC : source.machine.pc = source.entry.input.imageBase+(7556#64))
    (targetPC : target.machine.pc = target.entry.input.imageBase+(7556#64))
    (sourceLR : source.machine.mem.readLE (run.a.frames+(8960#64)) 8 = savedLR)
    (targetLR : target.machine.mem.readLE (run.a.frames+(8960#64)) 8 = savedLR)
    (initializedLR : SlotInitialized target (run.a.frames+(8960#64)))
    (cursor : source.machine.x 11 = target.machine.x 11)
    (memory : SPromote.MemoryFrame.EqualOn (Contextual.Common run.a) source target) :
    ∃ rest, HelperReturnResult run code source target savedLR rest := by
  have leftLocated := epilogue_located SShape.shapedImage epi_in_source SShape.DecodeFacts.instruction_count source sourcePC
  have rightLocated := epilogue_located localImage epi_in_target local_instruction_count target targetPC
  obtain ⟨rest,split,next,_safe⟩ := Tail.consume run code epilogue source tail leftLocated
  have leftWrap : (source.machine.x 6).toNat+25904 ≤ 2^64 := by rw [sourceBase]; exact run.entry.frameNoWrap
  have rightWrap : (target.machine.x 6).toNat+25904 ≤ 2^64 := by rw [targetBase]; exact run.entry.frameNoWrap
  have leftFields := epilogue_fields source.machine leftWrap
  have rightFields := epilogue_fields target.machine rightWrap
  have word (s : FragmentV1Machine.State) (base : s.machine.x 6 = run.a.frames) (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64) :
      (Word.execute epilogue s).machine.mem.readLE (run.a.frames+(8440#64)) 8 = s.machine.x 11 := by
    rw [Word.execute_machine,(epilogue_fields s.machine nowrap).2.2.1,base,readLE_writeLE _ _ 8 _ (by decide)]
  refine ⟨rest,split,next,leftLocated,rightLocated,epilogue_safe run.a target targetBase region run.entry.frameNoWrap initializedLR,?_,?_,?_,?_,?_⟩
  · rw [Word.execute_machine,leftFields.2.2.2,sourceBase]
    exact sourceLR
  · rw [Word.execute_machine,rightFields.2.2.2,targetBase]
    exact targetLR
  · apply SPromote.MemoryFrame.pair_frame _ source target _ _ memory
    · exact Contextual.ignored_code run.a epilogue source sourceBase (by decide +kernel) (source_reserved _ source leftLocated)
    · exact Contextual.ignored_code run.a epilogue target targetBase (by decide +kernel) (target_reserved_path _ target rightLocated)
  · exact (word source sourceBase leftWrap).trans (cursor.trans (word target targetBase rightWrap).symm)
  · intro byte bound
    rw [epilogue_result_initialized run.a source sourceBase byte bound,epilogue_result_initialized run.a target targetBase byte bound]

#print axioms helper_return
end SDscan.Split.HelperIdent
