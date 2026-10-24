import Validator.Utf8.Automaton

/-!
[inferred] The proof-only DFA is related to the direct row-consuming spec.
No transition table is added to the trusted definition.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect algorithm to independent spec.
-/
namespace Validator.Utf8

abbrev row3 (a b : Class) : Bool :=
  (a == 6 && b == 3) || ((a == 7 || a == 9) && contClass b) ||
    (a == 8 && (b == 1 || b == 2))
abbrev row4 (a b : Class) : Bool :=
  (a == 10 && (b == 2 || b == 3)) || (a == 11 && contClass b) ||
    (a == 12 && b == 1)

def grammar : List Class → Bool
  | [] => true
  | a :: rest =>
    if a == 0 then grammar rest else
    match rest with
    | [] => false
    | b :: rest =>
      if a == 5 && contClass b then grammar rest else
      match rest with
      | [] => false
      | c :: rest =>
        if row3 a b && contClass c then grammar rest else
        match rest with
        | [] => false
        | d :: rest =>
          if row4 a b && contClass c && contClass d then grammar rest else false

set_option maxRecDepth 4096
set_option maxHeartbeats 4000000

theorem repr_ascii : ∀ a : Class, (reprByte a ≤ 0x7f) ↔ (a == 0) = true := by decide
theorem repr_cont : ∀ a : Class, Spec.continuation (reprByte a) = contClass a := by decide
theorem repr_lead2 : ∀ a : Class, Spec.between 0xc2 0xdf (reprByte a) = (a == 5) := by decide

theorem repr_row3 : ∀ a b : Class,
    ((reprByte a == 0xe0 && Spec.between 0xa0 0xbf (reprByte b)) ||
      (Spec.between 0xe1 0xec (reprByte a) && contClass b) ||
      (reprByte a == 0xed && Spec.between 0x80 0x9f (reprByte b)) ||
      (Spec.between 0xee 0xef (reprByte a) && contClass b)) = row3 a b := by
  simp only [← repr_cont]
  decide

theorem repr_row4 : ∀ a b : Class,
    ((reprByte a == 0xf0 && Spec.between 0x90 0xbf (reprByte b)) ||
      (Spec.between 0xf1 0xf3 (reprByte a) && contClass b) ||
      (reprByte a == 0xf4 && Spec.between 0x80 0x8f (reprByte b))) = row4 a b := by
  simp only [← repr_cont]
  decide

theorem grammar_spec (bs : List Class) : grammar bs = classValid bs := by
  cases bs with
  | nil => rfl
  | cons a rest =>
    have i1 := grammar_spec rest
    cases rest with
    | nil => simp only [grammar, classValid, List.map, Spec.valid, repr_ascii]
    | cons b rest =>
      have i2 := grammar_spec rest
      cases rest with
      | nil =>
        simp only [classValid, List.map] at *
        simp only [grammar, Spec.valid, repr_ascii, repr_lead2, repr_cont]
      | cons c rest =>
        have i3 := grammar_spec rest
        cases rest with
        | nil =>
          simp only [classValid, List.map] at *
          simp only [grammar, Spec.valid, repr_ascii, repr_lead2, repr_cont, repr_row3]
        | cons d rest =>
          have i4 := grammar_spec rest
          simp only [classValid, List.map] at *
          simp only [grammar, Spec.valid, repr_ascii, repr_lead2, repr_cont, repr_row3,
            repr_row4, i1, i2, i3, i4]
termination_by bs.length

@[simp] theorem run_bad (bs : List Class) : run 8 bs = false := by
  cases bs <;> simp [run_cons, transition]

/-- [inferred] Invalid leads are rejected one byte late by lookup4; both the
pending-invalid and absorbing-reject phases reject every suffix. -/
def normalize (q : Phase) : Phase := if q == 8 then 9 else q

theorem run_normalize (q : Phase) (bs : List Class) : run (normalize q) bs = run q bs := by
  by_cases h : q = 8
  · subst q; simp [normalize]
  · simp [normalize, h]

theorem short1 : ∀ a : Class, run 0 [a] = grammar [a] := by decide
theorem short2 : ∀ a b : Class, run 0 [a,b] = grammar [a,b] := by decide
theorem short3 : ∀ a b c : Class, run 0 [a,b,c] = grammar [a,b,c] := by decide

set_option maxRecDepth 100000
set_option maxHeartbeats 0

theorem four_tags : ∀ a b c d : Class,
    normalize (feed 0 [a,b,c,d]) =
    (if a == 0 then normalize (feed 0 [b,c,d]) else
      if a == 5 && contClass b then normalize (feed 0 [c,d]) else
      if row3 a b && contClass c then normalize (transition 0 d) else
      if row4 a b && contClass c && contClass d then 0 else 9) := by decide

theorem run_if (c : Bool) (q r : Phase) (bs : List Class) :
    run (if c then q else r) bs = (if c then run q bs else run r bs) := by
  cases c <;> rfl

theorem run_four (a b c d : Class) (rest : List Class) :
    run 0 (a::b::c::d::rest) =
    (if a == 0 then run 0 (b::c::d::rest) else
      if a == 5 && contClass b then run 0 (c::d::rest) else
      if row3 a b && contClass c then run 0 (d::rest) else
      if row4 a b && contClass c && contClass d then run 0 rest else false) := by
  have h := congrArg (fun q => run q rest) (four_tags a b c d)
  simp only [run_if, run_normalize, run_reject] at h
  exact h

theorem run_grammar (bs : List Class) : run 0 bs = grammar bs := by
  cases bs with
  | nil => rfl
  | cons a rest =>
    have i1 := run_grammar rest
    cases rest with
    | nil => exact short1 a
    | cons b rest =>
      have i2 := run_grammar rest
      cases rest with
      | nil => exact short2 a b
      | cons c rest =>
        have i3 := run_grammar rest
        cases rest with
        | nil => exact short3 a b c
        | cons d rest =>
          have i4 := run_grammar rest
          rw [run_four]
          change _ = (if a == 0 then grammar (b::c::d::rest) else
            if a == 5 && contClass b then grammar (c::d::rest) else
            if row3 a b && contClass c then grammar (d::rest) else
            if row4 a b && contClass c && contClass d then grammar rest else false)
          rw [i1, i2, i3, i4]
termination_by bs.length


theorem feed_append (q : Phase) (bs cs : List Class) : feed q (bs ++ cs) = feed (feed q bs) cs := by
  induction bs generalizing q with
  | nil => rfl
  | cons b bs ih => exact ih (transition q b)

theorem zero_eof : ∀ q : Phase, (transition q 0 == 0) = (q == 0) := by decide

theorem run_zeros (q : Phase) (n : Nat) : run q (List.replicate n 0) = (q == 0) := by
  induction n generalizing q with
  | zero => rfl
  | succ n ih =>
    rw [List.replicate_succ, run_cons, ih, zero_eof]

theorem run_append_zeros (q : Phase) (bs : List Class) (n : Nat) :
    run q (bs ++ List.replicate n 0) = run q bs := by
  change (feed q (bs ++ List.replicate n 0) == 0) = _
  rw [feed_append]
  exact run_zeros (feed q bs) n

end Validator.Utf8

