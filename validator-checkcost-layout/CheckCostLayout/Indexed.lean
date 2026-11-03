import Layout.Dscan.SliceG.Assemble

/-! [inferred] A proof-side balanced table; the normative arrays stay fixed.
The lookup theorem pays for the list representation only in one flattening
equation, rather than at every concrete lookup.
-- @ref LLP 0010.002#2-choices — rewrite evaluation, never statements.
-/
namespace CheckCostLayout.Indexed
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

inductive Table (α : Type) where
  | leaf (items : List α)
  | node (cut : Nat) (left right : Table α)

def flatten : Table α → List α
  | .leaf items => items
  | .node _ left right => flatten left ++ flatten right

def valid : Table α → Bool
  | .leaf _ => true
  | .node cut left right =>
    decide (cut = (flatten left).length) && valid left && valid right

def lookup : Table α → Nat → Option α
  | .leaf items, i => items[i]?
  | .node cut left right, i =>
    if i < cut then lookup left i else lookup right (i-cut)

theorem lookup_flatten (t : Table α) (h : valid t = true) (i : Nat) :
    lookup t i = (flatten t)[i]? := by
  induction t generalizing i with
  | leaf items => rfl
  | node cut left right ihl ihr =>
    simp only [valid, Bool.and_eq_true, decide_eq_true_eq] at h
    rcases h with ⟨⟨hc, hl⟩, hr⟩
    simp only [lookup, flatten]
    split <;> rename_i hi
    · rw [List.getElem?_append_left (hc ▸ hi)]
      exact ihl hl i
    · rw [List.getElem?_append_right (by omega), ← hc]
      exact ihr hr (i-cut)

theorem lookup_array (t : Table α) (a : Array α) (h : valid t = true)
    (eq : flatten t = a.toList) (i : Nat) : lookup t i = a[i]? := by
  rw [lookup_flatten t h, eq, Array.getElem?_toList]

#print axioms lookup_flatten
#print axioms lookup_array
end CheckCostLayout.Indexed
