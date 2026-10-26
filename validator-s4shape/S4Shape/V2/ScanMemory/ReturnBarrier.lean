import S4Shape.V2.ScanMemory.ControlSteps

-- @ref LLP 0002.003#118-s4-the-route — identify scope-local returned endpoints using saved continuations and checked rank decreases.
namespace S4Shape.V2.ScanMemory.ControlOrder
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem steps_decrease (path : Steps p n c t) : t = c ∨ StackLT (stack t) (stack c) := by
  induction path with
  | refl _ => exact Or.inl rfl
  | cons next path ih =>
    rcases ih with rfl | less
    · exact Or.inr (step_decreases next)
    · exact Or.inr (stack_trans less (step_decreases next))

/-- Once this saved caller is resumed, its exact continuation cannot appear
again below an active frame: doing so would increase the continuation order. -/
theorem return_barrier (pending : c.todo = .stmt (.ret es) :: rest)
    (next : step p c = .next middle) (path : Steps p n middle t)
    (scope : t.callers = c.callers) : False := by
  have transfer : FrameTransfer c := by simp [FrameTransfer,pending]
  cases Frames.sourceTransfer p c middle transfer next with
  | call dst name args site tail tasks prepared => rw [pending] at tasks; cases tasks
  | implicit tasks void returned => rw [pending] at tasks; cases tasks
  | returned exprs values tail tasks evaluated returned =>
    obtain ⟨caller,older,callers,shape⟩ := returned_prefix returned
    have increases : StackLT (stack middle) (stack t) := by
      rw [shape,stack,scope]
      change c.callers = caller :: older at callers
      rw [callers]
      simp only [List.reverse_cons,List.map_append,List.map_cons,List.map_nil,List.append_assoc]
      exact lex_prefix _ (.cons .nil)
    rcases steps_decrease path with equal | less
    · rw [equal] at increases
      exact stack_irrefl _ increases
    · exact stack_irrefl _ (stack_trans increases less)

theorem cancel_prefix (first : Steps p k c middle) (path : Steps p n c t)
    (bound : k ≤ n) : Steps p (n-k) middle t := by
  induction first generalizing n with
  | refl c => simpa using path
  | @cons c next k middle first rest ih =>
    cases path with
    | refl => omega
    | @cons c next' n t first' tail =>
      have equal : next' = next := Transition.next.inj (first'.symm.trans first)
      subst next'
      simpa using ih tail (by omega)

theorem returned_suffix_eq (path : Steps p n c t)
    (pending : c.todo = .stmt (.ret es) :: rest) (scope : t.callers = c.callers) : c = t := by
  cases path with
  | refl => rfl
  | cons next path => exact False.elim (return_barrier pending next path scope)

theorem pending_return_unique (first : Steps p n c t) (second : Steps p k c u)
    (pendingT : t.todo = .stmt (.ret es) :: rest)
    (pendingU : u.todo = .stmt (.ret exprs) :: tail)
    (scope : u.callers = t.callers) : t = u := by
  by_cases bound : n ≤ k
  · exact returned_suffix_eq (cancel_prefix first second bound) pendingT scope
  · exact (returned_suffix_eq (cancel_prefix second first (by omega)) pendingU scope.symm).symm

/-- This applies to the existing Segment definition, including arbitrary
caller stacks and either finite budget. No first-return assumption is added. -/
theorem returned_segment_unique (first : Segment p stmt c .returned vs t n)
    (second : Segment p stmt c .returned ws u k) : t = u := by
  cases first with
  | returned path pending scope values =>
    cases second with
    | returned path' pending' scope' values' =>
      exact pending_return_unique path path' pending pending' (scope'.trans scope.symm)

theorem returned_segment_values (first : Segment p stmt c .returned vs t n)
    (second : Segment p stmt c .returned ws u k) : vs = ws := by
  have equal := returned_segment_unique first second
  subst u
  cases first with
  | returned path pending scope values =>
    cases second with
    | returned path' pending' scope' values' =>
      have expressions := (List.cons.inj (pending.symm.trans pending')).1
      cases expressions
      exact Except.ok.inj (values.symm.trans values')

/-- A whole substituted call returning to the enclosing scope fits inside
that scope's frozen return prefix. The endpoint need not be a global halt. -/
theorem prefix_bound_of_return (path : Steps p n c boundary)
    (pending : boundary.todo = .stmt (.ret es) :: rest)
    (prefix_ : Steps p k c resumed) (scope : resumed.callers = boundary.callers) : k ≤ n := by
  by_cases larger : k ≤ n
  · exact larger
  · apply False.elim
    have suffix_ := cancel_prefix path prefix_ (by omega)
    have equal := returned_suffix_eq suffix_ pending scope
    have less : StackLT (stack resumed) (stack boundary) := by
      have positive : 0 < k-n := by omega
      generalize count : k-n = remaining at suffix_ positive
      cases suffix_ with
      | refl => omega
      | cons next tail =>
        rcases steps_decrease tail with rfl | less
        · exact step_decreases next
        · exact stack_trans less (step_decreases next)
    rw [equal] at less
    exact stack_irrefl _ less

#print axioms returned_segment_unique
#print axioms prefix_bound_of_return
end S4Shape.V2.ScanMemory.ControlOrder
