import SDscan.Split.HelperIdent.CallerFront

/-! [inferred] The accepted vendor branch recomputes the cursor and logical
limit before saving the helper arguments.
-- @ref LLP 0002.003#34-producers — retain the actual incoming helper limit.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure CallerHelperSumResult (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State) (rest : List Instr) : Prop where
  split : code = callerHelperSum++rest
  sourceTail : Tail run rest (Word.execute callerHelperSum source)
  sourceLocated : Word.Located SShape.shapedImage callerHelperSum source
  targetLocated : Word.Located localImage callerHelperSum target
  targetSafe : Word.Safe callerHelperSum target
  paired : GateMeta run (Word.execute callerHelperSum source) (Word.execute callerHelperSum target)
  roots : RootsEqual run.a (Word.execute callerHelperSum source) (Word.execute callerHelperSum target)
  sourcePC : (Word.execute callerHelperSum source).machine.pc = run.a.imageBase+(8816#64)
  targetPC : (Word.execute callerHelperSum target).machine.pc = run.a.imageBase+(8816#64)
  scratch : ∀ q ∈ ([3,4] : List Nat), SPromote.WordView.view 3238 run.a.frames (Word.execute callerHelperSum source).machine q =
    SPromote.WordView.view 3238 run.a.frames (Word.execute callerHelperSum target).machine q

 theorem caller_helper_sum (run : Run 0) (code : List Instr) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (tail : Tail run code source) (roots : RootsEqual run.a source target)
    (sourcePC : source.machine.pc = run.a.imageBase+(8796#64)) (targetPC : target.machine.pc = run.a.imageBase+(8796#64)) :
    ∃ rest, CallerHelperSumResult run code source target rest := by
  have ll : Word.Located SShape.shapedImage callerHelperSum source := by
    rw [caller_pure_pins.2.2]
    exact caller_slice_located _ caller_in_source SShape.DecodeFacts.instruction_count 72 5 (by decide) source (by decide +kernel)
      (by rw [paired.sourceInput run source target]; exact sourcePC)
  have rl : Word.Located localImage callerHelperSum target := by
    rw [caller_pure_pins.2.2]
    exact caller_slice_located _ caller_in_target local_instruction_count 72 5 (by decide) target (by decide +kernel)
      (by rw [paired.targetInput run source target]; exact targetPC)
  obtain ⟨rest,split,next,_⟩ := Tail.consume run code callerHelperSum source tail ll
  have memory := readonly_pair run.a callerHelperSum source target (by decide +kernel) paired.memory
  refine ⟨rest,split,next,ll,rl,noAccess_safe _ (by decide +kernel) target,
    paired.after run source target _ _ ll rl memory,roots_kept run.a _ source target roots caller_pure_keeps.2.2,?_,?_,?_⟩
  · rw [Word.execute_machine,(caller_helper_sum_fields source.machine).2.2,sourcePC]
    bv_omega
  · rw [Word.execute_machine,(caller_helper_sum_fields target.machine).2.2,targetPC]
    bv_omega
  · intro q member
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · have value : (Word.execute callerHelperSum source).machine.x 3 = (Word.execute callerHelperSum target).machine.x 3 := by
        rw [Word.execute_machine,Word.execute_machine,(caller_helper_sum_fields source.machine).1,(caller_helper_sum_fields target.machine).1,
          roots 9 (by decide),roots 11 (by decide)]
      exact (SPromote.WordView.register 3238 run.a.frames _ 3).trans (value.trans (SPromote.WordView.register 3238 run.a.frames _ 3).symm)
    · have value : (Word.execute callerHelperSum source).machine.x 4 = (Word.execute callerHelperSum target).machine.x 4 := by
        rw [Word.execute_machine,Word.execute_machine,(caller_helper_sum_fields source.machine).2.1,(caller_helper_sum_fields target.machine).2.1,roots 10 (by decide)]
      exact (SPromote.WordView.register 3238 run.a.frames _ 4).trans (value.trans (SPromote.WordView.register 3238 run.a.frames _ 4).symm)

#print axioms caller_helper_sum
end SDscan.Split.HelperIdent.Contextual
