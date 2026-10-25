import Validator.Lower.FragmentV1.Structured

/-!
[inferred] Source four-exit sequence and conditional composition retain the
actual pending return/break/continue task. Together with Word.Segment.trans,
these rules compose source and word prefixes without inventing a continuation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scoped early exits survive structured composition.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Statement

private theorem retodo (c : Config) (todo : List Task) (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

theorem seq_normal (p : Program) (first second : Stmt) (c middle final : Config)
    (exit_ : ControlExit) (values : List Value) (n m : Nat)
    (hfirst : Hoare.Segment p first {c with todo := .stmt second :: c.todo} .normal [] middle n)
    (hsecond : Hoare.Segment p second {middle with todo := c.todo} exit_ values final m) :
    Hoare.Segment p (.seq first second) c exit_ values final (1+(n+m)) := by
  cases hfirst with
  | normal hpath hrest hscope =>
    have start : { {middle with todo := c.todo} with todo := .stmt second :: c.todo } = middle :=
      retodo middle _ hrest
    have tail := hsecond.path
    change Steps p m {middle with todo := .stmt second :: c.todo} final at tail
    rw [retodo middle _ hrest] at tail
    have fullPath : Steps p (1+(n+m))
        {c with todo := .stmt (.seq first second) :: c.todo} final :=
      (Steps.single (step_seq p c first second)).trans (hpath.trans tail)
    cases hsecond with
    | normal _ rest scope => exact .normal fullPath rest (scope.trans hscope)
    | returned _ pending scope evaluated => exact .returned fullPath pending (scope.trans hscope) evaluated
    | breakLoop _ pending scope => exact .breakLoop fullPath pending (scope.trans hscope)
    | continueLoop _ pending scope => exact .continueLoop fullPath pending (scope.trans hscope)

theorem seq_early (p : Program) (first second : Stmt) (c final : Config)
    (exit_ : ControlExit) (values : List Value) (n : Nat) (hne : exit_ ≠ .normal)
    (hfirst : Hoare.Segment p first {c with todo := .stmt second :: c.todo} exit_ values final n) :
    Hoare.Segment p (.seq first second) c exit_ values final (1+n) := by
  have fullPath := (Steps.single (step_seq p c first second)).trans hfirst.path
  cases hfirst with
  | normal _ _ _ => exact False.elim (hne rfl)
  | returned _ pending scope evaluated => exact .returned fullPath pending scope evaluated
  | breakLoop _ pending scope => exact .breakLoop fullPath pending scope
  | continueLoop _ pending scope => exact .continueLoop fullPath pending scope

theorem branch_step (p : Program) (c : Config) (condition : Expr) (yes no : Stmt) (b : Bool)
    (h : evalBool c.frame c.state condition = .ok b) :
    step p {c with todo := .branch condition yes no :: c.todo} =
      .next {c with todo := .stmt (if b then yes else no) :: c.todo} := by
  simp only [step, perform, h]
  rfl

theorem ite_normal (p : Program) (prep yes no : Stmt) (condition : Expr)
    (c middle final : Config) (exit_ : ControlExit) (values : List Value) (b : Bool) (n m : Nat)
    (hprep : Hoare.Segment p prep {c with todo := .branch condition yes no :: c.todo} .normal [] middle n)
    (hcondition : evalBool middle.frame middle.state condition = .ok b)
    (hbody : Hoare.Segment p (if b then yes else no) {middle with todo := c.todo} exit_ values final m) :
    Hoare.Segment p (.ite prep condition yes no) c exit_ values final (1+(n+(1+m))) := by
  cases hprep with
  | normal hpath hrest hscope =>
    have test := branch_step p {middle with todo := c.todo} condition yes no b hcondition
    change step p {middle with todo := .branch condition yes no :: c.todo} = _ at test
    rw [retodo middle _ hrest] at test
    have first : step p {c with todo := .stmt (.ite prep condition yes no) :: c.todo} =
        .next {c with todo := .stmt prep :: .branch condition yes no :: c.todo} := rfl
    have fullPath : Steps p (1+(n+(1+m)))
        {c with todo := .stmt (.ite prep condition yes no) :: c.todo} final :=
      (Steps.single first).trans (hpath.trans ((Steps.single test).trans hbody.path))
    cases hbody with
    | normal _ rest scope => exact .normal fullPath rest (scope.trans hscope)
    | returned _ pending scope evaluated => exact .returned fullPath pending (scope.trans hscope) evaluated
    | breakLoop _ pending scope => exact .breakLoop fullPath pending (scope.trans hscope)
    | continueLoop _ pending scope => exact .continueLoop fullPath pending (scope.trans hscope)

theorem ite_early (p : Program) (prep yes no : Stmt) (condition : Expr) (c final : Config)
    (exit_ : ControlExit) (values : List Value) (n : Nat) (hne : exit_ ≠ .normal)
    (hprep : Hoare.Segment p prep {c with todo := .branch condition yes no :: c.todo} exit_ values final n) :
    Hoare.Segment p (.ite prep condition yes no) c exit_ values final (1+n) := by
  have first : step p {c with todo := .stmt (.ite prep condition yes no) :: c.todo} =
      .next {c with todo := .stmt prep :: .branch condition yes no :: c.todo} := rfl
  have fullPath := (Steps.single first).trans hprep.path
  cases hprep with
  | normal _ _ _ => exact False.elim (hne rfl)
  | returned _ pending scope evaluated => exact .returned fullPath pending scope evaluated
  | breakLoop _ pending scope => exact .breakLoop fullPath pending scope
  | continueLoop _ pending scope => exact .continueLoop fullPath pending scope

#print axioms seq_normal
#print axioms seq_early
#print axioms ite_normal
#print axioms ite_early
end Statement
end Validator.Lower.FragmentV1
