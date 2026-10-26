import S4Shape.V2.RootJoint.JointStages

/-!+[inferred] One literal root replay supplies both canonical semantic fields.
The memory round's concrete stages and positive frozen chunks are retained;
descriptor authority supplies protection on those identical actual executions.
-- @ref LLP 0002.003#118-s4-the-route — decision 11: pay once for lex_spans simulation.
-/
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

abbrev Related := JointStages.Related
abbrev Aligned := JointStages.Aligned
abbrev Rows := JointStages.Rows

/-- The identical returned execution carries values, public initialized bytes,
the actual write footprint, safety and immutable memory. -/
structure Replayed (af av : EntryInput) (frozen : Result) (d : Config)
    extends RootProgress.ReplayResult af av frozen d where
  memory : PublicEqual (Public af) frozen.config result.config
  bytes : ByteEffect (rootWrites af) d.state result.config.state

theorem stage_rows (rows : Rows) : JointStages.Rows := rows

/-- This is the sole execution simulation. It consumes only a frozen run;
in particular there is no successful-variant-run premise. -/
theorem replay (rows : Rows) (emit : EmitRefines) (scan : ScanRefines) :
    AtRootEntries fun af av c d _ => RootMemory.Prepared d →
      ∀ fuel frozen values, run lexerS3 fuel c = frozen → frozen.outcome = .returned values →
        Nonempty (Replayed af av frozen d) := by
  intro af av c d pre entries same contract pools prepared fuel frozen values executed returned
  have stages := stage_rows rows
  have advance := JointStages.advance_of_rows stages emit scan af av
  have entry : Related af av c d := Or.inl ⟨pre,⟨entries⟩,same,contract,pools,prepared⟩
  obtain ⟨bytes⟩ := RootMemory.replay_to_boundary (Related af av) af advance fuel c d frozen entry executed returned
  have variantReturn : bytes.result.outcome = .returned values := bytes.outcome.trans returned
  have safe := returned_safe bodies_safe (entry_invariant af av c d pre entries same contract pools prepared)
    bytes.run variantReturn
  have effect : ByteEffect (rootWrites av) d.state bytes.result.config.state := by
    rw [← root_writes_same same]
    exact bytes.bytes
  exact ⟨{
    fuel := bytes.fuel
    result := bytes.result
    values := values
    run := bytes.run
    returned := variantReturn
    outcome := bytes.outcome
    initialized := RootProgress.public_initialized_of_equal bytes.memory
    safe := safe
    immutable := immutable_of_bytes contract effect
    memory := bytes.memory
    bytes := bytes.bytes }⟩

theorem certified_replay (rows : Rows) : EmitRefines → ScanRefines → RootProgress.CertifiedReplay := by
  intro emit scan af av c d pre entries same contract pools prepared frozen
  obtain ⟨result⟩ := replay rows emit scan af av c d pre entries same contract pools prepared
    frozen.fuel frozen.result frozen.values frozen.run frozen.returned
  exact ⟨result.toReplayResult⟩

theorem rootProgress (rows : Rows) : EmitRefines → ScanRefines → RootCompletes :=
  RootProgress.root_progress_of_certified_replay (certified_replay rows)

theorem rootMemory (rows : Rows) (emit : EmitRefines) (scan : ScanRefines) : RootMemoryAgrees := by
  intro af av c d pre entries same contract pools prepared runs
  obtain ⟨replayed⟩ := replay rows emit scan af av c d pre entries same contract pools prepared
    runs.frozenFuel runs.frozenResult runs.frozenValues runs.frozenRun runs.frozenReturn
  have endpoint := RootMemory.completed_results_equal shapeProgram d replayed.fuel runs.variantFuel
    replayed.result runs.variantResult replayed.run runs.variantRun
    (by rw [replayed.returned]; intro impossible; cases impossible)
    (by rw [runs.variantReturn]; intro impossible; cases impossible)
  have bytes : PublicEqual (Public af) runs.frozenResult.config runs.variantResult.config :=
    endpoint ▸ replayed.memory
  have byteEffect : ByteEffect (rootWrites af) d.state runs.variantResult.config.state := endpoint ▸ replayed.bytes
  have basic := RootMemory.variant_basic_effects entries runs
  have variant := (RootMemory.variant_cells af av c d pre entries same contract pools prepared runs).with_bytes
    basic.1 basic.2.1 byteEffect
  have frozen := RootMemory.frozen_effect af c _ _ pre runs.frozenRun _ runs.frozenReturn
  have outcomes : runs.frozenResult.outcome = runs.variantResult.outcome :=
    replayed.outcome.symm.trans (congrArg Result.outcome endpoint)
  obtain ⟨_,m,valid,_⟩ := pre
  exact ⟨RootMemory.result_observation_equal valid same _ _ bytes outcomes _ _
    runs.frozenObserved runs.variantObserved,bytes,frozen,variant⟩

/-- Both fields are projections of `replay`, over exactly four lexical stages.
Closed initialization, terminal return, success, outer control and EOF are
instantiated by `stage_rows`; they are not extra caller hypotheses. -/
theorem canonical (rows : Rows) (emit : EmitRefines) (scan : ScanRefines) :
    RootCompletes ∧ RootMemoryAgrees := ⟨rootProgress rows emit scan,rootMemory rows emit scan⟩

#print axioms replay
#print axioms rootProgress
#print axioms rootMemory
#print axioms canonical
end S4Shape.V2.RootJoint
