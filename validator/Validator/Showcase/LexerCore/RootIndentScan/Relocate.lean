import Validator.Showcase.LexerCore.RootIndentScan.StateBundle

/-!
[inferred] Prove alias-map injectivity without enumerating every pair of the
scan function's 455 locals. Borrowed cells stay below the fresh-frame base.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — bounded fresh allocation and coherent borrowed roots.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan

 theorem get_injective (xs : List Nat) (unique : xs.Pairwise (· ≠ ·))
    (i j : Nat) (hi : i < xs.length) (hj : j < xs.length)
    (same : xs[i] = xs[j]) : i = j := by
  have pairwise := List.pairwise_iff_getElem.mp unique
  by_cases lt : i < j
  · exact False.elim (pairwise i j hi hj lt same)
  · by_cases gt : j < i
    · exact False.elim (pairwise j i hj hi gt same.symm)
    · omega

def relocateCell (base : Nat) (old : List Nat) (i : Nat) : Nat :=
  if h : 2 ≤ i ∧ i < old.length+2 then old[i-2]'(by omega) else base+i

 theorem relocate_injective (base : Nat) (old : List Nat)
    (unique : old.Pairwise (· ≠ ·)) (bounds : ∀ cell ∈ old, cell < base) :
    Function.Injective (relocateCell base old) := by
  intro i j same
  unfold relocateCell at same
  split at same <;> split at same
  · have eq := get_injective old unique (i-2) (j-2) (by omega) (by omega) same
    omega
  · have bound := bounds _ (List.getElem_mem (l := old) (n := i-2) (by omega))
    omega
  · have bound := bounds _ (List.getElem_mem (l := old) (n := j-2) (by omega))
    omega
  · omega

 theorem relocate_bound (base : Nat) (old : List Nat) (size i : Nat)
    (bounds : ∀ cell ∈ old, cell < base) (index : i < size) :
    relocateCell base old i < base+size := by
  unfold relocateCell
  split
  · have bound := bounds _ (List.getElem_mem (l := old) (n := i-2) (by omega))
    omega
  · omega

def relocateRoot (base stateRoot badRoot i : Nat) : Nat :=
  if i = 2 then stateRoot else if i = 10 then badRoot else base+i

 theorem root_injective (base stateRoot badRoot : Nat)
    (stateBound : stateRoot < base) (badBound : badRoot < base)
    (different : stateRoot ≠ badRoot) :
    Function.Injective (relocateRoot base stateRoot badRoot) := by
  intro i j same
  unfold relocateRoot at same
  repeat' split at same
  all_goals omega

 theorem root_bound (base stateRoot badRoot size i : Nat)
    (stateBound : stateRoot < base) (badBound : badRoot < base) (index : i < size) :
    relocateRoot base stateRoot badRoot i < base+size := by
  unfold relocateRoot
  repeat' split
  all_goals omega

#print axioms relocate_injective
#print axioms root_injective
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
