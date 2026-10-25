import Validator.Lower.FragmentV1.StatementComposition

/-!
[inferred] Structured loop source rules retain the real preparation, rank
test, body marker, and nearest-loop exit. Rank/invariant tests are successful
source evaluations, never assumptions that erased annotations are true.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve loop preparation and early-exit timing.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1
namespace Statement
set_option backward.isDefEq.respectTransparency false

private theorem retodo (c : Config) (todo : List Task) (h : c.todo = todo) :
    {c with todo := todo} = c := by cases c; simp_all

theorem loop_head_step (p : Program) (c : Config) (prep body : Stmt) (condition : Expr)
    (ann : LoopAnn) (previous : Option (List Nat))
    (h : checkClauses c.frame c.state ann.invariants = .ok none) :
    step p {c with todo := .loopHead prep condition ann body previous :: c.todo} =
      .next {c with todo := .stmt prep :: .loopTest prep condition ann body previous :: c.todo} := by
  simp only [step, perform, h]
  rfl

theorem loop_false_step (p : Program) (c : Config) (prep body : Stmt) (condition : Expr)
    (ann : LoopAnn) (previous : Option (List Nat))
    (h : evalBool c.frame c.state condition = .ok false) :
    step p {c with todo := .loopTest prep condition ann body previous :: c.todo} = .next c := by
  simp only [step, perform, h]
  rfl

theorem loop_next_step (p : Program) (c : Config) (prep body : Stmt) (condition : Expr)
    (ann : LoopAnn) (rank : List Nat) :
    step p {c with todo := .loopNext prep condition ann body rank :: c.todo} =
      .next {c with todo := .loopHead prep condition ann body (some rank) :: c.todo} := rfl

theorem loop_break_step (p : Program) (c : Config) (ann : LoopAnn)
    (h : checkClauses c.frame c.state ann.invariants = .ok none) :
    step p {c with todo := .loopBreak ann :: c.todo} = .next c := by
  simp only [step, perform, h]
  rfl

def noLoopMarker : Task → Prop
  | .loopNext .. => False
  | _ => True

theorem loopExit_prefix (mode : Bool) (tasks tail : List Task)
    (h : ∀ task ∈ tasks, noLoopMarker task) :
    loopExit mode (tasks++tail) = loopExit mode tail := by
  induction tasks with
  | nil => rfl
  | cons task rest ih =>
    have ht := h task (by simp)
    have hr := ih (fun task hm => h task (by simp [hm]))
    cases task <;> simp_all [noLoopMarker, loopExit]

/-- A false test skips the body and its rank checks. The header invariants
have already run, followed by the complete preparation segment. -/
theorem while_false (p : Program) (c middle : Config) (prep body : Stmt)
    (condition : Expr) (ann : LoopAnn) (n : Nat)
    (hhead : checkClauses c.frame c.state ann.invariants = .ok none)
    (hprep : Hoare.Segment p prep
      {c with todo := .loopTest prep condition ann body none :: c.todo} .normal [] middle n)
    (hfalse : evalBool middle.frame middle.state condition = .ok false) :
    Hoare.Segment p (.while prep condition ann body) c .normal []
      {middle with todo := c.todo} (1+(1+(n+1))) := by
  cases hprep with
  | normal hpath hrest hscope =>
    have first : step p {c with todo := .stmt (.while prep condition ann body) :: c.todo} =
        .next {c with todo := .loopHead prep condition ann body none :: c.todo} := rfl
    have head := loop_head_step p c prep body condition ann none hhead
    have test := loop_false_step p {middle with todo := c.todo} prep body condition ann none hfalse
    change step p {middle with todo := .loopTest prep condition ann body none :: c.todo} = _ at test
    rw [retodo middle _ hrest] at test
    exact .normal ((Steps.single first).trans ((Steps.single head).trans
      (hpath.trans (Steps.single test)))) rfl hscope

theorem while_prep_returned (p : Program) (c final : Config) (prep body : Stmt)
    (condition : Expr) (ann : LoopAnn) (values : List Value) (n : Nat)
    (hhead : checkClauses c.frame c.state ann.invariants = .ok none)
    (hprep : Hoare.Segment p prep
      {c with todo := .loopTest prep condition ann body none :: c.todo} .returned values final n) :
    Hoare.Segment p (.while prep condition ann body) c .returned values final (1+(1+n)) := by
  have first : step p {c with todo := .stmt (.while prep condition ann body) :: c.todo} =
      .next {c with todo := .loopHead prep condition ann body none :: c.todo} := rfl
  cases hprep with
  | returned hpath pending scope evaluated =>
    exact .returned ((Steps.single first).trans
      ((Steps.single (loop_head_step p c prep body condition ann none hhead)).trans hpath))
      pending scope evaluated

/-- The exact successful test step includes iteration invariants, rank
checks, rank evaluation, nonnegativity and the decrease check. -/
theorem loop_body_prefix (p : Program) (c middle : Config) (prep body : Stmt)
    (condition : Expr) (ann : LoopAnn) (previous : Option (List Nat)) (rank : List Nat) (n : Nat)
    (hhead : checkClauses c.frame c.state ann.invariants = .ok none)
    (hprep : Hoare.Segment p prep
      {c with todo := .loopTest prep condition ann body previous :: c.todo} .normal [] middle n)
    (htest : step p middle = .next {middle with todo := .stmt body :: .loopNext prep condition ann body rank :: c.todo}) :
    Steps p (1+(n+1))
      {c with todo := .loopHead prep condition ann body previous :: c.todo}
      {middle with todo := .stmt body :: .loopNext prep condition ann body rank :: c.todo} :=
  (Steps.single (loop_head_step p c prep body condition ann previous hhead)).trans
    (hprep.path.trans (Steps.single htest))

theorem while_body_returned (p : Program) (c middle final : Config) (prep body : Stmt)
    (condition : Expr) (ann : LoopAnn) (rank : List Nat) (values : List Value) (n m : Nat)
    (hhead : checkClauses c.frame c.state ann.invariants = .ok none)
    (hprep : Hoare.Segment p prep
      {c with todo := .loopTest prep condition ann body none :: c.todo} .normal [] middle n)
    (htest : step p middle = .next {middle with todo := .stmt body :: .loopNext prep condition ann body rank :: c.todo})
    (hbody : Hoare.Segment p body
      {middle with todo := .loopNext prep condition ann body rank :: c.todo} .returned values final m) :
    Hoare.Segment p (.while prep condition ann body) c .returned values final (1+((1+(n+1))+m)) := by
  have first : step p {c with todo := .stmt (.while prep condition ann body) :: c.todo} =
      .next {c with todo := .loopHead prep condition ann body none :: c.todo} := rfl
  have prefix_ := loop_body_prefix p c middle prep body condition ann none rank n hhead hprep htest
  cases hprep with
  | normal _ _ prepScope =>
    cases hbody with
    | returned hpath pending scope evaluated =>
      exact .returned ((Steps.single first).trans (prefix_.trans hpath))
        pending (scope.trans prepScope) evaluated

/-- A scoped break consumes the nearest marker and checks the loop's body
exit invariants. The surrounding loop's continuation is left intact. -/
theorem body_break (p : Program) (start stopped : Config) (body prep : Stmt)
    (condition : Expr) (ann : LoopAnn) (rank : List Nat) (tail pending : List Task) (n : Nat)
    (hbody : Hoare.Segment p body {start with todo := .loopNext prep condition ann body rank :: tail} .breakLoop [] stopped n)
    (hpending : stopped.todo = .stmt .breakLoop :: pending)
    (hexit : loopExit false pending = .ok (.loopBreak ann :: tail))
    (hcheck : checkClauses stopped.frame stopped.state ann.invariants = .ok none) :
    Steps p (n+(1+1)) {start with todo := .stmt body :: .loopNext prep condition ann body rank :: tail} {stopped with todo := tail} := by
  have transfer : step p stopped = .next {stopped with todo := .loopBreak ann :: tail} := by
    simp only [step, perform, hpending, performStmt, hexit]
    rfl
  exact hbody.path.trans ((Steps.single transfer).trans
    (Steps.single (loop_break_step p {stopped with todo := tail} ann hcheck)))

theorem body_continue (p : Program) (start stopped : Config) (body prep : Stmt)
    (condition : Expr) (ann : LoopAnn) (rank : List Nat) (tail pending : List Task) (n : Nat)
    (hbody : Hoare.Segment p body {start with todo := .loopNext prep condition ann body rank :: tail} .continueLoop [] stopped n)
    (hpending : stopped.todo = .stmt .continueLoop :: pending)
    (hexit : loopExit true pending = .ok (.loopHead prep condition ann body (some rank) :: tail)) :
    Steps p (n+1) {start with todo := .stmt body :: .loopNext prep condition ann body rank :: tail}
      {stopped with todo := .loopHead prep condition ann body (some rank) :: tail} := by
  have transfer : step p stopped = .next
      {stopped with todo := .loopHead prep condition ann body (some rank) :: tail} := by
    simp only [step, perform, hpending, performStmt, hexit]
    rfl
  exact hbody.path.trans (Steps.single transfer)

theorem body_normal (p : Program) (start stopped : Config) (body prep : Stmt)
    (condition : Expr) (ann : LoopAnn) (rank : List Nat) (tail : List Task) (n : Nat)
    (hbody : Hoare.Segment p body {start with todo := .loopNext prep condition ann body rank :: tail} .normal [] stopped n) :
    Steps p (n+1) {start with todo := .stmt body :: .loopNext prep condition ann body rank :: tail}
      {stopped with todo := .loopHead prep condition ann body (some rank) :: tail} := by
  cases hbody with
  | normal hpath rest scope =>
    have next_ := loop_next_step p {stopped with todo := tail} prep body condition ann rank
    change step p {stopped with todo := .loopNext prep condition ann body rank :: tail} = _ at next_
    rw [retodo stopped _ rest] at next_
    exact hpath.trans (Steps.single next_)

#print axioms while_false
#print axioms while_body_returned
#print axioms body_break
#print axioms body_continue
#print axioms body_normal
end Statement
end Validator.Lower.FragmentV1
