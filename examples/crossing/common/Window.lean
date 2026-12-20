-- @ref LLP 0049.017.014#chunk-contracts
import Chunks
import RunScan

namespace Window
open Route ByteLeaf ScanLaw

-- A read prefix may stop before the answer is known. Charge every
-- byte, including any lookahead. The base is a mathematical address.
def Licensed (a : Word) (xs : List UInt8) (extra : Nat) (log : Log) :=
  a.toNat + xs.length < 2^64 ∧ ∃ n, n ≤ xs.length ∧
    n ≤ (inspected xs).length + extra ∧ log = visits a (xs.take n) []

theorem price (a : Word) (xs : List UInt8) (l : Log) :
    (visits a xs l).length = xs.length + l.length := by
  induction xs generalizing a l with
  | nil => simp [visits]
  | cons b bs ih =>
    simp only [visits,ih,List.length_cons]
    omega

theorem cost {a xs extra l} (h : Licensed a xs extra l) :
    l.length ≤ xs.length ∧ l.length ≤ (inspected xs).length + extra := by
  obtain ⟨_,n,hn,limit,rfl⟩ := h
  rw [price,List.length_take,Nat.min_eq_left hn]
  exact ⟨hn,limit⟩

theorem scalar {p fuel} (ok : RunScan.Verified p fuel)
    {m r xs} (grant : Grant r (ByteView.read m) xs) :
    ∃ l, Licensed (r 0) xs 0 l ∧ Returns r (packed (Prefix.scan xs)) l
      (p.run m 0 (fuel xs.length) {r := r} []) := by
  refine ⟨_,⟨grant.range,(inspected xs).length,?_,by omega,?_⟩,ok m r xs grant⟩
  · simp [inspected];omega
  · unfold inspected
    rw [List.length_take,←List.take_take,List.take_length]

theorem shift (a : Word) (i j : Nat) : a + idx i + idx j = a + idx (i+j) := by
  rw [BitVec.add_assoc,idx,idx,idx,BitVec.ofNat_add]

theorem join (a : Word) (xs ys : List UInt8) (l : Log) :
    visits a (xs++ys) l = visits (a+idx xs.length) ys (visits a xs l) := by
  induction xs generalizing a l with
  | nil => simp [visits,idx]
  | cons c cs ih =>
    simp only [List.cons_append,visits,ih,List.length_cons]
    rw [Nat.add_comm cs.length,←shift];rfl

theorem atIndex {bytes a xs} (h : View bytes a xs) (i : Nat) (hi : i < xs.length) :
    bytes (a + idx i) = xs[i] := by
  induction xs generalizing a i with
  | nil => simp at hi
  | cons b bs ih =>
    obtain ⟨head,tail⟩ := h
    cases i with
    | zero => simpa [idx] using head
    | succ i =>
      rw [List.getElem_cons_succ,Nat.add_comm i,←shift]
      simp only [List.length_cons] at hi
      exact ih tail i (by omega)

theorem suffixView {bytes a xs} (h : View bytes a xs) (n : Nat) :
    View bytes (a + idx n) (xs.drop n) := by
  induction xs generalizing a n with
  | nil => simp [View]
  | cons b bs ih =>
    cases n with
    | zero => simpa [idx] using h
    | succ n =>
      rw [Nat.add_comm n,←shift,Nat.add_comm 1,List.drop_succ_cons]
      exact ih h.2 _

theorem window {m a xs} (h : View (ByteView.read m) a xs) (full : 16 ≤ xs.length) :
    List.ofFn (Wide.load m a) = xs.take 16 := by
  apply List.ext_getElem
  · simp [Nat.min_eq_left full]
  intro i hi _
  have lt : i < 16 := by simpa using hi
  rw [List.getElem_ofFn,List.getElem_take]
  exact atIndex h _ (by omega)

end Window
