import Validator.Lower.FragmentV1.Simulation.Statements.EntryShapes

/-!
[inferred] The loop-next node begins with the actual unconditional backedge;
its symbolic header target is the enclosing while header.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the encoded loop backedge.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def whileBeforeNext (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel _nextLabel breakLabel bodyLabel : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  statement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
  mark testLabel
  addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  expression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  statement ctx (path++[3]) inner (.loopNext prep condition ann body) body

def nextSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[4], .loopNext prep condition ann body, labelAt (fresh+4), labelAt (fresh+5),
    exits.returned, labelAt (fresh+5), labelAt (fresh+2)⟩

def breakSymbolic (ctx : Context) (path : List Nat) (exits : Exits) (ann : LoopAnn) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[5], .loopBreak ann, labelAt (fresh+5), labelAt (fresh+5),
    exits.returned, exits.broken, exits.continued⟩

def whileFinal (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : Build Unit := do
  let inner := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  mark (labelAt (fresh+4))
  addNode ctx (path++[4]) (.loopNext prep condition ann body) (labelAt (fresh+4)) (labelAt (fresh+5)) inner
  emit (.branch false (labelAt (fresh+2)))
  mark (labelAt (fresh+5))
  addNode ctx (path++[5]) (.loopBreak ann) (labelAt (fresh+5)) (labelAt (fresh+5)) exits
  mark (labelAt (fresh+1))

theorem while_next_roots {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (statement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      nextSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      ∃ before, output.items.reverse = before ++ .label (labelAt (fresh+4)) ::
        .branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+5)) :: .label (labelAt (fresh+1)) :: [] := by
  have header := (while_roots h).2.1
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
    (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  have factor : whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1)) = (do
    whileBeforeNext ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6))
    whileFinal ctx path exits prep condition ann body fresh) := by
    simp only [whileTail, whileBeforeNext, whileFinal, bind_assoc]
  rw [factor] at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, _, finalRun⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  have outputEq : output = {middle with
      items := .label (labelAt (fresh+1)) :: .label (labelAt (fresh+5)) ::
        .branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+4)) :: middle.items
      nodes := breakSymbolic ctx path exits ann fresh :: nextSymbolic ctx path exits prep condition ann body fresh :: middle.nodes} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨header, ?_, middle.items.reverse, ?_⟩
  · simp [outputEq]
  · simp [outputEq, List.reverse_cons, List.append_assoc]

#print axioms while_next_roots
end Validator.Lower.FragmentV1.Simulation.Statements
