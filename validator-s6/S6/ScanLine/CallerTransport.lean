import S6.ScanLine.ReturnBoundary
import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[inferred] Generic caller replacement preserves current-frame operations.
Caller frames retain their identities; only suspended continuations vary.
-- @ref LLP 0002.003.001#8-the-s6-pilot — transport local joint witnesses to actual callers.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c t : Config}

def mapTransitionCallers (callers : List Caller) : Transition → Transition
  | .next c => .next {c with callers}
  | .halt out c => .halt out {c with callers}

theorem except_map_bind (f : β → γ) (first : Except ε α) (next : α → Except ε β) :
    (first >>= next).map f = (first >>= fun value => (next value).map f) := by cases first <;> rfl
theorem except_map_pure (f : α → β) (value : α) : (Except.ok value : Except ε α).map f = .ok (f value) := rfl
theorem except_map_error (f : α → β) (error : ε) : (Except.error error : Except ε α).map f = .error error := rfl
theorem except_map_option (f : β → γ) (choice : Option α) (none_ : Except ε β) (some_ : α → Except ε β) :
    (match choice with | none => none_ | some value => some_ value).map f =
      (match choice with | none => none_.map f | some value => (some_ value).map f) := by cases choice <;> rfl

def ordinaryStmt : Stmt → Prop
  | .call .. | .ret .. => False
  | _ => True

theorem statement_callers (ordinary : ordinaryStmt stmt) :
    performStmt p {c with callers := callers} stmt =
      (performStmt p c stmt).map (mapTransitionCallers callers) := by
  cases stmt <;> try contradiction
  all_goals simp only [performStmt,except_map_bind,except_map_pure,apply_ite,mapTransitionCallers,
    Pure.pure,Except.pure]
  all_goals first | rfl | (split <;> rfl)

theorem perform_callers (ordinary : ¬ Lower.FragmentV1.Simulation.FrameTransfer c) :
    perform p {c with callers := callers} = (perform p c).map (mapTransitionCallers callers) := by
  rcases c with ⟨state,frame,todo,old⟩
  cases todo with
  | nil => exact False.elim (ordinary trivial)
  | cons task rest =>
    cases task with
    | stmt stmt =>
      have simple : ordinaryStmt stmt := by
        cases stmt <;> simp_all [ordinaryStmt,Lower.FragmentV1.Simulation.FrameTransfer]
      exact statement_callers (p := p) (c := ⟨state,frame,rest,old⟩) (callers := callers) simple
    | branch condition yes no | loopBreak ann | loopHead prep condition ann body previous
    | loopTest prep condition ann body previous | loopNext prep condition ann body measure =>
      all_goals simp only [perform,except_map_bind,except_map_pure,except_map_error,except_map_option,
        apply_ite,mapTransitionCallers,Pure.pure,Except.pure]
      all_goals simp only [Bind.bind,Except.bind,Except.map]
      all_goals repeat' first
        | (solve | rfl)
        | (split <;> try simp_all only [Bind.bind,Except.bind,Except.map,Pure.pure,Except.pure])

theorem ordinary_step_callers (ordinary : ¬ Lower.FragmentV1.Simulation.FrameTransfer c)
    (next : step p c = .next t) :
    t.callers = c.callers ∧ step p {c with callers := callers} = .next {t with callers := callers} := by
  have original : perform p c = .ok (.next t) := by
    unfold step at next
    cases run : perform p c <;> simp_all
  refine ⟨(Lower.FragmentV1.Simulation.Statements.preserves_frame ordinary next).2.1,?_⟩
  unfold step
  rw [perform_callers ordinary,original]
  rfl

end S6.ScanLine
