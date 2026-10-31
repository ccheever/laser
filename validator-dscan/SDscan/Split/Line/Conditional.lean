import SDscan.Split.Line.Replay
import SDscan.Split.Line.Endpoint

/-! [inferred] Whole-caller assembly with explicit source provenance.
This is not the requested closed LineRow proof: SourceProvenance still has
to be established from each Run and its actual predecessor path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the frozen whole completion without hiding an unproved source lemma.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem initial_index (run : Run 3) : sourceIndex run (Reference.state 3 run.a run.target) = 0 := by
  have pc := (Reference.artifact 3 run.a run.target run.entry).pc
  change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*0) at pc
  exact source_index_pc run _ 0 (by decide) pc

theorem initial_route (run : Run 3) (trace : SourceTrace run) :
    Boundary run (continuationIndex run trace.code (Reference.state 3 run.a run.target))
      (Reference.state 3 run.a run.target) run.target := by
  cases code : trace.code with
  | nil =>
    have returned := trace.returned
    rw [code] at returned
    have pc := (Reference.artifact 3 run.a run.target run.entry).pc
    change (Reference.state 3 run.a run.target).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*0) at pc
    have host : (Reference.state 3 run.a run.target).entry.machine.x 30 = run.target.entry.machine.x 30 := by
      rw [run.entry.canonical]; rfl
    exact False.elim (host_not_index run 0 (by decide) (host.symm.trans (returned.symm.trans pc)))
  | cons instruction rest =>
    change Boundary run (sourceIndex run (Reference.state 3 run.a run.target)) _ _
    rw [initial_index]
    exact initial_boundary run

theorem completion_of_replay (run : Run 3) (trace : SourceTrace run)
    (replayed : Replay run trace.code (Reference.state 3 run.a run.target) run.target) :
    MachineCompletion (after 3) run.a run.target run.observation := by
  obtain ⟨code,decoded,safe,inCode,reserved,related⟩ := replayed
  have host : (Reference.state 3 run.a run.target).entry.machine.x 30 = run.target.entry.machine.x 30 := by
    rw [run.entry.canonical]; rfl
  apply Word.completion_of_path (after 3) run.a run.target code run.observation decoded safe inCode reserved
    (target_initial_runtime run).compatible
  · rw [run.entry.canonical]; rfl
  · exact related.pc.symm.trans (trace.returned.trans host)
  · have canonical : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
    rw [canonical]
    exact run.entry.returnAligned
  · have canonical : run.target.entry.machine.x 30 = run.target.machine.x 30 := by rw [run.entry.canonical]; rfl
    have input : run.target.entry.input = run.a := by rw [run.entry.canonical]; rfl
    rw [canonical,input]
    exact run.entry.returnOutside
  · exact endpoint_observation run _ _ related.heap related.data trace.observed
  · exact endpoint_abi run _ _ related.heap related.data trace.abi

theorem completion_of_source_provenance (run : Run 3) (trace : SourceTrace run)
    (provenance : SourceProvenance run trace) : MachineCompletion (after 3) run.a run.target run.observation := by
  apply completion_of_replay run trace
  exact replay_bounded run trace provenance trace.code.length trace.code _ _ (Nat.le_refl _)
    (initial_history run trace) (initial_route run trace)

theorem proof_of_source_provenance
    (provenance : ∀ (run : Run 3) (trace : SourceTrace run), SourceProvenance run trace) : LineRow := by
  intro run
  obtain ⟨trace⟩ := source_trace run
  exact completion_of_source_provenance run trace (provenance run trace)

#print axioms completion_of_source_provenance
#print axioms proof_of_source_provenance
end SDscan.Split.Line
