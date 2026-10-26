import S4Shape.V2.Root.ProgressLiteralInitialized
import S4Shape.V2.Root.ProgressLiteralRows
import Validator.Lower.FragmentV1.Simulation.Statements.Memory

/-!
[inferred] Pair the frozen and literal initialized headers. The exact two-store
models preserve equality on public addresses even when private memories differ.
-- @ref LLP 0002.003#118-s4-the-route — close initial replay with actual paths on both sides.
-/
namespace S4Shape.V2.RootProgress.Literal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Hoare.CoreRules
open Lower.FragmentV1.Simulation.Statements (value_write_congr_at)
set_option maxRecDepth 32768
set_option maxHeartbeats 600000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def headerValues (a : EntryInput) : List (Name × Value) :=
  RootSplit.Init.zero.values "s@5117" ++ [("count@5214",u64 1),("n@4773",u64 a.n),
    ("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)]

theorem initialized_inputs (a : EntryInput) (c : Config)
    (agree : Symbolic.Agrees c.frame c.state (initialHeaderEnv a)) : Inputs c (headerValues a) := by
  apply inputs_of_agrees agree
  intro nv member
  simp only [headerValues,RootSplit.Init.zero,LexState.values,List.mem_append,List.mem_cons,
    List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl | rfl | rfl | rfl
  all_goals simp [Symbolic.read,initialHeaderEnv,scalarEnv,RootSplit.Init.env,List.find?,Option.toExcept]

private theorem header_name_value (a : EntryInput) (name : Name) (member : name ∈ headerNames) :
    ∃ value, (name,value) ∈ headerValues a := by
  simp only [headerNames,RootSplit.Observation.keep,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals simp [headerValues,RootSplit.Init.zero,LexState.values]

private theorem initial_descriptors (entries : EntryPair LaserFragment.fn_935 shapeRoot visible c d) :
    ∀ name ∈ descriptorNames, c.frame.buffer name = d.frame.buffer name := by
  intro name member
  simp only [descriptorNames,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl
  · exact entries.buffers ⟨"b","u8",false⟩ (by decide +kernel)
  · exact entries.buffers ⟨"toks","Token",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"refs","Refusal",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"levels","Level",true⟩ (by decide +kernel)
  · exact entries.buffers ⟨"saved","Level",true⟩ (by decide +kernel)
  · exact entries.constants Simple.thresholdPool (by rw [Simple.threshold_constants]; simp)

theorem initial_models_agree (a : EntryInput) (c d : Config) (same : PublicEqual (Public a) c d) :
    ∀ addr, Public a addr →
      (RootSplit.Init.model a c.state).mem addr = (RootSplit.Init.model a d.state).mem addr ∧
      (RootSplit.Init.model a c.state).initialized addr = (RootSplit.Init.model a d.state).initialized addr := by
  intro addr member
  obtain ⟨memory,initialized⟩ := same addr member
  constructor
  · simp only [RootSplit.Init.model,Hoare.storedState,recordAccess,State.markInitialized]
    apply value_write_congr_at
    apply value_write_congr_at
    exact memory
  · simp only [RootSplit.Init.model,Hoare.storedState,recordAccess,State.markInitialized,initialized]

/-- All initialization, including the two stores and entry to the actual loop,
is now closed. This theorem has no emit/scan refinement premise. -/
theorem initial_stores_replay : InitialStoresReplay := by
  intro af av c d pre entries same contract pools started u ready
  obtain ⟨frozen⟩ := FrozenInit.source_initialized af c pre
  obtain ⟨v,prefix_,variant⟩ := finish_initialization af av c d u pre entries same contract ready
  have current := RootPhysical.header_current frozen.invariant
  have reads : Inputs frozen.header.c (headerValues af) := by
    intro nv member
    simp only [headerValues,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    have constants := frozen.invariant.2.2.2.2.1
    have stateInputs := current.2.2.2.2.1
    rw [frozen.zero,frozen.count] at stateInputs
    rcases member with state | rfl | rfl | rfl | rfl
    · exact stateInputs nv (List.mem_append_left _ state)
    · exact stateInputs _ (by simp)
    · exact stateInputs _ (by simp)
    · exact stateInputs _ (by simp)
    · exact constants _ (by simp)
  have variantInputs := initialized_inputs af v variant.agree
  refine ⟨frozen.header,v,frozen.path,frozen.invariant,prefix_,?_,?_⟩
  · refine ⟨variant.live,variant.callers,?_,?_,?_⟩
    · intro name member
      rw [frozen.path.effect.1,variant.frame]
      exact initial_descriptors entries name member
    · intro name member
      obtain ⟨value,inValues⟩ := header_name_value af name member
      exact (reads (name,value) inValues).trans (variantInputs (name,value) inValues).symm
    · intro addr member
      rw [frozen.memory,variant.memory,frozen.initialized,variant.initialized]
      exact initial_models_agree af c d entries.memory addr member
  · rw [frozen.previous]
    exact variant.todo

#print axioms initial_stores_replay
end S4Shape.V2.RootProgress.Literal
