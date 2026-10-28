import S6.LexSpans.IRContinuation

/-!
[inferred] Root continuation extension commutes with actual call ingress and
nested returns. No input, frame binding, memory or annotation changes.
-- @ref LLP 0002.003.001#8-the-s6-pilot — ordinary call/return composition at a captured root.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.ScanLine
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
variable {c t : Config}

theorem prepare_call_todo
    (checks : c.callers.any (·.frame.function == name) = callers.any (·.frame.function == name)) :
    prepareCall p {c with todo,callers} destinations name args =
      (prepareCall p c destinations name args).map
        (fun callee => {callee with callers := ⟨c.frame,todo,destinations⟩::callers}) := by
  simp only [prepareCall,←checks,except_map_bind,except_map_pure,except_map_error,
    apply_ite,Pure.pure,Except.pure]
  first | rfl | (split <;> rfl)

theorem call_appendRoot (pending : c.todo = .stmt (.call dst name args site)::rest)
    (prepared : prepareCall p {c with todo := rest} dst name args = .ok t) :
    step p (appendRoot extra c) = .next (appendRoot extra t) := by
  have tScope : t.callers = ⟨c.frame,rest,dst⟩::c.callers := by
    obtain ⟨fn,frame,state,arguments,_,_,_,same⟩ :=
      Lower.FragmentV1.Simulation.Frames.prepareCall_effect p _ t dst name args prepared
    exact congrArg Config.callers same
  cases scope : c.callers with
  | nil =>
    have prepared' : prepareCall p {c with todo := rest++extra} dst name args =
        .ok {t with callers := [⟨c.frame,rest++extra,dst⟩]} := by
      have transport := prepare_call_todo (p := p) (c := {c with todo := rest})
        (todo := rest++extra) (callers := []) (destinations := dst) (name := name) (args := args) (by simp [scope])
      rw [prepared] at transport
      simpa only [scope,Except.map] using transport
    have next := step_call p {c with todo := rest++extra} _ dst name args site prepared'
    simpa only [appendRoot,scope,tScope,appendLast,pending,List.cons_append] using next
  | cons first older =>
    have checks : c.callers.any (·.frame.function == name) =
        (appendLast extra c.callers).any (·.frame.function == name) := appendLast_functions.symm
    have transported := call_step_callers (p := p) (callers := appendLast extra c.callers) pending prepared checks
    simpa only [appendRoot,scope,tScope,appendLast_cons (by simp : first::older ≠ [])] using transported

theorem return_appendRoot (returned : returnValues c values = .ok (.next t)) :
    returnValues (appendRoot extra c) values = .ok (.next (appendRoot extra t)) := by
  obtain ⟨caller,older,scope,arity,typed,assigned,frame,todo,callers⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next c t values returned
  have invalid : (values.length != c.frame.results.length ||
      !(c.frame.results.zip values).all (fun (ty,v) => ty.accepts v)) = false := by simp [arity,typed]
  have state : t.state = (match assignValues caller.frame c.state caller.destinations values with
    | .ok state => state | .error _ => c.state) := by rw [assigned]
  cases older with
  | nil =>
    simp only [appendRoot,scope,appendLast,returnValues,invalid,Bool.false_eq_true,↓reduceIte,
      assigned,Bind.bind,Except.bind,Pure.pure,Except.pure,callers]
    cases t
    simp_all only [Config.mk.injEq]
  | cons next rest =>
    simp only [appendRoot,scope,appendLast,returnValues,invalid,Bool.false_eq_true,↓reduceIte,
      assigned,Bind.bind,Except.bind,Pure.pure,Except.pure,callers]
    cases t
    simp_all only [Config.mk.injEq]

theorem return_step_appendRoot (pending : c.todo = .stmt (.ret es)::rest)
    (evaluated : evalList c.frame c.state es = .ok values)
    (returned : returnValues {c with todo := rest} values = .ok (.next t)) :
    step p (appendRoot extra c) = .next (appendRoot extra t) := by
  obtain ⟨caller,older,scope,_,_,_,_,_,_⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next _ t values returned
  have scope : c.callers = caller::older := scope
  have next := step_return p (appendRoot extra {c with todo := rest}) es values
    (.next (appendRoot extra t)) (by simpa only [appendRoot,scope] using evaluated) (return_appendRoot returned)
  simpa only [appendRoot,scope,←pending] using next

theorem implicit_appendRoot (empty : c.todo = []) (void : c.frame.results = [])
    (returned : returnValues c [] = .ok (.next t)) :
    step p (appendRoot extra c) = .next (appendRoot extra t) := by
  obtain ⟨caller,older,scope,_,_,_,_,_,_⟩ :=
    Lower.FragmentV1.Simulation.Frames.returnValues_next c t [] returned
  have next := return_appendRoot (extra := extra) returned
  have nonempty : (appendLast extra (caller::older)).isEmpty = false := by cases older <;> rfl
  simp only [appendRoot,scope,empty] at next ⊢
  simp only [step,perform,empty,void,List.isEmpty_nil,nonempty,Bool.false_eq_true,↓reduceIte,next]

#print axioms call_appendRoot
#print axioms return_appendRoot
end S6.LexSpans
