import S4Shape.V2.Prep.RootCoveredPaths

-- @ref LLP 0002.003#118-s4-the-route — all source-resource rows are closed throughout S3's complete EOF stage, including zero and repeated dedents.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 32768

def rootEofAllowed : Stmt → Bool
  | .call dst name args site => (name == "emit") &&
      (rootEofTarget (.call dst name args site) || rootEofDedentTarget (.call dst name args site))
  | _ => true

theorem root_eof_allowed_certificate : HeadTasks rootEofAllowed outerRest := by
  constructor <;> decide +kernel

theorem root_eof_resource_step (pre : RootPre a entry) (source : RootSourceAt entry c) (exited : Exited a c) :
    ∃ t, RootCoveredPath a entry c t ∧ EofReady a t := by
  obtain ⟨t,path,ready⟩ := eof_step a (helper_summaries a) c exited
  refine ⟨t,⟨path,path.count,path.steps,?_⟩,ready⟩
  intro current k reached before same callers
  obtain ⟨s,count,consumed,cur,line,base,bounded,full,stack,budget,reads,todo⟩ := exited
  obtain ⟨prior,prefix_,frame⟩ := source
  have initialScope : ScopeInvariant entry.frame entry.todo (HeadTasks rootEofAllowed) (outerSuffix entry.todo c) := by
    refine ⟨fun _ => ⟨outerRest,?_,root_eof_allowed_certificate⟩,?_⟩
    · simp only [outerSuffix,cur.2.2.1,List.isEmpty_nil,ite_true,todo]
    · intro saved member _
      simp only [outerSuffix,cur.2.2.1,outerCallers,List.not_mem_nil] at member
  have old := root_oldActivation (root_pre_ready pre)
  have bound : entry.state.nextCell ≤ (outerSuffix entry.todo c).state.nextCell := by
    have counter := steps_nextCell_mono prefix_
    exact counter
  have scope := headSyntax_steps old bound initialScope reached
  have source : RootSourceAt entry c := ⟨prior,prefix_,frame⟩
  obtain ⟨globalCount,globalReached⟩ := source.extended pre reached
  constructor
  · intro dst args site rest pending
    have heads := source_scope_head scope same pending
    cases heads
  · intro dst args site rest pending
    have heads := source_scope_head scope same pending
    cases heads
  · intro dst args site rest pending
    have heads := source_scope_head scope same pending
    cases heads
  · intro dst args site rest pending
    have heads := source_scope_head scope same pending
    have selected : rootEofTarget (.call dst "emit" args site) = true ∨
        rootEofDedentTarget (.call dst "emit" args site) = true := by
      simpa only [stmtHeads,rootEofAllowed,beq_self_eq_true,Bool.true_and,Bool.or_eq_true_iff] using heads
    rcases selected with finalEof | dedent
    · exact root_final_emit_source pre globalReached same pending finalEof
    · exact root_eof_dedent_source_of_selected pre globalReached same pending dedent

#print axioms root_eof_resource_step
end S4Shape.Callee
