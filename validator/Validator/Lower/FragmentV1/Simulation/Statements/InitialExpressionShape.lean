import Validator.Lower.FragmentV1.Simulation.Statements.StatementShape

/-!
[inferred] Assignment values and memory indices begin immediately after their
statement entry label. Isolate that exact first expression, retaining its
actual fresh-label supply and byte prefix.
-- @ref LLP 0002.003#34-producers — select expression slices at the current statement PC.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

inductive InitialExpr : Stmt → Expr → Prop where
  | assign (destination : Name) (value : Expr) : InitialExpr (.assign destination value) value
  | load (destination buffer : Name) (index : Expr) (field : Name) (check : Check) :
      InitialExpr (.load destination buffer index field check) index
  | store (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
      InitialExpr (.store buffer index field value check) index

def afterInitial (ctx : Context) (stmt : Stmt) : Build Unit := do
  match stmt with
  | .assign dst _ => writeHome ctx.frame (← contextHome ctx dst) 0
  | .load dst buffer _ field _ =>
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    memoryAt true (← sizeOf fld.ty) 0 0 0
    if fld.ty == .bool then compare 0 31; setCondition 0 1
    writeHome ctx.frame (← contextHome ctx dst) 0
  | .store buffer _ field value _ =>
    let (layout, fld) ← fieldLayout ctx buffer field
    fieldAddress ctx buffer layout fld
    slot false 0 ctx.frame (ctx.frame.temporaries[0]!)
    expression ctx 1 value
    slot true 1 ctx.frame (ctx.frame.temporaries[0]!)
    memoryAt false (← sizeOf fld.ty) 0 1 0
  | _ => pure ()

theorem tail_afterInitial (ctx : Context) (stmt : Stmt) : Tail (afterInitial ctx stmt) := by
  unfold afterInitial
  split
  all_goals (repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_emit _
    | exact tail_expression _ _ _
    | exact tail_writeHome _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_fieldAddress _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | apply tail_if
    | (dsimp only; split)))

theorem statement_initial_factor {stmt : Stmt} {expr : Expr} (initial : InitialExpr stmt expr)
    (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint) :
    statementCore ctx path exits continuation stmt = (do expression ctx 0 expr; afterInitial ctx stmt) := by
  cases initial <;> rfl

theorem statement_initial_expression {ctx : Context} {path : List Nat} {exits : Exits}
    {continuation : ControlPoint} {stmt : Stmt} {expr : Expr} {fresh : Nat} {output : BuildState}
    (initial : InitialExpr stmt expr)
    (h : (statement ctx path exits continuation stmt).run {fresh} = .ok ((), output)) :
    rootSymbolic ctx path exits stmt fresh ∈ output.nodes ∧
      ∃ isolated trailing,
        (expression ctx 0 expr).run {fresh := fresh+2} = .ok ((), isolated) ∧
        output.items.reverse = .label (labelAt fresh) :: (isolated.items.reverse ++ trailing) := by
  have parent := (statement_root h).1
  have hr := statement_body_run h
  rw [statement_initial_factor initial] at hr
  simp only [bind_assoc] at hr
  rw [StateT.run_bind] at hr
  obtain ⟨pair, he, ht⟩ := (bind_ok _ _ _).mp hr
  rcases pair with ⟨value, middle⟩
  cases value
  obtain ⟨isolated, isolatedRun, middleEq⟩ := isolate (tail_expression ctx 0 expr) he
  have suffix : Tail (do afterInitial ctx stmt; mark (labelAt (fresh+1))) :=
    tail_bind _ _ (tail_afterInitial ctx stmt) (fun _ => tail_emit _)
  obtain ⟨last, _, outputEq⟩ := isolate suffix ht
  refine ⟨parent, isolated, last.items.reverse, isolatedRun, ?_⟩
  simp [outputEq, appendTail, middleEq, prefixState, List.reverse_append]

#print axioms statement_initial_expression
end Validator.Lower.FragmentV1.Simulation.Statements
