import S4Homes.Recipe.QRet.LoopShape

/-!
[observed] S3 while-builder views instantiated with the actual configured
recipeStatement and recipeExpression builders. These facts inspect no machine state.
-- @ref LLP 0002.003#118-s4-the-route — locate configured test, body and break labels.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def iteTail (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (condition : Expr) (yes no : Stmt) (branchLabel noLabel joinLabel finish : Label) : Build Unit := do
  mark branchLabel
  addNode ctx (path++[1]) (.branch condition yes no) branchLabel noLabel exits
  recipeExpression ctx 0 condition
  emit (.compareBranch .x64 false 0 noLabel)
  recipeStatement ctx (path++[2]) exits continuation yes
  emit (.branch false joinLabel)
  mark noLabel
  recipeStatement ctx (path++[3]) exits continuation no
  mark joinLabel
  mark finish

theorem tail_iteTail (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (condition : Expr) (yes no : Stmt) (branchLabel noLabel joinLabel finish : Label) :
    Tail (iteTail ctx path exits continuation condition yes no branchLabel noLabel joinLabel finish) := by
  unfold iteTail
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))


def headSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[0], .loopHead prep condition ann body, labelAt (fresh+2), labelAt (fresh+3),
    exits.returned, exits.broken, exits.continued⟩


def whileAfterPrep (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  mark testLabel
  addNode ctx (path++[2]) (.loopTest prep condition ann body) testLabel bodyLabel inner
  recipeExpression ctx 0 condition
  emit (.compareBranch .x64 false 0 breakLabel)
  mark bodyLabel
  recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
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


def testSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[2], .loopTest prep condition ann body, labelAt (fresh+3), labelAt (fresh+6),
    exits.returned, labelAt (fresh+5), labelAt (fresh+2)⟩

def afterLoopCondition (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : Build Unit := do
  let inner := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  emit (.compareBranch .x64 false 0 (labelAt (fresh+5)))
  mark (labelAt (fresh+6))
  recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
  mark (labelAt (fresh+4))
  addNode ctx (path++[4]) (.loopNext prep condition ann body) (labelAt (fresh+4)) (labelAt (fresh+5)) inner
  emit (.branch false (labelAt (fresh+2)))
  mark (labelAt (fresh+5))
  addNode ctx (path++[5]) (.loopBreak ann) (labelAt (fresh+5)) (labelAt (fresh+5)) exits
  mark (labelAt (fresh+1))

theorem tail_afterLoopCondition (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) :
    Tail (afterLoopCondition ctx path exits prep condition ann body fresh) := by
  unfold afterLoopCondition
  repeat' (first
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_)))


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


def branchSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (condition : Expr) (yes no : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[1], .branch condition yes no, labelAt (fresh+2), labelAt (fresh+3),
    exits.returned, exits.broken, exits.continued⟩


theorem while_body_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    ∃ exprFresh isolated before bodyFresh bodyRest,
      (recipeExpression ctx 0 condition).run {fresh := exprFresh} = .ok ((), isolated) ∧
      testSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      breakSymbolic ctx path exits ann fresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[3])
        {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)} body bodyFresh ∈ output.nodes ∧
      output.items.reverse = before ++ .label (labelAt (fresh+3)) :: (isolated.items.reverse ++
        .compareBranch .x64 false 0 (labelAt (fresh+5)) :: .label (labelAt (fresh+6)) ::
          .label (labelAt bodyFresh) :: bodyRest) := by
  let headed : BuildState := {
    items := [.label (labelAt (fresh+2)), .label (labelAt fresh)]
    nodes := [headSymbolic ctx path exits prep condition ann body fresh,
      rootSymbolic ctx path exits (.while prep condition ann body) fresh]
    fresh := fresh+7 }
  let inner : Exits := {exits with broken := labelAt (fresh+5), continued := labelAt (fresh+2)}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    recipeStatement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
    whileAfterPrep ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
      (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))).run headed =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, _, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  let tested : BuildState := {middle with
    items := .label (labelAt (fresh+3)) :: middle.items
    nodes := testSymbolic ctx path exits prep condition ann body fresh :: middle.nodes}
  change (do recipeExpression ctx 0 condition; afterLoopCondition ctx path exits prep condition ann body fresh).run tested =
      .ok ((), output) at ht
  rw [StateT.run_bind] at ht
  obtain ⟨pair, he, hl⟩ := (bind_ok _ _ _).mp ht
  rcases pair with ⟨value, exprEnd⟩
  cases value
  obtain ⟨isolated, isolatedRun, exprEndEq⟩ := isolate (tail_expression ctx 0 condition) he
  obtain ⟨last, _, outputEq⟩ := isolate
    (tail_afterLoopCondition ctx path exits prep condition ann body fresh) hl
  let bodied : BuildState := {exprEnd with
    items := .label (labelAt (fresh+6)) :: .compareBranch .x64 false 0 (labelAt (fresh+5)) :: exprEnd.items}
  change (do recipeStatement ctx (path++[3]) inner (.loopNext prep condition ann body) body
             whileFinal ctx path exits prep condition ann body fresh).run bodied = .ok ((), output) at hl
  rw [StateT.run_bind] at hl
  obtain ⟨pair, bodyRun, finalRun⟩ := (bind_ok _ _ _).mp hl
  rcases pair with ⟨value, bodyEnd⟩
  cases value
  obtain ⟨bodyMember, bodyRest, bodyItems⟩ := statement_root bodyRun
  have finalEq : output = {bodyEnd with
      items := .label (labelAt (fresh+1)) :: .label (labelAt (fresh+5)) ::
        .branch false (labelAt (fresh+2)) :: .label (labelAt (fresh+4)) :: bodyEnd.items
      nodes := breakSymbolic ctx path exits ann fresh :: nextSymbolic ctx path exits prep condition ann body fresh :: bodyEnd.nodes} :=
    (congrArg Prod.snd (Except.ok.inj finalRun)).symm
  refine ⟨middle.fresh, isolated, middle.items.reverse, exprEnd.fresh,
    bodyRest++[.label (labelAt (fresh+4)), .branch false (labelAt (fresh+2)),
      .label (labelAt (fresh+5)), .label (labelAt (fresh+1))], isolatedRun, ?_, ?_, ?_, ?_⟩
  · simp [outputEq, appendTail, exprEndEq, tested]
  · simp [finalEq]
  · have bodyMember' : rootSymbolic ctx (path++[3]) inner body exprEnd.fresh ∈ bodyEnd.nodes := bodyMember
    simpa only [inner] using (show rootSymbolic ctx (path++[3]) inner body exprEnd.fresh ∈ output.nodes from by simp [finalEq, bodyMember'])
  · simp [finalEq, bodyItems, bodied, exprEndEq, appendTail, tested,
      List.reverse_append, List.append_assoc]


#print axioms while_body_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
