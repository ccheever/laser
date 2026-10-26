import S4Shape.V2.Prep.RootEofLoopEntry
import S4Shape.V2.Prep.RootEofDedentSource
import S4Shape.V2.Prep.RootEmitOrigins

-- @ref LLP 0002.003#118-s4-the-route — close the repeated EOF-dedent source row from RootPre and actual source reachability alone.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768

def rootAfterEofDedents : Stmt → Bool := fun stmt => !(rootEofDedentTarget stmt)

theorem root_after_eof_dedents_certificate :
    HeadTasks rootAfterEofDedents [.stmt Eof.eofKind,.stmt Eof.last,.stmt returnSetup] := by
  constructor <;> decide +kernel

theorem root_eof_dedent_context_origins : RootEmitContextOrigins .eofDedent := by
  intro a entry c count pre reached same rest pending
  have call : c.todo = .stmt (.call [] "emit" [.buffer "toks",.value (.local "$callArgument327"),
      .value (.local "$callArgument328"),.value (.local "$callArgument329"),.value (.local "$callArgument330"),
      .inout (LexState.names "s@5117")] ⟨"lexer.lsr",323,7,[]⟩) :: rest := pending
  obtain ⟨gate,enabled,actualN,actual⟩ := root_eof_dedent_enabled pre reached same call (by rfl)
  let successBase := {gate.after with todo := .stmt returnSetup :: entry.todo}
  have test : evalBool gate.after.frame gate.after.state Eof.test = .ok true := by
    simpa only [enabled,decide_true] using gate.test
  have branch : step lexerS3 gate.after = .next {successBase with todo := .stmt Eof.success :: successBase.todo} := by
    simp only [step,perform,gate.afterTodo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true]
    rfl
  obtain ⟨base,prefixN,prefix_,frame,epoch,ready,reads,baseTodo⟩ := root_eof_loop_entry a entry successBase
    gate.state gate.count gate.consumed (gate.ready.todo _) gate.line enabled rfl
  let loopStart := {base with todo := .loopHead Eof.loopPrep Eof.loopTest Eof.loopAnn Eof.loopBody none :: base.todo}
  have prefixPath : Steps lexerS3 (1+prefixN) gate.after loopStart := (Steps.single branch).trans prefix_
  have prefixEpoch : loopStart.state.nextCell = gate.after.state.nextCell := epoch
  have globalStart := gate.reached.trans ((Steps.single gate.next).trans prefixPath)
  have baseFrame : base.frame = entry.frame := frame.trans gate.afterFrame
  by_cases early : actualN < 1+prefixN
  · exact False.elim (no_emit_inside_no_allocation prefixPath prefixEpoch actual early call)
  · have insidePrefix := cancel_prefix prefixPath actual (by omega)
    have lower := ready.stack.1
    have normalized : Eof.Ready a base {gate.state with line := gate.state.line+1}
        gate.count gate.consumed (gate.count-1+1) := by
      simpa only [Nat.sub_add_cancel lower] using ready
    have old := root_oldActivation (root_pre_ready pre)
    have baseOld : OldActivation lexerS3 base.frame entry.state.nextCell := by simpa only [baseFrame] using old
    have bound : entry.state.nextCell ≤ base.state.nextCell := by
      have counter := steps_nextCell_mono globalStart
      exact counter
    obtain ⟨t,loopN,loopPath,covered,tReady,tReads,tTodo,tFrame⟩ := root_eof_loop_covered a (gate.count-1)
      base {gate.state with line := gate.state.line+1} gate.count gate.consumed 1 none rfl normalized reads enabled
      (by omega) lower (Or.inl rfl) baseOld bound
    by_cases inLoop : actualN-(1+prefixN) < loopN
    · have origin := covered c _ insidePrefix inLoop (same.trans baseFrame.symm) (root_source_callers pre reached same)
        _ _ _ _ call
      obtain ⟨point,s,count',consumed,i,prior,tail,pointPath,pointFrame,pointReady,pointReads,pointEnabled,
        pointLower,pointInside,pointTodo,pointEpoch⟩ := origin
      exact ⟨point,_,globalStart.trans pointPath,pointFrame.trans baseFrame,
        .eofDedent pointReady pointReads pointEnabled pointLower pointInside pointTodo,pointEpoch⟩
    · have afterLoop := cancel_prefix loopPath insidePrefix (by omega)
      have globalEnd := globalStart.trans loopPath
      have tCounter : entry.state.nextCell ≤ t.state.nextCell := by
        have counter := steps_nextCell_mono globalEnd
        exact counter
      have initialScope : ScopeInvariant entry.frame entry.todo (HeadTasks rootAfterEofDedents) t := by
        refine ⟨fun _ => ⟨[.stmt Eof.eofKind,.stmt Eof.last,.stmt returnSetup],?_,root_after_eof_dedents_certificate⟩,?_⟩
        · simpa only [rootEofLoopTail,List.cons_append,List.nil_append] using tTodo.trans baseTodo
        · intro saved member _
          rw [tReady.current.2.2.1] at member
          contradiction
      have scope := headSyntax_steps old tCounter initialScope afterLoop
      have heads := source_scope_head scope same call
      cases heads

theorem root_eof_dedent_source_row : RootEmitSourceRow .eofDedent :=
  root_emit_source_row_of_context_origins root_eof_dedent_context_origins

theorem root_eof_dedent_source_of_selected (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest)
    (selected : rootEofDedentTarget (.call dst "emit" args site) = true) :
    EmitSiteFacts .root a entry c (rootWrites a) := by
  obtain ⟨occurrence,equal⟩ := root_emit_source_site pre reached same pending
  have exactTodo : c.todo = .stmt occurrence.statement :: rest := by rw [← equal]; exact pending
  rw [equal] at selected
  have target : rootEofDedentTarget occurrence.statement = decide (occurrence = .eofDedent) := by
    cases occurrence <;> decide +kernel
  rw [target] at selected
  have occurrenceEq : occurrence = .eofDedent := of_decide_eq_true selected
  subst occurrence
  exact root_eof_dedent_source_row a entry c count pre reached same rest exactTodo

#print axioms root_eof_dedent_context_origins
#print axioms root_eof_dedent_source_row
end S4Shape.Callee
