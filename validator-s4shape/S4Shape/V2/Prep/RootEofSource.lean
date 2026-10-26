import S4Shape.V2.Prep.RootEofGate

-- @ref LLP 0002.003#118-s4-the-route — discharge final EOF emit admission at every reachable frozen source call, including the suppressed branch.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem steps_zero_endpoints (path : Steps p 0 c d) : c = d := by
  cases path
  rfl

 theorem source_same_count {initial : Config} (first : Steps p n initial c) (second : Steps p n initial d) : c = d := by
  have suffix := cancel_prefix first second (Nat.le_refl n)
  exact steps_zero_endpoints (by simpa only [Nat.sub_self] using suffix)

 theorem source_scope_head
    (scope : ScopeInvariant frame suffix (HeadTasks allowed) c) (same : c.frame = frame)
    (pending : c.todo = .stmt stmt :: rest) : stmtHeads allowed stmt = true := by
  obtain ⟨active,todo,valid⟩ := scope.current same
  cases active with
  | nil => exact False.elim (headTasks_nonempty valid rfl)
  | cons task tail =>
    have head := (List.cons.inj (todo.symm.trans pending)).1
    have checks : taskHeads allowed task = true ∧ tail.all (taskHeads allowed) = true := by
      simpa only [List.all_cons,Bool.and_eq_true] using valid.2
    simpa only [head,taskHeads] using checks.1

 theorem root_final_emit_source
    (pre : RootPre a entry)
    (reached : Steps lexerS3 count {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo} c)
    (same : c.frame = entry.frame)
    (pending : c.todo = .stmt (.call dst "emit" args site) :: rest)
    (selected : rootEofTarget (.call dst "emit" args site) = true) :
    EmitSiteFacts .root a entry c (rootWrites a) := by
  have entryReady := root_pre_ready pre
  have old := root_oldActivation entryReady
  have initialExclude := ready_callers_exclude entryReady
  have exclude := current_callers_exclude old initialExclude reached same
  have bound : entry.state.nextCell ≤ c.state.nextCell :=
    steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo}) reached
  have discipline := root_eof_source_discipline pre reached
  obtain ⟨gate⟩ := root_eof_gate pre
  have afterPath := gate.reached.trans (Steps.single gate.next)
  have afterBound : entry.state.nextCell ≤ gate.after.state.nextCell :=
    steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo}) afterPath
  by_cases enabled : gate.state.nref = 0
  · let base := {gate.after with todo := .stmt returnSetup :: entry.todo}
    let yes := {gate.after with todo := .stmt Eof.success :: .stmt returnSetup :: entry.todo}
    have test : evalBool gate.after.frame gate.after.state Eof.test = .ok true := by simpa only [enabled,decide_true] using gate.test
    have branch : step lexerS3 gate.after = .next yes := by
      simp only [step,perform,gate.afterTodo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,ite_true]
      rfl
    obtain ⟨checkpoint,n,path,checkpointFrame,tail,facts⟩ := root_eof_enabled_checkpoint a entry base gate.state gate.count gate.consumed
      (gate.ready.todo _) gate.line enabled rfl
    obtain ⟨tail,call⟩ := tail
    have whole := afterPath.trans ((Steps.single branch).trans path)
    have frame : checkpoint.frame = entry.frame := checkpointFrame.trans gate.afterFrame
    have checkpointBound : entry.state.nextCell ≤ checkpoint.state.nextCell :=
      steps_nextCell_mono (c := {entry with todo := .stmt LaserFragment.fn_935.body :: entry.todo}) whole
    have checkpointExclude := current_callers_exclude old initialExclude whole frame
    by_cases earlier : count < gate.steps+1+(1+n)
    · have suffix := cancel_prefix reached whole (Nat.le_of_lt earlier)
      have heads := flow_afterTarget_heads old bound discipline same exclude pending selected (by omega) suffix frame call
      cases heads
    · have suffix := cancel_prefix whole reached (by omega)
      by_cases later : gate.steps+1+(1+n) < count
      · have checkpointDiscipline := root_eof_source_discipline pre whole
        have heads := flow_afterTarget_heads old checkpointBound checkpointDiscipline frame checkpointExclude call (by rfl)
          (by omega) suffix same pending
        simp only [stmtHeads,rootEofAfter,selected,Bool.not_true] at heads
        cases heads
      · have equal : count = gate.steps+1+(1+n) := by omega
        subst count
        have zero : Steps lexerS3 0 checkpoint c := by simpa only [Nat.sub_self] using suffix
        cases zero
        exact facts
  · have test : evalBool gate.after.frame gate.after.state Eof.test = .ok false := by simpa only [enabled,decide_false] using gate.test
    let skipped := {gate.after with todo := .stmt .skip :: .stmt returnSetup :: entry.todo}
    let finished := {gate.after with todo := .stmt returnSetup :: entry.todo}
    have branch : step lexerS3 gate.after = .next skipped := by
      simp only [step,perform,gate.afterTodo,test,Bind.bind,Except.bind,Pure.pure,Except.pure,Bool.false_eq_true,ite_false]
      rfl
    have skip : step lexerS3 skipped = .next finished := rfl
    by_cases earlier : count < gate.steps
    · have suffix := cancel_prefix reached gate.reached (Nat.le_of_lt earlier)
      have heads := flow_afterTarget_heads old bound discipline same exclude pending selected (by omega) suffix gate.frame gate.pending
      cases heads
    · have skippedPath := afterPath.trans (Steps.single branch)
      have finishedPath := skippedPath.trans (Steps.single skip)
      by_cases atGate : count = gate.steps
      · have eq := source_same_count (by simpa only [atGate] using reached) gate.reached
        have todo := eq.symm ▸ gate.pending
        cases (List.cons.inj (pending.symm.trans todo)).1
      · by_cases atAfter : count = gate.steps+1
        · have eq := source_same_count (by simpa only [atAfter] using reached) afterPath
          have todo := eq.symm ▸ gate.afterTodo
          cases (List.cons.inj (pending.symm.trans todo)).1
        · by_cases atSkipped : count = gate.steps+1+1
          · have eq := source_same_count (by simpa only [atSkipped] using reached) skippedPath
            have todo : c.todo = .stmt .skip :: .stmt returnSetup :: entry.todo := by rw [eq]
            cases (List.cons.inj (pending.symm.trans todo)).1
          · have suffix := cancel_prefix finishedPath reached (by omega)
            have initial : ScopeInvariant entry.frame entry.todo (HeadTasks rootEofAfter) finished := by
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
            simp only [stmtHeads,rootEofAfter,selected,Bool.not_true] at heads
            cases heads

#print axioms root_final_emit_source
end S4Shape.Callee
