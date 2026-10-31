import SDscan.Split.Quote.Terminal
import SDscan.Split.Quote.FutureHead
import SDscan.Split.Quote.Finish

/-! [inferred] Whole-run composition decreases the actual predecessor
suffix and preserves one executable target path and final-state relation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose actual source suffixes, without assuming a target result.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem Future.not_host (run : Run 2) (state : FragmentV1Machine.State) (future : Future run state)
    (nonempty : future.code ≠ []) : state.machine.pc ≠ run.target.entry.machine.x 30 := by
  cases shape : future.code with
  | nil => exact False.elim (nonempty shape)
  | cons instruction rest =>
    have located := future.located
    rw [shape] at located
    obtain ⟨i,bound,_word,pc⟩ := located.1
    rw [pc]
    exact source_point_outside run state (future.entry run state) i bound

theorem consumed_shorter (whole left right : List Arm64.Instr)
    (split : whole = left++right) (nonempty : left ≠ []) : right.length < whole.length := by
  have positive : 0 < left.length := List.length_pos_iff.mpr nonempty
  rw [split,List.length_append]
  omega

theorem FutureResult.prepend (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s)
    (left right : List Arm64.Instr) (next : Future run (Word.execute left s))
    (split : future.code = left++next.code) (path : TargetPath right t)
    (result : FutureResult run (Word.execute left s) (Word.execute right t) next) :
    Nonempty (FutureResult run s t future) := by
  refine ⟨⟨right++result.code,path.append _ _ t result.path,?_,?_,?_⟩⟩
  · simpa only [split,Word.execute_append] using result.registers
  · simpa only [split,Word.execute_append] using result.memory
  · simpa only [split,Word.execute_append] using result.ghosts

theorem completion_of_future_result (run : Run 2) (future : Future run (sourceInitial run))
    (result : FutureResult run (sourceInitial run) run.target future) :
    MachineCompletion (after 2) run.a run.target run.observation := by
  have runtime := (initial_context run).runtime
  have input : run.target.entry.input = run.a := by rw [run.entry.canonical]; rfl
  have host : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
  have returned : (Word.execute result.code run.target).machine.pc = run.target.entry.machine.x 30 :=
    result.registers.pc.symm.trans future.returned
  have aligned : (run.target.entry.machine.x 30).toNat%4 = 0 := by rw [host]; exact run.entry.returnAligned
  have outside : ¬ InsideImage (after 2).words run.target.entry.input.imageBase (run.target.entry.machine.x 30) := by
    rw [input,host]
    exact run.entry.returnOutside
  exact Word.completion_of_path (after 2) run.a run.target result.code run.observation
    result.path.decoded result.path.safe result.path.inCode result.path.reserved
    runtime.compatible input returned aligned outside
    (observe_pair run _ _ 0 result.registers result.memory result.ghosts future.observed)
    (abi_pair run _ _ 0 result.registers future.abi)

#print axioms FutureResult.prepend
end SDscan.Split.Quote
