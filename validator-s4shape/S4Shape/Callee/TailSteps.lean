import S4Shape.Callee.TailExtension

-- @ref LLP 0002.003#118-s4-the-route — transport finite successful prefixes when only the root continuation is extended.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem ordinary_extendOuter (transfer : ¬ FrameTransfer c) (next : step p c = .next t) :
    step p (extendOuter tail c) = .next (extendOuter tail t) := by
  have actual := perform_of_next next
  cases todo : c.todo with
  | nil => exact False.elim (transfer (by simp [FrameTransfer,todo]))
  | cons task rest =>
    cases task with
    | stmt stmt =>
      cases stmt <;> simp only [FrameTransfer,todo] at transfer
      all_goals try contradiction
      case breakLoop =>
        simp only [perform,performStmt,todo] at actual
        obtain ⟨after_,exited,actual⟩ := bind_ok.mp actual
        cases actual
        cases callers : c.callers <;>
          simp only [step,perform,performStmt,extendOuter,todo,callers,List.isEmpty_cons,List.isEmpty_nil,
            List.cons_append,Bool.false_eq_true,Bool.true_eq,ite_true,ite_false,exited,loopExit_append exited tail,
            Bind.bind,Except.bind,Pure.pure,Except.pure]
      case continueLoop =>
        simp only [perform,performStmt,todo] at actual
        obtain ⟨after_,exited,actual⟩ := bind_ok.mp actual
        cases actual
        cases callers : c.callers <;>
          simp only [step,perform,performStmt,extendOuter,todo,callers,List.isEmpty_cons,List.isEmpty_nil,
            List.cons_append,Bool.false_eq_true,Bool.true_eq,ite_true,ite_false,exited,loopExit_append exited tail,
            Bind.bind,Except.bind,Pure.pure,Except.pure]
      all_goals simp only [perform,performStmt,todo,Frame.write,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' (first | split at actual | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,
        Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual)
      all_goals try contradiction
      all_goals cases actual
      all_goals cases callers : c.callers <;>
        simp only [*,step,perform,performStmt,extendOuter,todo,callers,List.isEmpty_cons,List.isEmpty_nil,
          List.cons_append,List.append_assoc,Frame.write,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true]
    | branch condition yes no | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopBreak ann | loopNext prep condition ann body rank =>
      all_goals simp only [perform,todo,Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
      all_goals repeat' (first | split at actual | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,
        Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true] at actual)
      all_goals try contradiction
      all_goals cases actual
      all_goals cases callers : c.callers <;>
        simp only [*,step,perform,extendOuter,todo,callers,List.isEmpty_cons,List.isEmpty_nil,
          List.cons_append,List.append_assoc,Bind.bind,Except.bind,Pure.pure,Except.pure,
          Bool.not_true,Bool.not_false,Bool.false_eq_true,Bool.true_eq,ite_false,ite_true]

theorem step_extendOuter (next : step p c = .next t) :
    step p (extendOuter tail c) = .next (extendOuter tail t) := by
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c t transfer next with
    | call dst name args site rest todo prepared =>
      have extended := prepareCall_extendOuter (tail := tail) prepared
      have first := step_call p (extendOuter tail {c with todo := rest}) _ dst name args site extended
      have shape :
          {extendOuter tail {c with todo := rest} with
            todo := .stmt (.call dst name args site) :: (extendOuter tail {c with todo := rest}).todo} =
            extendOuter tail c := by
        cases callers : c.callers <;> simp [extendOuter,callers,todo]
      exact shape ▸ first
    | returned es values rest todo evaluated returned =>
      have extended := returnValues_extendOuter (tail := tail) returned
      have first := step_return p (extendOuter tail {c with todo := rest}) es values _ evaluated extended
      have shape :
          {extendOuter tail {c with todo := rest} with
            todo := .stmt (.ret es) :: (extendOuter tail {c with todo := rest}).todo} =
            extendOuter tail c := by
        cases callers : c.callers <;> simp [extendOuter,callers,todo]
      exact shape ▸ first
    | implicit todo void returned =>
      obtain ⟨caller,older,callers,_,_,_,_,_,_⟩ := Frames.returnValues_next c t [] returned
      have extended := returnValues_extendOuter (tail := tail) returned
      have performed : perform p (extendOuter tail c) = .ok (.next (extendOuter tail t)) := by
        simpa only [perform,extendOuter,callers,todo,void,List.isEmpty_cons,List.isEmpty_nil,
          Bool.false_eq_true,Bool.true_eq,ite_false,ite_true,extendOuterCallers] using extended
      simp only [step,performed]

  · exact ordinary_extendOuter transfer next

theorem steps_extendOuter (path : Steps p n c t) :
    Steps p n (extendOuter tail c) (extendOuter tail t) := by
  induction path with
  | refl => exact .refl _
  | cons first rest ih => exact .cons (step_extendOuter first) ih

theorem accessSafe_extendOuter_prefix (path : Steps p n c t) (bound : n ≤ fuel)
    (safe : AccessSafe p a fuel c) : AccessSafe p a n (extendOuter tail c) := by
  induction path generalizing fuel with
  | refl => trivial
  | cons first rest ih =>
    cases fuel with
    | zero => omega
    | succ fuel =>
      simp only [AccessSafe,first] at safe
      simp only [AccessSafe,step_extendOuter first]
      exact ⟨safe.1,ih (by omega) safe.2⟩

#print axioms ordinary_extendOuter
#print axioms step_extendOuter
#print axioms steps_extendOuter
#print axioms accessSafe_extendOuter_prefix
end S4Shape.Callee
