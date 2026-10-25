import Validator.Lower.FragmentV1.Simulation.Contracts

/-!
[inferred] Source inversion for the non-frame part of the finite-step proof.
The interpreter can change cells and memory here, but cannot allocate cells,
replace a frame, or change the suspended caller stack.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the exact small-transition boundary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1

set_option backward.isDefEq.respectTransparency false

theorem bind_ok {α β ε : Type} (action : Except ε α)
    (next : α → Except ε β) (value : β) :
    (action >>= next) = .ok value ↔ ∃ intermediate,
      action = .ok intermediate ∧ next intermediate = .ok value := by
  cases action <;> simp [bind, Except.bind]

private theorem perform_ok {p : Program} {ir next : Config}
    (h : step p ir = .next next) : perform p ir = .ok (.next next) := by
  unfold step at h
  cases hp : perform p ir <;> simp_all

theorem write_nextCell {frame : Frame} {state next : State} {name : Name} {value : Value}
    (h : frame.write state name value = .ok next) : next.nextCell = state.nextCell := by
  cases hb : frame.binding name with
  | error e => simp [Frame.write, hb, bind, Except.bind] at h
  | ok binding =>
    simp only [Frame.write, hb, bind, Except.bind] at h
    split at h
    · cases h
      rfl
    · contradiction

theorem write_effect {frame : Frame} {state next : State} {name : Name} {value : Value}
    (h : frame.write state name value = .ok next) :
    ∃ binding, frame.binding name = .ok binding ∧ binding.decl.ty.accepts value = true ∧
      next = state.setCell binding.cell value := by
  cases hb : frame.binding name with
  | error e => simp [Frame.write, hb, bind, Except.bind] at h
  | ok binding =>
    simp only [Frame.write, hb, bind, Except.bind] at h
    split at h
    · exact ⟨binding, rfl, by assumption, (Except.ok.inj h).symm⟩
    · contradiction

theorem assign_source (p : Program) (ir next : Config) (rest : List Task)
    (name : Name) (expr : Expr)
    (h : step p {ir with todo := .stmt (.assign name expr) :: rest} = .next next) :
    ∃ value state, Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value ∧
      ir.frame.write ir.state name value = .ok state ∧
      next = {ir with state, todo := rest} := by
  have hp := perform_ok h
  simp only [perform, performStmt] at hp
  obtain ⟨value, hv, hp⟩ := (bind_ok _ _ _).mp hp
  obtain ⟨state, hs, hp⟩ := (bind_ok _ _ _).mp hp
  exact ⟨value, state, hv, hs, (Transition.next.inj (Except.ok.inj hp)).symm⟩

theorem safe_logged_access {p : Program} {a : EntryInput} {before after : State}
    {event : Showcase.FragmentV1.Access} (he : after.accesses = event :: before.accesses)
    (hs : SafeTransition p a before after) : AccessAllowed p a before event := by
  rcases hs with heq | ⟨other, hlog, allowed⟩
  · have length := congrArg List.length (heq.symm.trans he)
    simp only [List.length_cons] at length
    omega
  · have same : other = event := (List.cons.inj (hlog.symm.trans he)).1
    exact same ▸ allowed

theorem preserves_frame {p : Program} {ir next : Config}
    (transfer : ¬ FrameTransfer ir) (h : step p ir = .next next) :
    next.frame = ir.frame ∧ next.callers = ir.callers ∧
      next.state.nextCell = ir.state.nextCell := by
  have hp := perform_ok h
  cases ir with
  | mk state frame todo callers =>
    cases todo with
    | nil => exact False.elim (transfer trivial)
    | cons task rest =>
      cases task with
      | stmt statement =>
        cases statement <;>
          simp only [FrameTransfer, not_true_eq_false] at transfer
        all_goals try contradiction
        all_goals simp only [perform, performStmt, Frame.write, bind, Except.bind,
          pure, Except.pure] at hp
        all_goals repeat' (first | split at hp | simp only [bind, Except.bind,
          pure, Except.pure, Bool.not_true, Bool.not_false, Bool.false_eq_true,
          Bool.true_eq, ite_false, ite_true] at hp)
        all_goals try contradiction
        all_goals (cases hp <;> refine ⟨rfl, rfl, ?_⟩ <;>
          first | rfl | (dsimp only [recordAccess]; exact write_nextCell (by assumption)))
      | branch condition yes no | loopHead prep condition annotation body previous
      | loopTest prep condition annotation body previous | loopBreak annotation
      | loopNext prep condition annotation body rank =>
        all_goals simp only [perform, bind, Except.bind, pure, Except.pure] at hp
        all_goals repeat' (first | split at hp | simp only [bind, Except.bind,
          pure, Except.pure, Bool.not_true, Bool.not_false, Bool.false_eq_true,
          Bool.true_eq, ite_false, ite_true] at hp)
        all_goals try contradiction
        all_goals (cases hp <;> refine ⟨rfl, rfl, ?_⟩ <;>
          first | rfl | (dsimp only [recordAccess]; exact write_nextCell (by assumption)))

#print axioms preserves_frame
end Validator.Lower.FragmentV1.Simulation.Statements
