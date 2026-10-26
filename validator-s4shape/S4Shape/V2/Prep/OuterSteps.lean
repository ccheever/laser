import S4Shape.V2.Prep.OuterSuffix
import S4Shape.Callee.ControlSteps
import S4Shape.Callee.ControlNext

-- @ref LLP 0002.003#118-s4-the-route — replay real source steps after appending an outer continuation, preserving their complete states.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open Hoare.Symbolic (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false

 theorem performStmt_outerSuffix (actual : performStmt p c stmt = .ok (.next d)) :
    performStmt p (outerSuffix suffix c) stmt = .ok (.next (outerSuffix suffix d)) := by
  cases stmt with
  | call dst name args site =>
    obtain ⟨entered,prepared,done⟩ := bind_ok.mp actual
    cases done
    simp only [performStmt,prepareCall_outerSuffix prepared,Bind.bind,Except.bind,Pure.pure,Except.pure]
  | ret es =>
    obtain ⟨values,evaluated,returned⟩ := bind_ok.mp actual
    simp only [performStmt,outerSuffix,evaluated,Bind.bind,Except.bind]
    exact returnValues_outerSuffix returned
  | breakLoop | continueLoop =>
    all_goals obtain ⟨tasks,exited,done⟩ := bind_ok.mp actual
    all_goals cases done
    all_goals cases callers : c.callers <;> simp [performStmt,outerSuffix,callers,exited,loopExit_append exited suffix,Functor.map,Except.map]
  | _ =>
    all_goals cases callers : c.callers
    all_goals simp only [performStmt,outerSuffix,callers,List.isEmpty_nil,List.isEmpty_cons,ite_true,ite_false,
      Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
    all_goals repeat' (split at actual <;> (try simp_all [outerSuffix,outerCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]))
    all_goals cases actual
    all_goals simp_all [outerSuffix,outerCallers,Functor.map,Except.map]

 theorem perform_outerSuffix (actual : perform p c = .ok (.next d)) :
    perform p (outerSuffix suffix c) = .ok (.next (outerSuffix suffix d)) := by
  cases todo : c.todo with
  | nil =>
    cases callers : c.callers with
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
      have transported := returnValues_outerSuffix (suffix := suffix) returned
      simpa only [perform,outerSuffix,callers,outerCallers_cons,List.isEmpty_cons,ite_false,todo,
        emptyResults,ite_true,Bool.false_eq_true] using transported
  | cons task rest =>
    cases task with
    | stmt stmt =>
      have executed : performStmt p {c with todo := rest} stmt = .ok (.next d) := by simpa only [perform,todo] using actual
      have transported := performStmt_outerSuffix (suffix := suffix) executed
      cases callers : c.callers <;> simpa [perform,outerSuffix,callers,todo] using transported
    | _ =>
      all_goals cases callers : c.callers
      all_goals simp only [perform,outerSuffix,callers,List.isEmpty_nil,List.isEmpty_cons,ite_true,ite_false,
        todo,List.cons_append,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual ⊢
      all_goals repeat' (split at actual <;> (try simp_all [outerSuffix,outerCallers,Bind.bind,Except.bind,Pure.pure,Except.pure]))
      all_goals cases actual
      all_goals simp_all [outerSuffix,outerCallers,Functor.map,Except.map]

 theorem step_outerSuffix (next : step p c = .next d) :
    step p (outerSuffix suffix c) = .next (outerSuffix suffix d) := by
  have actual := perform_outerSuffix (suffix := suffix) (perform_of_next next)
  simp only [step,actual]

 theorem steps_outerSuffix (path : Steps p n c d) :
    Steps p n (outerSuffix suffix c) (outerSuffix suffix d) := by
  induction path with
  | refl => exact .refl _
  | cons first later ih => exact .cons (step_outerSuffix first) ih

 theorem safe_outerSuffix (path : Steps p n c d) (bound : n ≤ fuel)
    (safe : AccessSafe p a fuel c) : AccessSafe p a n (outerSuffix suffix c) := by
  induction path generalizing fuel with
  | refl => trivial
  | cons first later ih =>
    cases fuel with
    | zero => omega
    | succ fuel =>
      simp only [AccessSafe,first] at safe
      rw [AccessSafe,step_outerSuffix first]
      exact ⟨safe.1,ih (by omega) safe.2⟩

end S4Shape.Callee
