import S4Shape.Callee.LiteWireTailSetup
import S4Shape.Callee.LiteWireRoot
import S4Shape.V2.ScanMemory.ScopedFrames

-- @ref LLP 0002.003#118-s4-the-route — remove the root's artificial local continuation without changing its actual execution.
namespace S4Shape.Callee.LiteWire
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384
set_option linter.unusedSimpArgs false
set_option backward.isDefEq.respectTransparency false

theorem loopExit_append_stmt (mode : Bool) (rest : List Task) (body : Stmt) :
    loopExit mode (rest ++ [.stmt body]) = (loopExit mode rest).map (· ++ [.stmt body]) := by
  induction rest with
  | nil => rfl
  | cons task rest ih =>
    cases task <;> try exact ih
    case loopNext prep cond ann loopBody rank =>
      cases mode <;> rfl

theorem performStmt_extendOuter_total (stmt : Stmt) :
    performStmt p (extendOuter [.stmt body] c) stmt =
      (performStmt p c stmt).map (extendTransition [.stmt body]) := by
  cases stmt with
  | call dst name args site =>
    simp only [performStmt,prepareCall_extendOuter_total]
    cases actual : prepareCall p c dst name args <;> rfl
  | ret es =>
    simp only [performStmt,extendOuter_frame,extendOuter_state,
      returnValues_extendOuter_total,except_map_bind]
  | _ =>
    all_goals cases callers : c.callers <;>
      simp only [performStmt,extendOuter,callers,List.isEmpty_nil,List.isEmpty_cons,
        Bool.false_eq_true,ite_true,ite_false,loopExit_append_stmt]
    all_goals simp only [except_map_bind,except_bind_map,except_map_pure,except_map_error,
      except_map_ite,except_map_option,extendTransition,extendOuter,extendOuterCallers,callers,List.isEmpty_nil,List.isEmpty_cons,
      Bool.false_eq_true,ite_false,ite_true]
    all_goals rfl

theorem perform_extendOuter_total (nonempty : c.todo ≠ [] ∨ c.callers ≠ []) :
    perform p (extendOuter [.stmt body] c) = (perform p c).map (extendTransition [.stmt body]) := by
  cases todo : c.todo with
  | nil =>
    have callers : c.callers ≠ [] := nonempty.resolve_left (by simp [todo])
    cases scope : c.callers with
    | nil => contradiction
    | cons caller older =>
      simp only [perform,extendOuter,scope,todo,List.isEmpty_cons,Bool.false_eq_true,ite_false]
      cases void : c.frame.results.isEmpty with
      | false => simp only [void,Bool.false_eq_true,ite_false]; rfl
      | true =>
        simp only [void,ite_true,extendOuterCallers,List.isEmpty_cons,Bool.false_eq_true,ite_false]
        simpa only [extendOuter,extendOuterCallers,scope,todo,List.isEmpty_cons,Bool.false_eq_true,ite_false]
          using (returnValues_extendOuter_total (c := c) (values := []) (tail := [.stmt body]))
  | cons task rest =>
    cases task with
    | stmt stmt =>
      have equal := performStmt_extendOuter_total (p := p) (c := {c with todo := rest}) (body := body) stmt
      cases callers : c.callers <;>
        simpa only [perform,extendOuter,callers,todo,List.isEmpty_nil,List.isEmpty_cons,
          Bool.false_eq_true,ite_false,ite_true,List.cons_append] using equal
    | _ =>
      all_goals cases callers : c.callers <;>
        simp only [perform,extendOuter,callers,todo,List.isEmpty_nil,List.isEmpty_cons,
          Bool.false_eq_true,ite_false,ite_true,List.cons_append]
      all_goals simp only [except_map_bind,except_bind_map,except_map_pure,except_map_error,
        except_map_ite,except_map_option,extendTransition,extendOuter,extendOuterCallers,callers,List.isEmpty_nil,List.isEmpty_cons,
        Bool.false_eq_true,ite_false,ite_true]
      all_goals repeat' (first | rfl | (apply except_bind_congr; intro value) |
        (split <;> try simp_all only [except_map_bind,except_bind_map,except_map_pure,except_map_error,
          except_map_ite,extendTransition,extendOuter,extendOuterCallers,callers,List.isEmpty_nil,List.isEmpty_cons,
          Bool.false_eq_true,ite_false,ite_true]))

theorem step_extendOuter_total (nonempty : c.todo ≠ [] ∨ c.callers ≠ []) :
    step p (extendOuter [.stmt body] c) = extendTransition [.stmt body] (step p c) := by
  simp only [step,perform_extendOuter_total nonempty]
  cases actual : perform p c <;> rfl

theorem strip_root_prefix
    (path : Steps p n (extendOuter [.stmt body] c) t)
    (origin : ∀ count middle, Steps p count (extendOuter [.stmt body] c) middle →
      middle.callers = [] → middle.todo ≠ [.stmt body])
    (safe : AccessSafe p a n (extendOuter [.stmt body] c)) :
    ∃ u, Steps p n c u ∧ AccessSafe p a n c ∧ extendOuter [.stmt body] u = t := by
  induction n generalizing c with
  | zero => cases path; exact ⟨c,.refl _,True.intro,rfl⟩
  | succ n ih =>
    cases path with
    | @cons _ middle _ _ first rest =>
      have nonempty : c.todo ≠ [] ∨ c.callers ≠ [] := by
        by_cases callers : c.callers = []
        · left
          intro todo
          have impossible := origin 0 _ (.refl _) (by simp [extendOuter,extendOuterCallers,callers])
          exact impossible (by simp [extendOuter,callers,todo])
        · exact Or.inr callers
      have equality := (step_extendOuter_total (p := p) (body := body) nonempty).symm.trans first
      cases actual : step p c with
      | halt outcome final => rw [actual] at equality; cases equality
      | next next =>
        rw [actual] at equality
        have equal : extendOuter [.stmt body] next = middle := Transition.next.inj equality
        subst middle
        simp only [AccessSafe,first] at safe
        obtain ⟨u,path,safety,finalEq⟩ := ih rest
          (fun count middle path callers => origin (count+1) middle (.cons first path) callers) safe.2
        exact ⟨u,.cons actual path,by simp only [AccessSafe,actual]; exact ⟨safe.1,safety⟩,finalEq⟩

end S4Shape.Callee.LiteWire
