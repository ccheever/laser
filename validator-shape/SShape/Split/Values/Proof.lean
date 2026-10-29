import SShape.Split.Values.Trace
import SShape.Split.Rows

/-!
[observed] The actual source paths, finite scalar summaries and live-state
adapters are kernel checked in the imported modules.
[inferred] Their composition gives the frozen returned-value obligations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the shaped values row on actual projected execution.
-/
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem final_public (r : Fin 31) (member : r.val ∈ [0,1,2]) : r.val ∈ finalLive := by
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with same | same | same <;> rw [same] <;> decide

 theorem final_callee (r : Fin 31) (lower : 19 ≤ r.val) (upper : r.val < 29) : r.val ∈ finalLive := by
  have values : ∀ r : Fin 31, 19 ≤ r.val → r.val < 29 → r.val ∈ finalLive := by decide +kernel
  exact values r lower upper

 theorem initial_live (run : SShape.Run) : LiveEq (ordinaryLive 0) (Reference.state run.a run.target).machine run.target.machine := by
  intro q member
  have locations := live_locations 0 (by decide) q (List.mem_filter.mp member).1
  rcases locations with physical | flags
  · simp only [view,SPromote.WordView.view,physical,↓reduceDIte]
    rfl
  · subst q
    rfl

 theorem proof : SShape.Split.ValuesRow := by
  intro run
  have values := trace_values run run.instructions.length run.instructions (Reference.state run.a run.target) run.target 0
    (Nat.le_refl _) (by decide) (by decide +kernel) (initial_machine run) (initial_live run)
    run.located run.safe (Monitor.source_path run) run.returned
  refine ⟨fun r member => values.1.register r (final_public r member),
    fun r lower upper => values.1.register r (final_callee r lower upper),?_⟩
  exact values.2.trans (congrArg (fun state : Arm64.State => state.x 30) (PathCompletion.snapshot run.a run.target run.entry).2.2).symm

#print axioms proof
end SShape.Split.Values
