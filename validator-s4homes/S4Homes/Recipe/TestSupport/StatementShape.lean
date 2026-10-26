import S4Homes.Recipe.TestSupport.StatementBuild
import Validator.Lower.FragmentV1.Simulation.Statements.Source
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.StatementShape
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

def statementCore (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Build Unit := do
  match stmt with
  | .skip | .guard .. | .fact .. | .invariant .. | .checkAccess .. => pure ()
  | .assign dst expr =>
    recipeExpression ctx 0 expr
    writeHome ctx.options ctx.frame (← contextHome ctx dst) 0
  | .seq first second =>
    recipeStatement ctx (path ++ [0]) exits (.statement second) first
    recipeStatement ctx (path ++ [1]) exits continuation second
  | .load dst buffer index field _ =>
    recipeExpression ctx 0 index
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    memoryAt true (← sizeOf fld.ty) 0 0 0
    if fld.ty == .bool then compare 0 31; setCondition 0 1
    writeHome ctx.options ctx.frame (← contextHome ctx dst) 0
  | .store buffer index field value _ =>
    recipeExpression ctx 0 index
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    slot false 0 ctx.frame (ctx.frame.temporaries[0]!)
    recipeExpression ctx 1 value
    slot true 1 ctx.frame (ctx.frame.temporaries[0]!)
    memoryAt false (← sizeOf fld.ty) 0 1 0
  | .ite prep condition yes no =>
    let branchLabel ← freshLabel
    let noLabel ← freshLabel
    let joinLabel ← freshLabel
    recipeStatement ctx (path ++ [0]) exits (.branch condition yes no) prep
    mark branchLabel
    addNode ctx (path ++ [1]) (.branch condition yes no) branchLabel noLabel exits
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 noLabel)
    recipeStatement ctx (path ++ [2]) exits continuation yes
    emit (.branch false joinLabel)
    mark noLabel
    recipeStatement ctx (path ++ [3]) exits continuation no
    mark joinLabel
  | .while prep condition annotation body =>
    let headLabel ← freshLabel
    let testLabel ← freshLabel
    let nextLabel ← freshLabel
    let breakLabel ← freshLabel
    let bodyLabel ← freshLabel
    let innerExits := { exits with broken := breakLabel, continued := headLabel }
    mark headLabel
    addNode ctx (path ++ [0]) (.loopHead prep condition annotation body) headLabel testLabel exits
    recipeStatement ctx (path ++ [1]) innerExits (.loopTest prep condition annotation body) prep
    mark testLabel
    addNode ctx (path ++ [2]) (.loopTest prep condition annotation body) testLabel bodyLabel innerExits
    recipeExpression ctx 0 condition
    emit (.compareBranch .x64 false 0 breakLabel)
    mark bodyLabel
    recipeStatement ctx (path ++ [3]) innerExits (.loopNext prep condition annotation body) body
    mark nextLabel
    addNode ctx (path ++ [4]) (.loopNext prep condition annotation body) nextLabel breakLabel innerExits
    emit (.branch false headLabel)
    mark breakLabel
    addNode ctx (path ++ [5]) (.loopBreak annotation) breakLabel breakLabel exits
  | .call dst fn args _ => S4Homes.recipeCall ctx path continuation dst fn args
  | .ret values =>
    if values.length != ctx.frame.results.length then throw (.invalidProgram "return arity")
    for (value, offset) in values.zip ctx.frame.results do
      recipeExpression ctx 0 value
      slot false 0 ctx.frame offset
    emit (.branch false exits.returned)
  | .breakLoop => emit (.branch false exits.broken)
  | .continueLoop => emit (.branch false exits.continued)
  | .loadLane .. | .storeLane .. => throw (.unsupported "executable lane memory")

private theorem core_bind_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (next : α → Build β) :
    (if condition then yes else no) >>= next =
      if condition then yes >>= next else no >>= next := by split <;> rfl

theorem statement_factor (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    recipeStatement ctx path exits continuation stmt = (do
      let start ← freshLabel
      let finish ← freshLabel
      mark start
      addNode ctx path (.statement stmt) start finish exits
      statementCore ctx path exits continuation stmt
      mark finish) := by
  cases stmt <;> rw [recipeStatement] <;> simp only [statementCore, bind_assoc, pure_bind, core_bind_if]

attribute [local irreducible] recipeExpression recipeStatement

theorem tail_statementCore (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : R3.TestSupport.Tail (statementCore ctx path exits continuation stmt) := by
  unfold statementCore
  split
  all_goals (repeat' (first
    | exact R3.TestSupport.tail_pure _
    | exact R3.TestSupport.tail_lift _
    | exact R3.TestSupport.tail_freshLabel
    | exact R3.TestSupport.tail_emit _
    | exact R3.TestSupport.tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact R3.TestSupport.tail_writeHome _ _ _ _
    | exact R3.TestSupport.tail_slot _ _ _ _
    | exact R3.TestSupport.tail_memoryAt _ _ _ _ _
    | exact R3.TestSupport.tail_fieldAddress _ _ _ _
    | exact tail_call _ _ _ _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine R3.TestSupport.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.TestSupport.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.TestSupport.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

def labelAt (fresh : Nat) : Label := "L" ++ toString fresh

def rootSymbolic (ctx : Context) (path : List Nat) (exits : Exits) (stmt : Stmt) (fresh : Nat) : SymbolicNode :=
  ⟨ctx.fn.name, path, .statement stmt, labelAt fresh, labelAt (fresh+1),
    exits.returned, exits.broken, exits.continued⟩

def prefixState (ctx : Context) (path : List Nat) (exits : Exits) (stmt : Stmt) (input : BuildState) : BuildState :=
  {input with
    items := .label (labelAt input.fresh) :: input.items
    nodes := rootSymbolic ctx path exits stmt input.fresh :: input.nodes
    fresh := input.fresh+2}

theorem statement_body_run {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState}
    (h : (recipeStatement ctx path exits continuation stmt).run input = .ok ((), output)) :
    (do statementCore ctx path exits continuation stmt; mark (labelAt (input.fresh+1))).run
      (prefixState ctx path exits stmt input) = .ok ((), output) := by
  rw [statement_factor] at h
  exact h

theorem statement_root {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {input output : BuildState}
    (h : (recipeStatement ctx path exits continuation stmt).run input = .ok ((), output)) :
    rootSymbolic ctx path exits stmt input.fresh ∈ output.nodes ∧
      ∃ rest, output.items.reverse = input.items.reverse ++ .label (labelAt input.fresh) :: rest := by
  have hr := statement_body_run h
  have tail : R3.TestSupport.Tail (do statementCore ctx path exits continuation stmt; mark (labelAt (input.fresh+1))) :=
    R3.TestSupport.tail_bind _ _ (tail_statementCore ctx path exits continuation stmt) (fun _ => R3.TestSupport.tail_emit _)
  obtain ⟨isolated, _, he⟩ := R3.TestSupport.isolate tail hr
  refine ⟨?_, isolated.items.reverse, ?_⟩
  · simp [he, R3.TestSupport.appendTail, prefixState]
  · simp [he, R3.TestSupport.appendTail, prefixState, List.reverse_append, List.reverse_cons, List.append_assoc]

theorem seq_roots {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {first second : Stmt} {fresh : Nat} {output : BuildState}
    (h : (recipeStatement ctx path exits continuation (.seq first second)).run {fresh} = .ok ((), output)) :
    rootSymbolic ctx path exits (.seq first second) fresh ∈ output.nodes ∧
      rootSymbolic ctx (path++[0]) exits first (fresh+2) ∈ output.nodes ∧
      ∃ rest, output.items.reverse = .label (labelAt fresh) :: .label (labelAt (fresh+2)) :: rest := by
  have parent := (statement_root h).1
  have hr := statement_body_run h
  simp only [statementCore, bind_assoc] at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, hf, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  obtain ⟨child, rest, hi⟩ := statement_root hf
  have suffix : R3.TestSupport.Tail (do recipeStatement ctx (path++[1]) exits continuation second; mark (labelAt (fresh+1))) :=
    R3.TestSupport.tail_bind _ _ (tail_statement ctx (path++[1]) exits continuation second) (fun _ => R3.TestSupport.tail_emit _)
  obtain ⟨last, _, he⟩ := R3.TestSupport.isolate suffix ht
  refine ⟨parent, ?_, rest++last.items.reverse, ?_⟩
  · simp only [prefixState] at child
    simp [he, R3.TestSupport.appendTail, child]
  · simp [he, R3.TestSupport.appendTail, hi, prefixState, List.reverse_append]

#print axioms statement_factor
#print axioms seq_roots
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
