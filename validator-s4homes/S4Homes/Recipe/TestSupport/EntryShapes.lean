import S4Homes.Recipe.TestSupport.StatementShape
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.EntryShapes
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
open Simulation.Statements (bind_ok)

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
    R3.TestSupport.Tail (iteTail ctx path exits continuation condition yes no branchLabel noLabel joinLabel finish) := by
  unfold iteTail
  repeat' (first
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_)))

theorem ite_roots {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep yes no : Stmt} {condition : Expr} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.ite prep condition yes no)).run {fresh} = .ok ((), output)) :
    rootSymbolic ctx path exits (.ite prep condition yes no) fresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[0]) exits prep (fresh+5) ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+5)) :: rest := by
  have parent := (statement_root h).1
  let prepared := {prefixState ctx path exits (.ite prep condition yes no) {fresh} with fresh := fresh+5}
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  change (do
    recipeStatement ctx (path++[0]) exits (.branch condition yes no) prep
    iteTail ctx path exits continuation condition yes no
      (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))).run prepared =
      .ok ((), output) at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, hp, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  obtain ⟨child, rest, hi⟩ := statement_root hp
  have suffix := tail_iteTail ctx path exits continuation condition yes no
    (labelAt (fresh+2)) (labelAt (fresh+3)) (labelAt (fresh+4)) (labelAt (fresh+1))
  obtain ⟨last, _, he⟩ := R3.TestSupport.isolate suffix ht
  refine ⟨parent, ?_, rest++last.items.reverse, ?_⟩
  · simp only [prepared] at child
    simp [he, R3.TestSupport.appendTail, child]
  · simp [he, R3.TestSupport.appendTail, hi, prepared, prefixState, List.reverse_append]

def headSymbolic (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path++[0], .loopHead prep condition ann body, labelAt (fresh+2), labelAt (fresh+3),
    exits.returned, exits.broken, exits.continued⟩

def whileTail (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) : Build Unit := do
  let inner := {exits with broken := breakLabel, continued := headLabel}
  recipeStatement ctx (path++[1]) inner (.loopTest prep condition ann body) prep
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

theorem tail_whileTail (ctx : Context) (path : List Nat) (exits : Exits)
    (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt)
    (headLabel testLabel nextLabel breakLabel bodyLabel finish : Label) :
    R3.TestSupport.Tail (whileTail ctx path exits prep condition ann body headLabel testLabel nextLabel breakLabel bodyLabel finish) := by
  unfold whileTail
  repeat' (first
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_)))

theorem while_roots {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {prep body : Stmt} {condition : Expr} {ann : LoopAnn} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.while prep condition ann body)).run {fresh} = .ok ((), output)) :
    rootSymbolic ctx path exits (.while prep condition ann body) fresh ∈ output.nodes ∧
      headSymbolic ctx path exits prep condition ann body fresh ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+2)) :: rest := by
  have parent := (statement_root h).1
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
  have suffix := tail_whileTail ctx path exits prep condition ann body (labelAt (fresh+2)) (labelAt (fresh+3))
    (labelAt (fresh+4)) (labelAt (fresh+5)) (labelAt (fresh+6)) (labelAt (fresh+1))
  obtain ⟨last, _, he⟩ := R3.TestSupport.isolate suffix hr
  refine ⟨parent, ?_, last.items.reverse, ?_⟩
  · simp [he, R3.TestSupport.appendTail, headed]
  · simp [he, R3.TestSupport.appendTail, headed, List.reverse_append]

#print axioms ite_roots
#print axioms while_roots
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
