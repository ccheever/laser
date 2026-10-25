import Validator.Lower.FragmentV1.Simulation.Statements.Source
import Validator.Lower.FragmentV1.LoopSource

/-!
[inferred] Invert successful control steps at their actual interpreter timing.
False loop tests omit the body and its rank checks; a true test retains the
computed rank in the pending marker. Break and continue consume the nearest
marker in the current frame only.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve all four structured exits.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

private theorem perform_ok {p : Program} {ir next : Config}
    (h : step p ir = .next next) : perform p ir = .ok (.next next) := by
  unfold step at h
  cases hp : perform p ir <;> simp_all

theorem branch_source (p : Program) (ir next : Config) (rest : List Task)
    (condition : Expr) (yes no : Stmt)
    (h : step p {ir with todo := .branch condition yes no :: rest} = .next next) :
    ∃ b, evalBool ir.frame ir.state condition = .ok b ∧
      next = {ir with todo := .stmt (if b then yes else no) :: rest} := by
  have hp := perform_ok h
  simp only [perform] at hp
  obtain ⟨b, hb, hp⟩ := (bind_ok _ _ _).mp hp
  exact ⟨b, hb, (Transition.next.inj (Except.ok.inj hp)).symm⟩

theorem loop_head_source (p : Program) (ir next : Config) (rest : List Task)
    (prep body : Stmt) (condition : Expr) (ann : LoopAnn) (previous : Option (List Nat))
    (h : step p {ir with todo := .loopHead prep condition ann body previous :: rest} = .next next) :
    checkClauses ir.frame ir.state ann.invariants = .ok none ∧
      next = {ir with todo := .stmt prep :: .loopTest prep condition ann body previous :: rest} := by
  have hp := perform_ok h
  simp only [perform] at hp
  obtain ⟨result, hr, hp⟩ := (bind_ok _ _ _).mp hp
  cases result with
  | none => exact ⟨hr, (Transition.next.inj (Except.ok.inj hp)).symm⟩
  | some site => cases hp

theorem loop_break_source (p : Program) (ir next : Config) (rest : List Task) (ann : LoopAnn)
    (h : step p {ir with todo := .loopBreak ann :: rest} = .next next) :
    checkClauses ir.frame ir.state ann.invariants = .ok none ∧ next = {ir with todo := rest} := by
  have hp := perform_ok h
  simp only [perform] at hp
  obtain ⟨result, hr, hp⟩ := (bind_ok _ _ _).mp hp
  cases result with
  | none => exact ⟨hr, (Transition.next.inj (Except.ok.inj hp)).symm⟩
  | some site => cases hp

theorem loop_test_source (p : Program) (ir next : Config) (rest : List Task)
    (prep body : Stmt) (condition : Expr) (ann : LoopAnn) (previous : Option (List Nat))
    (h : step p {ir with todo := .loopTest prep condition ann body previous :: rest} = .next next) :
    (evalBool ir.frame ir.state condition = .ok false ∧ next = {ir with todo := rest}) ∨
    (evalBool ir.frame ir.state condition = .ok true ∧ ∃ rank,
      next = {ir with todo := .stmt body :: .loopNext prep condition ann body rank :: rest}) := by
  have hp := perform_ok h
  simp only [perform] at hp
  obtain ⟨b, hb, hp⟩ := (bind_ok _ _ _).mp hp
  cases b with
  | false => exact Or.inl ⟨hb, (Transition.next.inj (Except.ok.inj hp)).symm⟩
  | true =>
    refine Or.inr ⟨hb, ?_⟩
    simp only [Bool.not_true, Bool.false_eq_true, ite_false, bind, Except.bind, pure, Except.pure] at hp
    repeat' (split at hp <;> try simp only [bind, Except.bind, pure, Except.pure] at hp)
    all_goals try contradiction
    all_goals (cases hp <;> exact ⟨_, rfl⟩)

theorem exit_source (p : Program) (ir next : Config) (rest : List Task) (continue_ : Bool)
    (h : step p {ir with todo := .stmt (if continue_ then .continueLoop else .breakLoop) :: rest} = .next next) :
    ∃ todo, loopExit continue_ rest = .ok todo ∧ next = {ir with todo} := by
  have hp := perform_ok h
  cases continue_ <;> simp only [Bool.false_eq_true, ite_false, ite_true, perform, performStmt] at hp
  all_goals obtain ⟨todo, ht, hp⟩ := (bind_ok _ _ _).mp hp
  all_goals exact ⟨todo, ht, (Transition.next.inj (Except.ok.inj hp)).symm⟩

#print axioms loop_test_source
#print axioms exit_source
end Validator.Lower.FragmentV1.Simulation.Statements
