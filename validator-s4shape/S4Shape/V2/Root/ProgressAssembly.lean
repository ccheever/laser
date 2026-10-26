import S4Shape.V2.Root.ProgressReplay
import S4Shape.V2.Root.ProgressFuel

/-!
[inferred] One replay with protection and initialization discharges the earlier
three residual rows, including their quantification over arbitrary run fuels.
-- @ref LLP 0002.003#118-s4-the-route — retain one actual replay witness for execution, safety and output.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def CertifiedReplay : Prop :=
  AtRootEntries fun af av c d _ => Started d →
    ∀ frozen : FrozenRun af c, Nonempty (ReplayResult af av frozen.result d)

theorem certified_replay_of_step_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : StepRows related) (emit : EmitRefines) (scan : ScanRefines) : CertifiedReplay := by
  intro af av c d pre entries same contract pools started frozen
  exact replay_returned (related af av) af av (rows.next emit scan af av)
    (rows.returned emit scan af av) frozen.fuel c d frozen.result
    (rows.initial af av c d pre entries same contract pools started) frozen.run
    ⟨frozen.values,frozen.returned⟩

theorem replay_result_eq (replayed : ReplayResult af av frozen d)
    (variant : VariantRun av d) : replayed.result = variant.result := by
  apply completed_results_eq shapeProgram d replayed.fuel variant.fuel _ _ replayed.run variant.run
  · rw [replayed.returned]; intro impossible; cases impossible
  · rw [variant.returned]; intro impossible; cases impossible

theorem replay_protection (replayed : ReplayResult af av frozen d)
    (variant : VariantRun av d) :
    AccessSafe shapeProgram av variant.fuel d ∧
      ImmutablePreserved shapeProgram av d.state.mem variant.result.config.state.mem := by
  refine ⟨access_safe_of_completed shapeProgram av replayed.fuel variant.fuel d replayed.safe ?_,?_⟩
  · rw [replayed.run,replayed.returned]; intro impossible; cases impossible
  · rw [← replay_result_eq replayed variant]
    exact replayed.immutable

theorem replay_output (af av : EntryInput) (c d : Config) (pre : RootPre af c)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (frozen : FrozenRun af c) (replayed : ReplayResult af av frozen.result d)
    (variant : VariantRun av d) : OutputReady av variant.result := by
  obtain ⟨_,m,contract,_⟩ := pre
  rw [← replay_result_eq replayed variant]
  exact output_ready_of_replay af av m frozen.result replayed.result contract same
    replayed.outcome replayed.initialized
    (output_ready_of_observed af frozen.result frozen.observation frozen.observed)

theorem replay_rows_of_certified
    (replay : EmitRefines → ScanRefines → CertifiedReplay) : Rows where
  execution := by
    intro emit scan af av c d pre entries same contract pools started frozen
    obtain ⟨replayed⟩ := replay emit scan af av c d pre entries same contract pools started frozen
    exact ⟨replayed.toVariantRun⟩
  protection := by
    intro emit scan af av c d pre entries same contract pools started variant
    obtain ⟨frozen⟩ := frozen_completion af c pre
    obtain ⟨replayed⟩ := replay emit scan af av c d pre entries same contract pools started frozen
    exact replay_protection replayed variant
  output := by
    intro emit scan af av c d pre entries same contract pools started variant
    obtain ⟨frozen⟩ := frozen_completion af c pre
    obtain ⟨replayed⟩ := replay emit scan af av c d pre entries same contract pools started frozen
    exact replay_output af av c d pre same frozen replayed variant

theorem replay_rows_of_step_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : StepRows related) : Rows :=
  replay_rows_of_certified (certified_replay_of_step_rows related rows)

/-- Exact replacement expression for SemanticRows.rootProgress, once the local
cleanup simulation rows have been supplied. No shared assembly is edited. -/
theorem root_progress_of_certified_replay
    (replay : EmitRefines → ScanRefines → CertifiedReplay) :
    EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_replay_rows (replay_rows_of_certified replay)

theorem root_progress_of_step_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : StepRows related) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_certified_replay (certified_replay_of_step_rows related rows)

#print axioms replay_protection
#print axioms replay_output
#print axioms replay_rows_of_step_rows
#print axioms root_progress_of_certified_replay
end S4Shape.V2.RootProgress
