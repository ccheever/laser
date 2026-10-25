import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[inferred] Source inversions for the simulation boundary. An observable halt
must be an explicit return from the root, so its final memory and ghost
initialization are exactly those related before the return expressions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — classify the actual source terminal transition.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1

set_option maxHeartbeats 1000000

theorem returnValues_returned (c final : Config) (values returned : List Value)
    (h : returnValues c values = .ok (.halt (.returned returned) final)) :
    c.callers = [] ∧ returned = values ∧ final = c := by
  cases hc : c.callers with
  | nil =>
    simp only [returnValues, hc, bind, Except.bind, pure, Except.pure] at h
    split at h <;> simp_all
  | cons caller rest =>
    simp only [returnValues, hc, bind, Except.bind, pure, Except.pure] at h
    repeat' (split at h <;> simp_all)

theorem performStmt_returned (p : Program) (c final : Config) (stmt : Stmt)
    (values : List Value)
    (h : performStmt p c stmt = .ok (.halt (.returned values) final)) :
    ∃ es, stmt = .ret es ∧ evalList c.frame c.state es = .ok values ∧
      c.callers = [] ∧ final = c := by
  cases stmt with
  | ret es =>
    cases he : evalList c.frame c.state es with
    | error e => simp [performStmt, he, bind, Except.bind] at h
    | ok vs =>
      simp only [performStmt, he, bind, Except.bind] at h
      obtain ⟨hc, rfl, rfl⟩ := returnValues_returned c final vs values h
      exact ⟨es, rfl, he, hc, rfl⟩
  | _ =>
    simp only [performStmt, bind, Except.bind, pure, Except.pure] at h
    try { simp_all [bind, Except.bind, pure, Except.pure, checkFailure] }
    repeat' (split at h <;> simp_all [bind, Except.bind, pure, Except.pure, checkFailure])

theorem step_returned (p : Program) (c final : Config) (values : List Value)
    (h : Showcase.FragmentV1.step p c = .halt (.returned values) final) :
    ∃ es rest, c.todo = .stmt (.ret es) :: rest ∧
      evalList c.frame c.state es = .ok values ∧ c.callers = [] ∧
      final = { c with todo := rest } := by
  unfold Showcase.FragmentV1.step at h
  cases hp : perform p c with
  | error e => simp [hp] at h
  | ok transition =>
    have ht : transition = .halt (.returned values) final := by simpa [hp] using h
    subst transition
    cases hc : c.todo with
    | nil =>
      cases hcall : c.callers <;>
        simp only [perform, hc, hcall, returnValues, bind, Except.bind, pure, Except.pure] at hp
      all_goals repeat' (split at hp <;> try { simp_all [bind, Except.bind, pure, Except.pure] })
    | cons task rest =>
      cases task with
      | stmt stmt =>
        have hs : performStmt p { c with todo := rest } stmt =
            .ok (.halt (.returned values) final) := by simpa [perform, hc] using hp
        obtain ⟨es, rfl, hv, hcall, hf⟩ := performStmt_returned p _ final stmt values hs
        exact ⟨es, rest, rfl, hv, hcall, hf⟩
      | _ =>
        simp only [perform, hc, bind, Except.bind, pure, Except.pure] at hp
        try { simp_all [bind, Except.bind, pure, Except.pure, checkFailure] }
        repeat' (split at hp <;> try { simp_all [bind, Except.bind, pure, Except.pure] })

#print axioms returnValues_returned
#print axioms performStmt_returned
#print axioms step_returned

end Validator.Lower.FragmentV1.Simulation.Boundary
