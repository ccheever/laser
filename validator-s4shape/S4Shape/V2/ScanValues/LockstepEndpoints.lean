import S4Shape.V2.FunctionSplit

-- @ref LLP 0002.003#118-s4-the-route — identify the given segment endpoints separately from constructing a lockstep execution.
namespace S4Shape.V2.ScanValues.Lockstep
open Validator Showcase.FragmentV1 Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

/-- Deterministic finite paths have the same endpoint if both endpoints halt.
The interpreter fuel and the two path lengths may differ. -/
theorem halted_endpoints (left : Steps p n c t) (right : Steps p m c u)
    (stopLeft : ∃ out final, step p t = .halt out final)
    (stopRight : ∃ out final, step p u = .halt out final) : t = u := by
  induction left generalizing m u with
  | refl c =>
    cases right with
    | refl => rfl
    | cons next rest =>
      obtain ⟨out,final,halt⟩ := stopLeft
      rw [halt] at next
      contradiction
  | cons next rest ih =>
    cases right with
    | refl =>
      obtain ⟨out,final,halt⟩ := stopRight
      rw [halt] at next
      contradiction
    | cons next' rest' =>
      have equal := Transition.next.inj (next.symm.trans next')
      cases equal
      exact ih rest' stopLeft stopRight

/-- A pending return in an empty caller scope always halts, including a
malformed result. No result-typing premise is needed to identify the boundary. -/
theorem returned_halts (segment : Segment p stmt c .returned values t n)
    (callers : c.callers = []) : ∃ out final, step p t = .halt out final := by
  cases segment with
  | returned path pending scope evaluated =>
    have empty : t.callers = [] := scope.trans callers
    by_cases bad : (values.length != t.frame.results.length ||
        !(t.frame.results.zip values).all (fun (ty,v) => ty.accepts v)) = true
    · refine ⟨.malformed "return type/arity",t,?_⟩
      simp [step,perform,pending,performStmt,evaluated,returnValues,empty,bad,
        Bind.bind,Except.bind,Pure.pure,Except.pure]
      rfl
    · refine ⟨.returned values,{t with todo := t.todo.tail},?_⟩
      simp [step,perform,pending,performStmt,evaluated,returnValues,empty,bad,
        Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem returned_values_unique
    (left : Segment p stmt c .returned values t n)
    (right : Segment p stmt c .returned other t m) : values = other := by
  cases left with
  | returned path pending scope evaluated =>
    cases right with
    | returned path' pending' scope' evaluated' =>
      have equal := List.cons.inj (pending.symm.trans pending')
      cases equal.1
      exact Except.ok.inj (evaluated.symm.trans evaluated')

/-- The only endpoint property needed by scalar replay. The frame conditions
come from the existing effects and rule out comparing a fresh later invocation.
For nonempty caller stacks this remains a separate, same-program scope lemma. -/
def ReturnUnique (p : Program) (body : Stmt) (c : Config) : Prop :=
  ∀ values other t u n m,
    Segment p body c .returned values t n → Segment p body c .returned other u m →
    t.frame = c.frame → u.frame = c.frame → t = u

theorem return_unique_empty (callers : c.callers = []) : ReturnUnique p body c := by
  intro values other t u n m left right _ _
  exact halted_endpoints left.path right.path (returned_halts left callers) (returned_halts right callers)

#print axioms halted_endpoints
#print axioms returned_halts
#print axioms returned_values_unique
#print axioms return_unique_empty
end S4Shape.V2.ScanValues.Lockstep
