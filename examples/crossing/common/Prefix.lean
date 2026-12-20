-- @ref LLP 0049.017.014#library-trial
import Use
open Use

namespace Prefix

structure Answer where
  count : Nat
  ascii : Bool
  deriving DecidableEq, Repr

def cat (a b : Answer) := Answer.mk (a.count+b.count) (a.ascii && b.ascii)

def scan : List UInt8 → Answer
  | [] => ⟨0,true⟩
  | b::bs =>
    if b < 32 ∨ b = 34 ∨ b = 92 then ⟨0,true⟩
    else cat ⟨1,decide (b < 128)⟩ (scan bs)

theorem size (xs : List UInt8) : (scan xs).count ≤ xs.length := by
  induction xs with
  | nil => simp [scan]
  | cons b bs ih =>
    rw [scan]
    split <;> simp [cat] <;> omega

-- A full chunk continues. Bytes after the first stop never affect ASCII.
theorem splitAt (xs ys : List UInt8) : scan (xs ++ ys) =
    if (scan xs).count < xs.length then scan xs else cat (scan xs) (scan ys) := by
  induction xs with
  | nil => simp [scan,cat]
  | cons b bs ih =>
    simp only [List.cons_append, scan, List.length_cons]
    split
    · simp
    · rw [ih]
      simp [cat, Nat.add_comm 1, Nat.add_assoc, Bool.and_assoc]
      split <;> simp [Nat.add_assoc,Nat.add_left_comm]

structure Cursor where
  rest : List UInt8
  acc : Answer

def contract (want : Answer) (grant : Nat) : Contract Cursor where
  pre s := cat s.acc (scan s.rest) = want
  post s := s.acc = want
  allowed s e :=
    let extent := s.rest.length - e.after.rest.length
    e.after.rest = s.rest.drop extent ∧
    e.after.acc = cat s.acc (scan (s.rest.take extent)) ∧
    extent ≤ grant ∧ extent ≤ e.cost.reads ∧
    (if e.stop then
       (scan s.rest).count ≤ extent ∧
       ((scan s.rest).count < s.rest.length → (scan s.rest).count < extent)
     else
       s.acc.count < e.after.acc.count ∧
       e.after.acc.count = s.acc.count + extent)
  credit s := 3*(scan s.rest).count + grant + 2
  rate := 0

-- Price includes fetching the entire chunk, even on a stop at byte zero.
def issue (width : Nat) (s : Cursor) : Option (Edge Cursor) :=
  let xs := s.rest.take width
  let a := scan xs
  some ⟨⟨s.rest.drop width,cat s.acc a⟩,
        decide (a.count < xs.length ∨ s.rest.length ≤ width), Use.measure [.work 1,.read ⟨s.acc.count,xs.length⟩]⟩

theorem supplies (want : Answer) (grant width : Nat) (pos : 0 < width) (fits : width ≤ grant) :
    Provides (contract want grant) (issue width) := by
  intro s hi
  change cat s.acc (scan s.rest) = want at hi
  subst want
  refine ⟨_, rfl, ?_⟩
  have split := splitAt (s.rest.take width) (s.rest.drop width)
  rw [List.take_append_drop] at split
  simp only [Accept, contract, Use.measure, Price.charge, Nat.zero_add, decide_eq_true_eq]
  have drop : s.rest.drop (s.rest.take width).length = s.rest.drop width := by
    rw [List.length_take]
    by_cases le : width ≤ s.rest.length
    · rw [Nat.min_eq_left le]
    · rw [Nat.min_eq_right (by omega),List.drop_length,List.drop_eq_nil_of_le (by omega)]
  have take : s.rest.take (s.rest.take width).length = s.rest.take width := by
    rw [List.length_take]
    by_cases le : width ≤ s.rest.length
    · rw [Nat.min_eq_left le]
    · rw [Nat.min_eq_right (by omega),List.take_length,List.take_of_length_le (by omega)]
  have span : s.rest.length - (s.rest.drop width).length = (s.rest.take width).length := by
    rw [List.length_drop,List.length_take]
    omega
  simp only [span, drop, take, eq_self, true_and]
  rw [split]
  have h := size (s.rest.take width)
  have len := List.length_take (i:=width) (l:=s.rest)
  by_cases stopped : (scan (s.rest.take width)).count < (s.rest.take width).length
  · simp only [stopped, true_or, ite_true]
    simp
    omega
  by_cases endOfInput : s.rest.length ≤ width
  · simp only [stopped, endOfInput, or_true, ite_true, ite_false,
               List.drop_eq_nil_of_le endOfInput]
    simp [scan,cat]
    omega
  · simp only [stopped, endOfInput, or_self, ite_false]
    simp [cat,Nat.add_assoc,Bool.and_assoc]
    omega

theorem client (xs : List UInt8) {step : Cursor → Option (Edge Cursor)}
    (law : Provides (contract (scan xs) 16) step) :
    ∃ t k, Trace (contract (scan xs) 16) step ⟨xs,⟨0,true⟩⟩ t k ∧
      t.acc = scan xs ∧ k ≤ 3*(scan xs).count + 18 := by
  obtain ⟨t,k,tr,post,limit⟩ := complete law ⟨xs,⟨0,true⟩⟩ (by simp [contract,cat])
  exact ⟨t,k,tr,post,by simpa [contract,Nat.add_assoc] using limit⟩

example (xs : List UInt8) := client xs (supplies _ 16 1 (by decide) (by decide))
example (xs : List UInt8) := client xs (supplies _ 16 16 (by decide) (by decide))

example : ¬ Provides (contract (scan [34,65]) 1) (issue 16) := by
  intro h
  obtain ⟨e,he,accept⟩ := h ⟨[34,65],⟨0,true⟩⟩ (by simp [contract,cat])
  simp [issue] at he
  subst e
  simp [Accept, contract, Use.measure] at accept

-- The result alone is correct. The claimed zero-read exit is impossible.
example : ¬ Provides (contract (scan [65,34]) 16)
    (fun _ => some ⟨⟨[],⟨1,true⟩⟩,true,⟨1,0,0⟩⟩) := by
  intro h
  obtain ⟨e,he,accept⟩ := h ⟨[65,34],⟨0,true⟩⟩ (by simp [contract,cat])
  cases he
  have hreads : 2 ≤ 0 := accept.1.2.2.2.1
  contradiction

-- Reading the first byte cannot establish the following stop.
example : ¬ Accept (contract (scan [65,34]) 16)
    ⟨[65,34],⟨0,true⟩⟩ ⟨⟨[34],⟨1,true⟩⟩,true,⟨1,1,0⟩⟩ := by
  intro h
  have bad : 1 < 1 := h.1.2.2.2.2.2 (by decide)
  contradiction

-- Two reads of a two-byte chunk under a two-byte grant cost four
-- byte tickets. Only two bytes leave the remaining input.
example : Accept (contract (scan [65,34]) 2)
    ⟨[65,34],⟨0,true⟩⟩
    ⟨⟨[],⟨1,true⟩⟩,true,Use.measure [.work 1,.read ⟨0,2⟩,.read ⟨0,2⟩]⟩ := by
  unfold Accept
  simp only [contract, Use.measure, Price.charge, ite_true]
  decide +kernel

-- A continuing chunk may never skip a delimiter, even when the
-- following byte is the same delimiter and the final answer agrees.
example : ¬ Accept (contract (scan [65,65,34,34]) 16)
    ⟨[65,65,34,34],⟨0,true⟩⟩ ⟨⟨[34],⟨2,true⟩⟩,false,⟨1,3,0⟩⟩ := by
  intro h
  have bad : 2 = 0 + 3 := h.1.2.2.2.2.2
  contradiction

example : ¬ Provides (contract (scan []) 16) (fun _ => none) := by
  intro h
  obtain ⟨_,bad,_⟩ := h ⟨[],⟨0,true⟩⟩ (by simp [contract,cat])
  contradiction

-- n retries before each of n bytes require at least n*(n+1) tickets.
example (n : Nat) (big : 6 ≤ n) : 3*n+18 < n*(n+1) := by
  have := Nat.mul_le_mul_left n (show 7 ≤ n+1 by omega)
  omega

#print axioms Use.complete
#print axioms supplies
#print axioms client
end Prefix
