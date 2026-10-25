import Validator.Showcase.LexerCore.RootIndentScan.Ledger

/-!
[inferred] Charging facts for arbitrary initialized indentation stacks. The
new indentation is paid by this line's leading bytes, not by output capacity.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — strict indentation order and the scratch slot bound.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

 theorem indent_index_le (stack : IndentStack a c addr count paid) (i : Nat) (inside : i < count) :
    i ≤ levelIndent c addr i := by
  induction i with
  | zero => exact Nat.zero_le _
  | succ i ih =>
    have previous := ih (by omega)
    have strict := stack.2.2.2.2.2.1 i (i+1) (by omega) inside
    omega

 theorem push_leading (stack : IndentStack a c addr count base)
    (larger : levelIndent c addr (count-1) < pos-base) : count ≤ pos-base := by
  have index := indent_index_le stack (count-1) (by have := stack.1; omega)
  omega

 theorem no_root_pop (stack : IndentStack a c addr count paid)
    (popping : indent < levelIndent c addr (count-1)) : 2 ≤ count := by
  have root := stack.2.2.2.2.1
  have nonzero : count ≠ 1 := by intro h; simp only [h,Nat.sub_self] at popping; omega
  have := stack.1
  omega

 theorem prefix_charge (stack : IndentStack a c addr count paid) (keptPos : 1 ≤ kept)
    (below : kept ≤ count) :
    ((List.range kept).map (levelIndent c addr)).sum ≤ paid := by
  have length : List.range count = List.range kept ++ (List.range' kept (count-kept)) := by
    rw [List.range_eq_range',List.range_eq_range']
    have eq : kept+(count-kept) = count := by omega
    simpa only [Nat.zero_add,eq] using
      (List.range'_append_1 (s := 0) (m := kept) (n := count-kept)).symm
  have charge := stack.2.2.2.2.2.2.1
  rw [length,List.map_append,List.sum_append] at charge
  omega

 theorem push_count_bound (a : EntryInput) (count pos : Nat)
    (maxInput : a.n ≤ 16777214) (posBound : pos ≤ a.n)
    (triangular : count*(count+1)/2 ≤ pos) : count+1 ≤ 5793 :=
  indentation_slots_of_charge a count maxInput (by omega)

 theorem triangular_succ (count : Nat) (positive : 1 ≤ count) :
    count*(count+1)/2 = (count-1)*count/2 + count := by
  have plus : count+1 = count-1+2 := by omega
  rw [plus,Nat.mul_add,Nat.mul_comm count (count-1),Nat.add_mul_div_right _ _ (by decide)]

 theorem stack_pop (stack : IndentStack a c addr count base)
    (keptPos : 1 ≤ kept) (below : kept ≤ count) (basePos : base ≤ pos) (posBound : pos ≤ a.n) :
    IndentStack a c addr kept pos := by
  rcases stack with ⟨hc,hm,hb,hprefix,hzero,hstrict,hpaid,htriangle⟩
  refine ⟨keptPos,by omega,posBound,?_,hzero,?_,?_,?_⟩
  · intro i hi; exact hprefix i (by omega)
  · intro i j ij jk; exact hstrict i j ij (by omega)
  · have charge := prefix_charge ⟨hc,hm,hb,hprefix,hzero,hstrict,hpaid,htriangle⟩ keptPos below
    omega
  · have mul := Nat.mul_le_mul (show kept-1 ≤ count-1 from by omega) below
    have div := Nat.div_le_div_right mul (c := 2)
    omega

 theorem stack_push (a : EntryInput) (c t : Config) (addr : Addr) (count base pos : Nat)
    (stack : IndentStack a c addr count base) (maxInput : a.n ≤ 16777214)
    (basePos : base ≤ pos) (posBound : pos ≤ a.n)
    (larger : levelIndent c addr (count-1) < pos-base)
    (initialized : LevelPrefix t addr (count+1))
    (values : ∀ i, i < count+1 → levelIndent t addr i =
      if i = count then pos-base else levelIndent c addr i) :
    IndentStack a t addr (count+1) pos := by
  have leading := push_leading stack larger
  have triangular := triangular_succ count stack.1
  have oldTriangle := stack.2.2.2.2.2.2.2
  have charge : count*(count+1)/2 ≤ pos := by omega
  have countBound := push_count_bound a count pos maxInput posBound charge
  have same (i : Nat) (inside : i < count) : levelIndent t addr i = levelIndent c addr i := by
    rw [values i (by omega),if_neg (by omega)]
  have top : levelIndent t addr count = pos-base := by simp only [values count (by omega),↓reduceIte]
  refine ⟨by omega,countBound,posBound,initialized,?_,?_,?_,?_⟩
  · rw [same 0 (by have := stack.1; omega)]
    exact stack.2.2.2.2.1
  · intro i j ij jc
    by_cases last : j = count
    · subst j
      rw [top,same i ij]
      have leTop : levelIndent c addr i ≤ levelIndent c addr (count-1) := by
        by_cases eq : i = count-1
        · rw [eq]
          exact Nat.le_refl _
        · have strict := stack.2.2.2.2.2.1 i (count-1) (by omega) (by have := stack.1; omega)
          omega
      omega
    · rw [same i (by omega),same j (by omega)]
      exact stack.2.2.2.2.2.1 i j ij (by omega)
  · rw [List.range_succ,List.map_append,List.sum_append,List.map_singleton,List.sum_singleton,top]
    have oldMap : (List.range count).map (levelIndent t addr) =
        (List.range count).map (levelIndent c addr) := by
      apply List.map_congr_left
      intro i hi
      exact same i (List.mem_range.mp hi)
    rw [oldMap]
    have paid := stack.2.2.2.2.2.2.1
    omega
  · simpa only [Nat.add_sub_cancel] using charge

#print axioms triangular_succ
#print axioms stack_pop
#print axioms stack_push

#print axioms indent_index_le
#print axioms push_leading
#print axioms no_root_pop
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
