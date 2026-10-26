import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Contains
import Validator.Lower.FragmentV1.Simulation.Statements.Substatements

/-!
[observed] Syntax port of `S4Homes/R3/Data/Substatements.lean` to the atomic recipe builder.

[inferred] A source subtree selects a recipeStatement builder at its actual path.
Loop exits and continuations are recovered from the successful surrounding
builder, so this extraction does not guess fresh inner-loop labels.
-- @ref LLP 0002.003#34-producers — retain actual structural paths and metadata when extracting a recipeStatement substream.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Statements (bind_ok StmtAt)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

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

#print axioms statement_contains_substatement
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
