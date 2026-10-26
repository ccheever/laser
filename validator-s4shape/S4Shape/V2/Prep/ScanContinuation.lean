import S4Shape.V2.Prep.Activation
import S4Shape.Callee.ControlNext
import S4Shape.Callee.ControlSteps

-- @ref LLP 0002.003#118-s4-the-route — attach a real continuation to one old activation while preserving every scalar state and nested call.
namespace S4Shape.Callee.ScanCoverage
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open Hoare.Symbolic (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
variable {c d : Config} {frame : Frame} {suffix : List Task}

noncomputable def callerSuffix (frame : Frame) (suffix : List Task) (saved : Caller) : Caller := by
  classical
  exact {saved with rest := if saved.frame = frame then saved.rest ++ suffix else saved.rest}

noncomputable def activationSuffix (frame : Frame) (suffix : List Task) (c : Config) : Config := by
  classical
  exact {c with
    todo := (if c.frame = frame then c.todo ++ suffix else c.todo)
    callers := c.callers.map (callerSuffix frame suffix)}

@[simp] theorem callerSuffix_frame : (callerSuffix frame suffix saved).frame = saved.frame := by
  classical
  rfl
@[simp] theorem callerSuffix_destinations : (callerSuffix frame suffix saved).destinations = saved.destinations := by
  classical
  rfl
@[simp] theorem activationSuffix_frame : (activationSuffix frame suffix c).frame = c.frame := by
  classical
  rfl
@[simp] theorem activationSuffix_state : (activationSuffix frame suffix c).state = c.state := by
  classical
  rfl
@[simp] theorem activationSuffix_cons (task : Task) :
    activationSuffix frame suffix {c with todo := task :: rest} =
      {activationSuffix frame suffix {c with todo := rest} with todo :=
        task :: (activationSuffix frame suffix {c with todo := rest}).todo} := by
  classical
  by_cases h : c.frame = frame <;> simp [activationSuffix,h]

@[simp] theorem suffix_callers_any (test : Frame → Bool) :
    (c.callers.map (callerSuffix frame suffix)).any (fun saved => test saved.frame) =
      c.callers.any (fun saved => test saved.frame) := by
  simp [List.any_map,Function.comp_def]

theorem prepareCall_suffix (prepared : prepareCall p c dst name args = .ok d)
    (fresh : d.frame ≠ frame) :
    prepareCall p (activationSuffix frame suffix c) dst name args =
      .ok (activationSuffix frame suffix d) := by
  classical
  unfold prepareCall at prepared ⊢
  simp only [activationSuffix,suffix_callers_any]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at prepared ⊢
  split at prepared
  · simp_all [Bind.bind,Except.bind]
  · rename_i noRecursion
    try simp only [noRecursion,ite_false]
    repeat' (split at prepared <;> (try simp_all [List.all_eq_true,List.any_eq_true,activationSuffix,Bind.bind,Except.bind,Pure.pure,Except.pure]))
    all_goals cases prepared
    all_goals simp_all [activationSuffix,callerSuffix,List.map_cons,List.map_nil,Functor.map,Except.map]
    all_goals repeat' (split <;> (try simp_all [List.all_eq_true,List.any_eq_true]))
    all_goals grind

theorem returnValues_suffix (returned : returnValues c values = .ok (.next d)) :
    returnValues (activationSuffix frame suffix c) values = .ok (.next (activationSuffix frame suffix d)) := by
  classical
  unfold returnValues at returned ⊢
  simp only [activationSuffix]
  simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at returned ⊢
  split at returned
  · contradiction
  · rename_i accepted
    simp only [accepted,ite_false]
    cases callers : c.callers with
    | nil => simp only [callers] at returned; cases returned
    | cons saved older =>
      simp only [callers] at returned
      simp only [callers,List.map_cons,callerSuffix_frame,callerSuffix_destinations]
      cases assigned : assignValues saved.frame c.state saved.destinations values with
      | error message => simp only [assigned] at returned; cases returned
      | ok state =>
        simp only [assigned,Except.ok.injEq,Transition.next.injEq] at returned
        subst d
        simp [assigned,activationSuffix,callerSuffix]

theorem performStmt_suffix (old : OldActivation p frame limit)
    (bound : limit ≤ c.state.nextCell)
    (actual : performStmt p c stmt = .ok (.next d)) :
    performStmt p (activationSuffix frame suffix c) stmt = .ok (.next (activationSuffix frame suffix d)) := by
  classical
  cases stmt with
  | call dst name args site =>
    obtain ⟨entered,prepared,done⟩ := bind_ok.mp actual
    cases done
    simp only [performStmt,prepareCall_suffix prepared (old.not_prepared bound prepared),Bind.bind,Except.bind,Pure.pure,Except.pure]
  | ret es =>
    obtain ⟨values,evaluated,returned⟩ := bind_ok.mp actual
    simp only [performStmt,activationSuffix,evaluated,Bind.bind,Except.bind]
    exact returnValues_suffix returned
  | breakLoop | continueLoop =>
    all_goals obtain ⟨tasks,exited,done⟩ := bind_ok.mp actual
    all_goals cases done
    all_goals by_cases h : c.frame = frame
    all_goals simp [performStmt,activationSuffix,h,exited,loopExit_append exited suffix,Functor.map,Except.map]
  | _ =>
    all_goals by_cases h : c.frame = frame
    all_goals simp only [performStmt,activationSuffix,h,ite_true,ite_false,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
    all_goals repeat' (split at actual <;> (try simp_all [activationSuffix,Bind.bind,Except.bind,Pure.pure,Except.pure]))
    all_goals cases actual
    all_goals simp_all [activationSuffix,callerSuffix,Functor.map,Except.map]

theorem step_suffix (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (nonvoid : frame.results ≠ []) (next : step p c = .next d) :
    step p (activationSuffix frame suffix c) = .next (activationSuffix frame suffix d) := by
  classical
  have actual := perform_of_next next
  have transported : perform p (activationSuffix frame suffix c) = .ok (.next (activationSuffix frame suffix d)) := by
    cases todo : c.todo with
    | nil =>
      by_cases h : c.frame = frame
      · have nonempty : c.frame.results.isEmpty = false := by
          rw [h]
          cases results : frame.results with
          | nil => exact False.elim (nonvoid results)
          | cons => rfl
        simp [perform,todo,nonempty] at actual
      · cases callers : c.callers with
        | nil =>
          simp only [perform,todo,callers,List.isEmpty_nil] at actual
          split at actual <;> simp_all [Bind.bind,Except.bind,Pure.pure,Except.pure]
        | cons saved older =>
          have emptyResults : c.frame.results.isEmpty = true := by
            by_cases h : c.frame.results.isEmpty = true
            · exact h
            · simp [perform,todo,h] at actual
          have returned : returnValues c [] = .ok (.next d) := by
            simpa only [perform,todo,emptyResults,ite_true,callers,List.isEmpty_cons,Bool.false_eq_true,ite_false] using actual
          simpa only [perform,activationSuffix,h,ite_false,callers,List.map_cons,List.isEmpty_cons,
            todo,emptyResults,ite_true,Bool.false_eq_true] using returnValues_suffix (frame := frame) (suffix := suffix) returned
    | cons task rest =>
      cases task with
      | stmt stmt =>
        have executed : performStmt p {c with todo := rest} stmt = .ok (.next d) := by simpa only [perform,todo] using actual
        have transported := performStmt_suffix (c := {c with todo := rest}) (suffix := suffix) old bound executed
        by_cases h : c.frame = frame <;> simpa [perform,activationSuffix,h,todo] using transported
      | _ =>
        all_goals by_cases h : c.frame = frame
        all_goals simp only [perform,activationSuffix,h,ite_true,ite_false,todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
        all_goals repeat' (split at actual <;> (try simp_all [activationSuffix,Bind.bind,Except.bind,Pure.pure,Except.pure]))
        all_goals cases actual
        all_goals simp_all [activationSuffix,callerSuffix,Functor.map,Except.map]
  simp only [step,transported]

theorem steps_suffix (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (nonvoid : frame.results ≠ []) (path : Steps p n c d) :
    Steps p n (activationSuffix frame suffix c) (activationSuffix frame suffix d) := by
  induction path with
  | refl => exact .refl _
  | cons first rest ih =>
    exact .cons (step_suffix old bound nonvoid first)
      (ih (Nat.le_trans bound (step_nextCell_mono first)))

#print axioms steps_suffix
end S4Shape.Callee.ScanCoverage
