import SClean.IRStatementNext

/-!
[inferred] Every actual next step has a related target next step, with target
safety and readonly preservation. The actual continuation is popped on both
sides before applying a statement row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose the exhaustive interpreter rows into real steps.
-/
namespace SClean.IRNext
open Validator Showcase.FragmentV1 Lower.FragmentV1 IREnvironment
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem performed {p : Program} {source next : Config} (stepped : Showcase.FragmentV1.step p source = .next next) :
    perform p source = .ok (.next next) := by
  unfold Showcase.FragmentV1.step at stepped
  cases result : perform p source with
  | error message => simp only [result] at stepped; cases stepped
  | ok transition =>
    have same : transition = .next next := by simpa only [result] using stepped
    simp only [same]

theorem advance (a b : EntryInput) (sourcePool targetPool : Addr) (sourceMemory targetMemory : Mem)
    (facts : Facts a b sourcePool targetPool sourceMemory targetMemory) (source target next : Config)
    (origins : Origins a source) (related : IRRelation.Related a sourcePool targetPool source target)
    (stepped : Showcase.FragmentV1.step lexerS3 source = .next next) :
    ∃ final, Showcase.FragmentV1.step lexerS3 target = .next final ∧ IRRelation.Related a sourcePool targetPool next final ∧
      SafeTransition lexerS3 b target.state final.state ∧ ImmutablePreserved lexerS3 b target.state.mem final.state.mem := by
  have actual := performed stepped
  by_cases pure : PurePerform.supported source = true
  · obtain ⟨final,performedTarget,related,safe,immutable⟩ := IRRelation.pure_next a b sourcePool targetPool source target next related pure actual
    exact ⟨final,(by simp only [Showcase.FragmentV1.step,performedTarget]),related,safe,immutable⟩
  · cases todo : source.todo with
    | nil => simp [PurePerform.supported,todo] at pure
    | cons item rest =>
      cases item with
      | stmt statement =>
        let sourceRest : Config := {source with todo := rest}
        let targetRest : Config := {target with todo := rest}
        have relation := IRRelation.with_todo a sourcePool targetPool source target related rest
        have sourcePerformed : performStmt lexerS3 sourceRest statement = .ok (.next next) := by
          simpa only [perform,todo] using actual
        have originRest : Origins a sourceRest := origins
        obtain ⟨final,targetPerformed,relation,safe,immutable⟩ := IRStatementNext.statement a b sourcePool targetPool sourceMemory targetMemory facts
          sourceRest targetRest next originRest relation statement sourcePerformed
        have targetTodo : target.todo = .stmt statement :: rest := (IRRelation.todo a sourcePool targetPool source target related).trans todo
        have performedTarget : perform lexerS3 target = .ok (.next final) := by
          simpa only [perform,targetTodo] using targetPerformed
        exact ⟨final,(by simp only [Showcase.FragmentV1.step,performedTarget]),relation,safe,immutable⟩
      | _ => simp [PurePerform.supported,todo,PureTasks.supported] at pure

#print axioms advance
end SClean.IRNext
