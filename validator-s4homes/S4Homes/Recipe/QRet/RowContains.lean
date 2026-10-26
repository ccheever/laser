import S4Homes.Recipe.QRet.RowStream
import S4Homes.Recipe.QRet.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.StatementExtraction

/-!
[observed] S3 containment and subtree extraction with the configured context
and wrapper. Source occurrences and function lookup are reused unchanged.
-- @ref LLP 0002.003#118-s4-the-route — recover actual configured loop substreams.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok StmtAt function_lookup)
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

def ContainsStatement (ctx : Context) (path : List Nat) (stmt : Stmt) (whole : Build α) : Prop :=
  ∀ input value output, whole.run input = .ok (value, output) →
    ∃ exits continuation fresh isolated before after,
      (recipeStatement ctx path exits continuation stmt).run {fresh} = .ok ((), isolated) ∧
      output.items.reverse = before ++ isolated.items.reverse ++ after ∧
      ∀ node ∈ isolated.nodes, node ∈ output.nodes

theorem containsStatement_self (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    ContainsStatement ctx path stmt (recipeStatement ctx path exits continuation stmt) := by
  intro input value output h
  have contained := contains_self _ (tail_statement ctx path exits continuation stmt)
  obtain ⟨fresh, actual, isolated, before, after, hr, hi, hn⟩ := contained input value output h
  cases actual
  exact ⟨exits, continuation, fresh, isolated, before, after, hr, hi, hn⟩

theorem containsStatement_bind_left (ctx : Context) (path : List Nat) (stmt : Stmt)
    (first : Build α) (next : α → Build β) (hf : ContainsStatement ctx path stmt first)
    (hn : ∀ value, Tail (next value)) : ContainsStatement ctx path stmt (first >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, hfirst, hnext⟩ := (bind_ok _ _ _).mp h
  rcases pair with ⟨middle, state⟩
  obtain ⟨exits, continuation, fresh, isolated, before, after, hp, hi, hn'⟩ := hf input middle state hfirst
  obtain ⟨last, _, he⟩ := isolate (hn middle) hnext
  refine ⟨exits, continuation, fresh, isolated, before, after++last.items.reverse, hp, ?_, ?_⟩
  · simp only [he, appendTail, List.reverse_append, hi, List.append_assoc]
  · intro node hm
    simp [he, appendTail, hn' node hm]

theorem containsStatement_bind_right (ctx : Context) (path : List Nat) (stmt : Stmt)
    (first : Build α) (next : α → Build β) (hn : ∀ value, ContainsStatement ctx path stmt (next value)) :
    ContainsStatement ctx path stmt (first >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, _, hnext⟩ := (bind_ok _ _ _).mp h
  exact hn pair.1 pair.2 value output hnext

theorem containsStatement_trans {ctx : Context} {path : List Nat} {stmt : Stmt}
    {middle : Build α} {whole : Build β} (hp : ContainsStatement ctx path stmt middle)
    (hm : Contains middle whole) : ContainsStatement ctx path stmt whole := by
  intro input value output h
  obtain ⟨fresh, actual, isolated, before, after, hr, hi, hn⟩ := hm input value output h
  obtain ⟨exits, continuation, partFresh, part, partBefore, partAfter, hp, hi', hn'⟩ := hp {fresh} actual isolated hr
  refine ⟨exits, continuation, partFresh, part, before++partBefore, partAfter++after, hp, ?_, ?_⟩
  · simp only [hi, hi', List.append_assoc]
  · intro node member
    exact hn node (hn' node member)

attribute [local irreducible] ContainsStatement Contains Tail recipeExpression recipeStatement

theorem statement_contains_substatement {route : List Nat} {part whole : Stmt}
    (atPath : StmtAt route part whole) (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) :
    ContainsStatement ctx (path++route) part (recipeStatement ctx path exits continuation whole) := by
  induction atPath generalizing path exits continuation
  case root =>
    simp only [List.append_nil]
    exact containsStatement_self _ _ _ _ _
  all_goals rw [recipeStatement]
  all_goals simp only [← List.append_assoc]
  all_goals (repeat' (first
    | exact containsStatement_self _ _ _ _ _
    | apply_assumption
    | (refine containsStatement_bind_left _ _ _ _ _ ?_ ?_
       · first | exact containsStatement_self _ _ _ _ _ | apply_assumption)
    | (refine containsStatement_bind_right _ _ _ _ _ (fun value => ?_))
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_freshLabel
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_writeHome _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_fieldAddress _ _ _ _
    | exact tail_statement _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | apply tail_if
    | (intro value)))


end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.RowSyntax
