import Validator.Lower.FragmentV1.Simulation.Statements.StatementBuild
import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[inferred] Locate the top-level expression evaluations used by non-frame
source transitions inside their enclosing statement recipes. Substreams retain
the actual fresh-label supply and all code emitted before and after them.
-- @ref LLP 0002.003#34-producers — extract evaluated expression occurrences from certificate syntax.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

def Contains (part : Build α) (whole : Build β) : Prop :=
  ∀ input value output, whole.run input = .ok (value, output) →
    ∃ fresh actual isolated before after,
      part.run {fresh} = .ok (actual, isolated) ∧
      output.items.reverse = before ++ isolated.items.reverse ++ after ∧
      ∀ node ∈ isolated.nodes, node ∈ output.nodes

theorem contains_self (part : Build α) (h : Tail part) : Contains part part := by
  intro input value output hr
  obtain ⟨isolated, hi, he⟩ := isolate h hr
  refine ⟨input.fresh, value, isolated, input.items.reverse, [], hi,
    by simp [he, appendTail, List.reverse_append], ?_⟩
  intro node hn
  simp [he, appendTail, hn]

theorem contains_bind_left (part : Build α) (first : Build β) (next : β → Build γ)
    (hf : Contains part first) (hn : ∀ value, Tail (next value)) :
    Contains part (first >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, hfirst, hnext⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨middle, state⟩
  obtain ⟨fresh, actual, isolated, before, after, hp, hi, hnodes⟩ := hf input middle state hfirst
  obtain ⟨last, _, he⟩ := isolate (hn middle) hnext
  refine ⟨fresh, actual, isolated, before, after++last.items.reverse, hp, ?_, ?_⟩
  · simp only [he, appendTail, List.reverse_append, hi, List.append_assoc]
  · intro node hm
    simp [he, appendTail, hnodes node hm]

theorem contains_bind_right (part : Build α) (first : Build β) (next : β → Build γ)
    (hn : ∀ value, Contains part (next value)) : Contains part (first >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, _, hnext⟩ := (bind_ok _ _ _).mp h
  exact hn pair.1 pair.2 value output hnext

theorem contains_trans {part : Build α} {middle : Build β} {whole : Build γ}
    (hp : Contains part middle) (hm : Contains middle whole) : Contains part whole := by
  intro input value output h
  obtain ⟨fresh, actual, isolated, before, after, hr, hi, hn⟩ := hm input value output h
  obtain ⟨innerFresh, innerValue, innerOutput, innerBefore, innerAfter, innerRun, innerItems, innerNodes⟩ :=
    hp {fresh} actual isolated hr
  refine ⟨innerFresh, innerValue, innerOutput, before++innerBefore, innerAfter++after, innerRun, ?_, ?_⟩
  · simp only [hi, innerItems, List.append_assoc]
  · intro node member
    exact hn node (innerNodes node member)

theorem contains_if (part : Build α) (condition : Prop) [Decidable condition] (yes no : Build β)
    (hy : Contains part yes) (hn : Contains part no) : Contains part (if condition then yes else no) := by
  split <;> assumption

theorem contains_lift_ok (part : Build α) (action : LowerM β) (value : β) (next : β → Build γ)
    (ha : action = .ok value) (hn : Contains part (next value)) :
    Contains part (monadLift action >>= next) := by
  rw [ha]
  intro input result output h
  exact hn input result output h

inductive ExprOccurs : Nat → Expr → Stmt → Prop where
  | assign (destination : Name) (expr : Expr) : ExprOccurs 0 expr (.assign destination expr)
  | load (destination buffer : Name) (index : Expr) (field : Name) (check : Check) :
      ExprOccurs 0 index (.load destination buffer index field check)
  | storeIndex (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
      ExprOccurs 0 index (.store buffer index field value check)
  | storeValue (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
      ExprOccurs 1 value (.store buffer index field value check)
  | branch (prep : Stmt) (condition : Expr) (yes no : Stmt) : ExprOccurs 0 condition (.ite prep condition yes no)
  | loopTest (prep : Stmt) (condition : Expr) (ann : LoopAnn) (body : Stmt) :
      ExprOccurs 0 condition (.while prep condition ann body)
  | seqFirst (h : ExprOccurs depth expr first) (second : Stmt) : ExprOccurs depth expr (.seq first second)
  | seqSecond (first : Stmt) (h : ExprOccurs depth expr second) : ExprOccurs depth expr (.seq first second)
  | itePrep (h : ExprOccurs depth expr prep) (condition : Expr) (yes no : Stmt) :
      ExprOccurs depth expr (.ite prep condition yes no)
  | iteYes (prep : Stmt) (condition : Expr) (h : ExprOccurs depth expr yes) (no : Stmt) :
      ExprOccurs depth expr (.ite prep condition yes no)
  | iteNo (prep : Stmt) (condition : Expr) (yes : Stmt) (h : ExprOccurs depth expr no) :
      ExprOccurs depth expr (.ite prep condition yes no)
  | loopPrep (h : ExprOccurs depth expr prep) (condition : Expr) (ann : LoopAnn) (body : Stmt) :
      ExprOccurs depth expr (.while prep condition ann body)
  | loopBody (prep : Stmt) (condition : Expr) (ann : LoopAnn) (h : ExprOccurs depth expr body) :
      ExprOccurs depth expr (.while prep condition ann body)

attribute [local irreducible] Contains Tail expression statement

theorem statement_contains_expression {depth : Nat} {expr : Expr} {stmt : Stmt}
    (occurs : ExprOccurs depth expr stmt) (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) : Contains (expression ctx depth expr) (statement ctx path exits continuation stmt) := by
  induction occurs generalizing path exits continuation
  all_goals rw [statement]
  all_goals (repeat' (first
    | exact contains_self _ (tail_expression _ _ _)
    | apply_assumption
    | (refine contains_bind_left _ _ _ ?_ ?_
       · first | exact contains_self _ (tail_expression _ _ _) | apply_assumption)
    | (refine contains_bind_right _ _ _ (fun value => ?_))
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_freshLabel
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_writeHome _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_fieldAddress _ _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | apply tail_if
    | (intro value)))

#print axioms statement_contains_expression
end Validator.Lower.FragmentV1.Simulation.Statements
