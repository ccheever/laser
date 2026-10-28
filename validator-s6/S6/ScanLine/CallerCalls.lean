import S6.ScanLine.CallerTransport
import Validator.Lower.FragmentV1.Simulation.Frames.Setup

/-!
[inferred] Caller replacement commutes with call ingress and nested returns.
-- @ref LLP 0002.003.001#8-the-s6-pilot — preserve real call/return transfers in the local adapter.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c t : Config}

theorem prepare_call_callers
    (checks : c.callers.any (·.frame.function == name) = callers.any (·.frame.function == name)) :
    prepareCall p {c with callers := callers} destinations name args =
      (prepareCall p c destinations name args).map
        (fun callee => {callee with callers := ⟨c.frame,c.todo,destinations⟩::callers}) := by
  simp only [prepareCall,←checks,except_map_bind,except_map_pure,except_map_error,
    apply_ite,Pure.pure,Except.pure]
  first | rfl | (split <;> rfl)

theorem return_values_callers (scope : c.callers = caller::older)
    (returned : returnValues c values = .ok (.next t)) :
    returnValues {c with callers := caller::callers} values = .ok (.next {t with callers := callers}) := by
  obtain ⟨first,tail,stack,arity,typed,assigned,frame,todo,_⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next c t values returned
  have same := List.cons.inj (stack.symm.trans scope)
  obtain ⟨rfl,rfl⟩ := same
  have invalid : (values.length != c.frame.results.length ||
      !(c.frame.results.zip values).all (fun (ty,v) => ty.accepts v)) = false := by simp [arity,typed]
  simp only [returnValues,invalid,Bool.false_eq_true,↓reduceIte,assigned,
    Bind.bind,Except.bind,Pure.pure,Except.pure]
  simp only [frame,todo]

theorem stopped_callers_checks :
    (above ++ stoppedCallers base).any (·.frame.function == name) =
      (above ++ base).any (·.frame.function == name) := by
  simp [stoppedCallers,stoppedCaller,List.any_append,List.any_map,Function.comp_def]

theorem call_step_callers (pending : c.todo = .stmt (.call dst name args site)::rest)
    (prepared : prepareCall p {c with todo := rest} dst name args = .ok t)
    (checks : c.callers.any (·.frame.function == name) = callers.any (·.frame.function == name)) :
    step p {c with callers := callers} = .next {t with callers := ⟨c.frame,rest,dst⟩::callers} := by
  have prepared' : prepareCall p {c with todo := rest,callers := callers} dst name args =
      .ok {t with callers := ⟨c.frame,rest,dst⟩::callers} := by
    rw [prepare_call_callers (c := {c with todo := rest}) checks,prepared]
    rfl
  have next := step_call p {c with todo := rest,callers := callers} _ dst name args site prepared'
  simpa only [←pending] using next

theorem return_step_callers (pending : c.todo = .stmt (.ret es)::rest)
    (evaluated : evalList c.frame c.state es = .ok values)
    (scope : c.callers = caller::older)
    (returned : returnValues {c with todo := rest} values = .ok (.next t)) :
    step p {c with callers := caller::callers} = .next {t with callers := callers} := by
  have returned' : returnValues {c with todo := rest,callers := caller::callers} values =
      .ok (.next {t with callers := callers}) := return_values_callers (c := {c with todo := rest}) scope returned
  have next := step_return p {c with todo := rest,callers := caller::callers} es values
    (.next {t with callers := callers}) evaluated returned'
  simpa only [←pending] using next

theorem implicit_step_callers (empty : c.todo = []) (void : c.frame.results = [])
    (scope : c.callers = caller::older)
    (returned : returnValues c [] = .ok (.next t)) :
    step p {c with callers := caller::callers} = .next {t with callers := callers} := by
  have returned' := return_values_callers (callers := callers) scope returned
  simp only [empty] at returned'
  simpa only [step,perform,empty,void,List.isEmpty_nil,List.isEmpty_cons,Bool.false_eq_true,
    ↓reduceIte,returned']

end S6.ScanLine
