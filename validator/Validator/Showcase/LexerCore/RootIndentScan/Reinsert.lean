import Validator.Showcase.LexerCore.RootIndentScan.LevelStack

/-!
[inferred] The attribute-only exception pops one level and reinserts a smaller
indent without emitting a structural token. Replacing that top level refunds
charge and preserves the count's triangular bound.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — charge the frozen attribute-only reinsertion arm.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
set_option maxHeartbeats 2000000

 theorem stack_replace_top (a : EntryInput) (c t : Config) (addr : Addr)
    (count base pos indent : Nat) (stack : IndentStack a c addr count base)
    (nonroot : 2 ≤ count) (basePos : base ≤ pos) (posBound : pos ≤ a.n)
    (larger : levelIndent c addr (count-2) < indent)
    (smaller : indent < levelIndent c addr (count-1))
    (initialized : LevelPrefix t addr count)
    (values : ∀ i, i < count → levelIndent t addr i =
      if i = count-1 then indent else levelIndent c addr i) :
    IndentStack a t addr count pos := by
  have same (i : Nat) (inside : i < count-1) : levelIndent t addr i = levelIndent c addr i := by
    rw [values i (by omega),if_neg (by omega)]
  have top : levelIndent t addr (count-1) = indent := by
    rw [values (count-1) (by omega),if_pos rfl]
  refine ⟨stack.1,stack.2.1,posBound,initialized,?_,?_,?_,by have := stack.2.2.2.2.2.2.2; omega⟩
  · rw [same 0 (by omega)]
    exact stack.2.2.2.2.1
  · intro i j ij jc
    by_cases last : j = count-1
    · subst j
      rw [top,same i ij]
      have previous : levelIndent c addr i ≤ levelIndent c addr (count-2) := by
        by_cases equal : i = count-2
        · rw [equal]; exact Nat.le_refl _
        · have strict := stack.2.2.2.2.2.1 i (count-2) (by omega) (by omega)
          omega
      omega
    · rw [same i (by omega),same j (by omega)]
      exact stack.2.2.2.2.2.1 i j ij jc
  · have length : count = (count-1)+1 := by omega
    have oldCharge := stack.2.2.2.2.2.2.1
    have prefixMap : (List.range (count-1)).map (levelIndent t addr) =
        (List.range (count-1)).map (levelIndent c addr) := by
      apply List.map_congr_left
      intro i member
      exact same i (List.mem_range.mp member)
    rw [length,List.range_succ,List.map_append,List.sum_append,List.map_singleton,List.sum_singleton] at oldCharge ⊢
    rw [prefixMap,top]
    omega

 theorem put_level_reinsert (a : EntryInput) (c : Config) (count base pos : Nat) (site : Site)
    (stack : IndentStack a c a.scratch count base) (nonroot : 2 ≤ count)
    (basePos : base ≤ pos) (posBound : pos ≤ a.n)
    (larger : levelIndent c a.scratch (count-2) < pos-base)
    (smaller : pos-base < levelIndent c a.scratch (count-1))
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (maxInput : a.n ≤ 16777214) :
    IndentStack a {c with state := putLevel a c.state (count-1) (pos-base) true site}
      a.scratch count pos := by
  have inside : count-1 < 5793 := by have := stack.2.1; omega
  apply stack_replace_top a c _ a.scratch count base pos (pos-base) stack nonroot basePos posBound larger smaller
  · have bytes := put_level_bytes a c.state (count-1) (pos-base) true site nowrap inside
    intro i hi j hj
    exact bytes.2.1 _ (stack.2.2.2.1 i hi j hj)
  · intro i hi
    exact put_level_read a c (count-1) i (pos-base) true site nowrap inside
      (by have := stack.2.1; omega) (by omega)

 theorem balances_reinsert (a : EntryInput) (s : LexState) (count pos : Nat)
    (ledger : Ledger a s count) (basePos : s.base ≤ pos) :
    Balances s count count pos := balances_unchanged a s count pos ledger basePos

#print axioms stack_replace_top
#print axioms put_level_reinsert
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
