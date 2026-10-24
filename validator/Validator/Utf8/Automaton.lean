import Validator.Utf8.Classes

/-!
[inferred] A proof-only DFA: 0 boundary; 1/2/3 continuations remaining;
4 E0, 5 ED, 6 F0, 7 F4 restricted second byte; 8 invalid lead awaiting
its inevitable error; 9 absorbing rejection. The delay in 8 matches lookup4.
-- @ref LLP 0002.003#113-s1-the-crux — local finite obligations, kernel checked.
-/
namespace Validator.Utf8
open Showcase
abbrev Phase := Fin 10

def contClass (b : Class) : Bool := 1 ≤ b.val && b.val ≤ 3

def transition (q : Phase) (b : Class) : Phase :=
  if q == 0 then
    if b == 0 then 0 else if b == 5 then 1 else
    if b == 6 then 4 else if b == 7 || b == 9 then 2 else
    if b == 8 then 5 else if b == 10 then 6 else
    if b == 11 then 3 else if b == 12 then 7 else
    if b == 4 || b == 13 then 8 else 9
  else if q == 1 then if contClass b then 0 else 9
  else if q == 2 then if contClass b then 1 else 9
  else if q == 3 then if contClass b then 2 else 9
  else if q == 4 then if b == 3 then 1 else 9
  else if q == 5 then if b == 1 || b == 2 then 1 else 9
  else if q == 6 then if b == 2 || b == 3 then 2 else 9
  else if q == 7 then if b == 1 then 2 else 9
  else 9

def feed : Phase → List Class → Phase
  | q, [] => q
  | q, b :: bs => feed (transition q b) bs

def run (q : Phase) (bs : List Class) : Bool := feed q bs == 0

set_option maxRecDepth 100000
set_option maxHeartbeats 0

def firstMask (b : Class) : Byte :=
  BitVec.ofNat 8 (#[2,128,128,128,33,1,5,1,17,1,65,1,9,73][b.val]!)
def secondMask (b : Class) : Byte :=
  BitVec.ofNat 8 (#[1,230,174,186,1,1,1,1,1,1,1,1,1,1][b.val]!)

theorem first_masks : ∀ b, firstBits (reprByte b) = firstMask b := by decide
theorem second_masks : ∀ b, secondBits (reprByte b) = secondMask b := by decide

theorem local_eof : ∀ (q : Phase) (p3 p2 p1 : Class),
    feed q [p3,p2,p1] ≠ 9 →
    clean p3 p2 p1 = (feed q [p3,p2,p1] == 0) := by decide

theorem local_step : ∀ (q : Phase) (p3 p2 p1 : Class),
    feed q [p3,p2,p1] ≠ 9 → ∀ b : Class,
    (errorClass p3 p2 p1 b == 0) = (transition (feed q [p3,p2,p1]) b != 9) := by
  simp only [errorClass, specialClass, first_masks, second_masks]
  decide

@[simp] theorem transition_reject (b : Class) : transition 9 b = 9 := rfl
@[simp] theorem run_nil (q : Phase) : run q [] = (q == 0) := rfl
@[simp] theorem run_cons (q : Phase) (b : Class) (bs : List Class) :
    run q (b::bs) = run (transition q b) bs := rfl
@[simp] theorem run_reject (bs : List Class) : run 9 bs = false := by
  induction bs with
  | nil => rfl
  | cons b bs ih => simpa using ih

/-- [inferred] The invariant contains only three preceding classes. Its
witness is the DFA state before those classes, so shifting it is definitional. -/
theorem scan_run (bs : List Class) (q : Phase) (p3 p2 p1 : Class)
    (h : feed q [p3,p2,p1] ≠ 9) :
    scan p3 p2 p1 bs = run (feed q [p3,p2,p1]) bs := by
  induction bs generalizing q p3 p2 p1 with
  | nil => exact local_eof q p3 p2 p1 h
  | cons b bs ih =>
    rw [scan, local_step q p3 p2 p1 h b, run_cons]
    by_cases hn : transition (feed q [p3,p2,p1]) b = 9
    · simp [hn]
    · have he : feed (transition q p3) [p2,p1,b] =
          transition (feed q [p3,p2,p1]) b := rfl
      rw [show (transition (feed q [p3,p2,p1]) b != 9) = true by simp [hn]]
      simp only [Bool.true_and]
      rw [ih (transition q p3) p2 p1 b (by rwa [he]), he]

end Validator.Utf8
