import Validator.Lower.FragmentV1.Simulation.Statements.EntryShapes

/-!
[inferred] The while header and preparation entry are adjacent labels in the
actual certificate run, even when preparation is a compound statement.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute loop invariants before entering preparation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  mark testLabel
  addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  statement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark nextLabel
  addNode ctx (path++[4]) (.loopNext prep condition ann body) nextLabel breakLabel inner
  emit (.branch false headLabel)
  mark breakLabel
  addNode ctx (path++[5]) (.loopBreak ann) breakLabel breakLabel exits
  mark finish

theorem tail_whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) :
    Tail (whileAfterPrep ctx path exits prep condition ann body headLabel testLabel nextLabel breakLabel bodyLabel finish) := by
  unfold whileAfterPrep
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))

def prepSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (fresh : Nat) : SymbolicNode :=
  rootSymbolic ctx (path++[1])
    {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)} prep (fresh+7)

theorem while_prep_roots {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      prepSymbolic ctx path exits prep fresh ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+2)) ::
        .label (labelAt (fresh+7)) :: rest := by
  have header := (while_roots h).2.1
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  let inner : Exits := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
    whileAfterPrep ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, hp, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  obtain ⟨child, rest, hi⟩ := statement_root hp
  have suffix := tail_whileAfterPrep ctx path exits prep condition ann body
    (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+5))
    (labelAt (fresh+6)) (labelAt (fresh+1))
  obtain ⟨last, _, he⟩ := isolate suffix ht
  refine ⟨header, ?_, rest++last.items.reverse, ?_⟩
  · simp only [headed] at child
    simpa only [prepSymbolic, inner] using (show rootSymbolic ctx (path++[1]) inner prep (fresh+7) ∈ output.nodes from by simp [he, appendTail, child])
  · simp [he, appendTail, hi, headed, List.reverse_append]

#print axioms while_prep_roots
end Validator.Lower.FragmentV1.Simulation.Statements
