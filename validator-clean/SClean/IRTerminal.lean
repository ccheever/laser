import SClean.IRNoMemoryReturn

/-!
[inferred] Observed returns use pure interpreter control. Unsupported memory
statements cannot manufacture a returned outcome; both actual terminal
configurations retain the public-byte and pool relocation invariant.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close terminal coverage for pool-relocated replay.
-/
namespace SClean.IRTerminal
open Validator Showcase.FragmentV1 Lower.FragmentV1 IREnvironment
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem performed {p : Program} {source final : Config} {values : List Value}
    (stepped : Showcase.FragmentV1.step p source = .halt (.returned values) final) :
    perform p source = .ok (.halt (.returned values) final) := by
  unfold Showcase.FragmentV1.step at stepped
  cases result : perform p source with
  | error message => simp only [result] at stepped; cases stepped
  | ok transition =>
    have same : transition = .halt (.returned values) final := by simpa only [result] using stepped
    simp only [same]

theorem supported {p : Program} {source final : Config} {values : List Value}
    (result : perform p source = .ok (.halt (.returned values) final)) : PurePerform.supported source = true := by
  cases todo : source.todo with
  | nil => simp only [PurePerform.supported,todo]
  | cons item rest =>
    simp only [PurePerform.supported,todo]
    cases item with
    | stmt statement =>
      change PureTasks.supported (.stmt statement) = true
      change PureStatements.supported statement = true
      cases memory : PureStatements.supported statement with
      | true => rfl
      | false =>
        have returned : performStmt p {source with todo := rest} statement = .ok (.halt (.returned values) final) := by
          simpa only [perform,todo] using result
        exact False.elim (IRNoMemoryReturn.statement p {source with todo := rest} final statement values memory returned)
    | _ => simp only [PurePerform.supported,todo,PureTasks.supported]

theorem returned (a b : EntryInput) (sourcePool targetPool : Addr) (source target final : Config) (values : List Value)
    (related : IRRelation.Related a sourcePool targetPool source target)
    (stepped : Showcase.FragmentV1.step lexerS3 source = .halt (.returned values) final) :
    ∃ targetFinal, Showcase.FragmentV1.step lexerS3 target = .halt (.returned values) targetFinal ∧
      IRRelation.Related a sourcePool targetPool final targetFinal ∧ SafeTransition lexerS3 b target.state targetFinal.state ∧
      ImmutablePreserved lexerS3 b target.state.mem targetFinal.state.mem := by
  have result := performed stepped
  obtain ⟨targetFinal,resultTarget,relation,safe,immutable⟩ := IRRelation.pure_halt a b sourcePool targetPool source target final (.returned values)
    related (supported result) result
  exact ⟨targetFinal,(by simp only [Showcase.FragmentV1.step,resultTarget]),relation,safe,immutable⟩

#print axioms returned
end SClean.IRTerminal
