import S4Shape.V2.Prep.RootEofSource
import S4Shape.V2.Prep.RootEofDedentCheckpoint

-- @ref LLP 0002.003#118-s4-the-route — every reachable EOF dedent call is after the original checked EOF gate and on its enabled branch; loop repetition adds no admission premise.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 def rootEofDedentTarget : Stmt → Bool
  | .call [] "emit" [.buffer "toks",.value (.local "$callArgument327"),.value (.local "$callArgument328"),
      .value (.local "$callArgument329"),.value (.local "$callArgument330"),.inout _] _ => true
  | _ => false

 def rootEofDedentAfter : Stmt → Bool
  | .assign "$equalityRight321" _ => false
  | _ => true

 theorem root_eof_dedent_tail_certificate : tasksTails rootEofDedentTarget rootEofDedentAfter [.stmt LaserFragment.fn_935.body] = true := by decide +kernel

 theorem root_eof_dedent_source_discipline (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c) :
    ScopeInvariant entry.frame entry.todo (FlowTailTasks rootEofDedentTarget rootEofDedentAfter) c := by
  have ready := root_pre_ready pre
  have initial : ScopeInvariant entry.frame entry.todo (FlowTailTasks rootEofDedentTarget rootEofDedentAfter)
      {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} := by
    refine ⟨fun _ => ⟨[.stmt LaserFragment.fn_935.body],rfl,?_,root_eof_dedent_tail_certificate⟩,?_⟩
    · simpa [FlowTasks,List.any_cons,List.all_cons,prepTaskReturns,flowTaskCalls,flowCalls,tasksScoped,prepTaskScoped,loopDepth,loopReturns]
        using And.intro root_returns_certificate (And.intro
          (show flowCalls (fun _ => true) LaserFragment.fn_935.body = true from by decide +kernel) root_scoped_certificate)
    · intro saved member same
      exact False.elim (ready_callers_exclude ready saved member same)
  exact flowTailSyntax_steps (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo})
    (root_oldActivation ready) (Nat.le_refl _) initial reached

 theorem root_eof_dedent_enabled
    (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest)
    (selected : rootEofDedentTarget (.call dst "emit" args site) = true) :
    ∃ gate : RootEofGate a entry, gate.state.nref = 0 ∧ ∃ n, Steps lexerS3 n gate.after c := by
  have ready := root_pre_ready pre
  have old := root_oldActivation ready
  have initialExclude := ready_callers_exclude ready
  have exclude := current_callers_exclude old initialExclude reached same
  have bound : entry.state.nextCell ≤ c.state.nextCell :=
    steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo}) reached
  have discipline := root_eof_dedent_source_discipline pre reached
  obtain ⟨gate⟩ := root_eof_gate pre
  have afterPath := gate.reached.trans (Steps.single gate.next)
  have afterBound : entry.state.nextCell ≤ gate.after.state.nextCell :=
    steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo}) afterPath
  have past : gate.steps+1 ≤ count := by
    by_cases earlier : count < gate.steps
    · have suffix := cancel_prefix reached gate.reached (Nat.le_of_lt earlier)
      have heads := flow_afterTarget_heads old bound discipline same exclude pending selected (by omega) suffix gate.frame gate.pending
      cases heads
    · by_cases equal : count = gate.steps
      · have eq := source_same_count (by simpa only [equal] using reached) gate.reached
        have todo := eq.symm ▸ gate.pending
        cases (List.cons.inj (pending.symm.trans todo)).1
      · omega
  have afterSuffix := cancel_prefix afterPath reached past
  by_cases enabled : gate.state.nref = 0
  · exact ⟨gate,enabled,_,afterSuffix⟩
  · have test : evalBool gate.after.frame gate.after.state Eof.test = .ok false := by simpa only [enabled,decide_false] using gate.test
    let skipped := {gate.after with todo := .stmt .skip :: .stmt returnSetup :: entry.todo}
    let finished := {gate.after with todo := .stmt returnSetup :: entry.todo}
    have branch : step lexerS3 gate.after = .next skipped := by
      simp only [step,perform,gate.afterTodo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,ite_false]
      rfl
    have skip : step lexerS3 skipped = .next finished := rfl
    have skippedPath := afterPath.trans (Steps.single branch)
    have finishedPath := skippedPath.trans (Steps.single skip)
    by_cases atAfter : count = gate.steps+1
    · have eq := source_same_count (by simpa only [atAfter] using reached) afterPath
      have todo := eq.symm ▸ gate.afterTodo
      cases (List.cons.inj (pending.symm.trans todo)).1
    · by_cases atSkipped : count = gate.steps+1+1
      · have eq := source_same_count (by simpa only [atSkipped] using reached) skippedPath
        have todo : c.todo = .stmt .skip :: .stmt returnSetup :: entry.todo := by rw [eq]
        cases (List.cons.inj (pending.symm.trans todo)).1
      · have suffix := cancel_prefix finishedPath reached (by omega)
        have initial : ScopeInvariant entry.frame entry.todo (HeadTasks (fun stmt => !(rootEofDedentTarget stmt))) finished := by
          refine ⟨fun _ => ⟨[.stmt returnSetup],rfl,?_,?_⟩,?_⟩
          · decide +kernel
          · decide +kernel
          · intro saved member _
            change saved ∈ gate.after.callers at member
            rw [gate.ready.current.2.2.1] at member
            contradiction
        have finishedBound : entry.state.nextCell ≤ finished.state.nextCell := afterBound
        have scope := headSyntax_steps old finishedBound initial suffix
        have heads := source_scope_head scope same pending
        simp only [stmtHeads,selected,Bool.not_true] at heads
        cases heads

#print axioms root_eof_dedent_enabled
end S4Shape.Callee
