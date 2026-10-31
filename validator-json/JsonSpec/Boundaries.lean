import JsonSpec.Sanity

/-! [observed] Acceptance at the inclusive profile boundaries, checked in the kernel.
-- @ref LLP 0002.003.002#3-decisions — J4: sanity on both sides of each limit.
-/
namespace JsonSpec

set_option maxRecDepth 100000
set_option maxHeartbeats 20000000

theorem minSigned : parse "-9223372036854775808".toUTF8 =
    some [.number 0 20 .signed] := by decide +kernel

theorem maxSigned : parse "9223372036854775807".toUTF8 =
    some [.number 0 19 .signed] := by decide +kernel

theorem maxUnsigned : parse "18446744073709551615".toUTF8 =
    some [.number 0 20 .unsigned] := by decide +kernel

theorem aboveDblMax : parse "1.7976931348623158e308".toUTF8 =
    some [.number 0 22 .decimal] := by decide +kernel

/-- [observed] The greatest multiple of 10^-6 strictly below the midpoint.
There is no greatest exact decimal below a strict real threshold. -/
theorem belowMidpoint : parse ((toString (overflowMidpoint - 1) ++ ".999999").toUTF8) =
    some [.number 0 316 .decimal] := by decide +kernel

theorem atMidpoint : parse ((toString overflowMidpoint ++ ".0").toUTF8) = none := by
  decide +kernel

/-- [observed] The size guard disappears for every size at or below the cap.
The remaining expression is exactly the reviewed UTF-8 and document grammar. -/
theorem parse_of_size_le (b : ByteArray) (h : b.size ≤ maxBytes) :
    parse b = (do
      let bs := b.data.toList
      if !Validator.Utf8.Spec.valid (bs.map (fun x => BitVec.ofNat 8 x.toNat)) then none else do
        let (ts, c) ← value b.size maxDepth ⟨bs, 0⟩
        if (ws c).rest.isEmpty then some ts else none) := by
  simp only [parse, show ¬b.size > maxBytes by omega, ↓reduceIte]

theorem parse_at_maxBytes (b : ByteArray) (h : b.size = maxBytes) :
    parse b = (do
      let bs := b.data.toList
      if !Validator.Utf8.Spec.valid (bs.map (fun x => BitVec.ofNat 8 x.toNat)) then none else do
        let (ts, c) ← value b.size maxDepth ⟨bs, 0⟩
        if (ws c).rest.isEmpty then some ts else none) :=
  parse_of_size_le b (Nat.le_of_eq h)

/-- [observed] One array wrapper preserves a successful inner parse and its tape. -/
theorem array_wrap (n d i j : Nat) (inner tail : Bytes) (ts : Tape)
    (hws : ws ⟨inner, i + 1⟩ = ⟨inner, i + 1⟩)
    (hc : inner.head? ≠ some 93)
    (h : value n d ⟨inner, i + 1⟩ = some (ts, ⟨93 :: tail, j⟩)) :
    value n (d + 1) ⟨91 :: inner, i⟩ =
      some (.arrayOpen :: ts ++ [.arrayClose], ⟨tail, j + 1⟩) := by
  rw [value]
  simp only [ws] at hws
  simp [ws, skipSpace, whitespace, byte, separated, hws, hc, h]

/-- [observed] General acceptance counterpart of `tooDeepPrefix`.
`inner` may itself contain containers. Its parser runs at the remaining depth,
with every outer closer still present; numeric spans therefore keep their offsets. -/
theorem array_prefix (k n d i j : Nat) (inner tail : Bytes) (ts : Tape)
    (hws : ∀ rest offset, ws ⟨inner ++ rest, offset⟩ = ⟨inner ++ rest, offset⟩)
    (hc : ∀ rest, (inner ++ rest).head? ≠ some 93)
    (h : value n d ⟨inner ++ List.replicate k 93 ++ tail, i + k⟩ =
      some (ts, ⟨List.replicate k 93 ++ tail, j⟩)) :
    value n (d + k)
      ⟨List.replicate k 91 ++ inner ++ List.replicate k 93 ++ tail, i⟩ =
      some (List.replicate k .arrayOpen ++ ts ++ List.replicate k .arrayClose,
        ⟨tail, j + k⟩) := by
  induction k generalizing i tail with
  | zero => simpa using h
  | succ k ih =>
    have hb : value n d ⟨inner ++ List.replicate k 93 ++ (93 :: tail), (i + 1) + k⟩ =
        some (ts, ⟨List.replicate k 93 ++ (93 :: tail), j⟩) := by
      simpa [List.replicate_succ', List.append_assoc, Nat.add_assoc,
        Nat.add_comm, Nat.add_left_comm] using h
    have hv := ih (i + 1) (93 :: tail) hb
    have hwspace : ws ⟨List.replicate k 91 ++ inner ++
        List.replicate k 93 ++ (93 :: tail), i + 1⟩ =
        ⟨List.replicate k 91 ++ inner ++ List.replicate k 93 ++ (93 :: tail), i + 1⟩ := by
      cases k with
      | zero => simpa [List.append_assoc] using hws (93 :: tail) (i + 1)
      | succ k => simp [List.replicate_succ, ws, skipSpace, whitespace]
    have hh : (List.replicate k 91 ++ inner ++
        List.replicate k 93 ++ (93 :: tail)).head? ≠ some 93 := by
      cases k with
      | zero => simpa using hc (93 :: tail)
      | succ k => simp [List.replicate_succ]
    have hw := array_wrap n (d + k) i (j + k)
      (List.replicate k 91 ++ inner ++ List.replicate k 93 ++ (93 :: tail)) tail
      (List.replicate k .arrayOpen ++ ts ++ List.replicate k .arrayClose) hwspace hh hv
    rw [List.replicate_succ (a := (91 : UInt8)),
      List.replicate_succ' (a := (93 : UInt8)),
      List.replicate_succ (a := Event.arrayOpen),
      List.replicate_succ' (a := Event.arrayClose)]
    simpa only [List.append_assoc, List.cons_append, List.nil_append, Nat.add_assoc] using hw

theorem utf8_of_ascii (bs : Bytes)
    (h : ∀ b ∈ bs, BitVec.ofNat 8 b.toNat ≤ 127#8) :
    Validator.Utf8.Spec.valid (bs.map (fun b => BitVec.ofNat 8 b.toNat)) = true := by
  induction bs with
  | nil => rfl
  | cons b bs ih =>
    simp only [List.map]
    rw [Validator.Utf8.Spec.valid.eq_def]
    dsimp only
    split
    · exact ih (fun x hx => h x (by simp [hx]))
    · rename_i hn
      exact False.elim (hn (h b (by simp)))

theorem parse_eq_some_of_value (b : ByteArray) (ts : Tape) (j : Nat)
    (hs : b.size ≤ maxBytes)
    (hu : Validator.Utf8.Spec.valid (b.data.toList.map (fun x => BitVec.ofNat 8 x.toNat)) = true)
    (hv : value b.size maxDepth ⟨b.data.toList, 0⟩ = some (ts, ⟨[], j⟩)) :
    parse b = some ts := by
  simp only [parse, show ¬b.size > maxBytes by omega, hu, hv, ws, skipSpace,
    Bool.not_true, Bool.false_eq_true, ↓reduceIte, Bind.bind, Option.bind, List.isEmpty]

theorem zero_before_close (n d i : Nat) (tail : Bytes) :
    value n d ⟨48 :: 93 :: tail, i⟩ =
      some ([.number i (i + 1) .signed], ⟨93 :: tail, i + 1⟩) := by
  have hz : digitsLE [48] (decimalDigits (2^63 - 1)) = true := by decide +kernel
  rw [value.eq_def]
  simp [number, ws, skipSpace, whitespace, byte, hz]

theorem empty_array_value (n d i : Nat) (tail : Bytes) :
    value n (d + 1) ⟨91 :: 93 :: tail, i⟩ =
      some ([.arrayOpen, .arrayClose], ⟨tail, i + 2⟩) := by
  simp [value, separated, byte, ws, skipSpace, whitespace, Nat.add_assoc]

theorem empty_object_value (n d i : Nat) (tail : Bytes) :
    value n (d + 1) ⟨123 :: 125 :: tail, i⟩ =
      some ([.objectOpen, .objectClose], ⟨tail, i + 2⟩) := by
  simp [value, separated, byte, ws, skipSpace, whitespace, Nat.add_assoc]

theorem depth1024 : parse (nestedArray 1024) = some
    (List.replicate 1024 .arrayOpen ++ [.number 1024 1025 .signed] ++
      List.replicate 1024 .arrayClose) := by
  apply parse_eq_some_of_value _ _ 2049
  · decide +kernel
  · apply utf8_of_ascii
    intro b hb
    simp only [nestedArray, List.toList_toArray, List.mem_append,
      List.mem_replicate, List.mem_cons, List.not_mem_nil, or_false] at hb
    rcases hb with (⟨_, rfl⟩ | rfl) | ⟨_, rfl⟩ <;> decide +kernel
  · have h := array_prefix 1024 (nestedArray 1024).size 0 0 1025 [48] []
      [.number 1024 1025 .signed]
      (by intros; rfl) (by intros; simp)
      (zero_before_close _ 0 1024 (List.replicate 1023 93))
    simpa only [maxDepth, nestedArray, List.toList_toArray, List.append_nil,
      Nat.zero_add, Nat.reduceAdd] using h

theorem emptyDepth1024 : parse (nestedEmptyArray 1024) = some
    (List.replicate 1024 .arrayOpen ++ List.replicate 1024 .arrayClose) := by
  apply parse_eq_some_of_value _ _ 2048
  · decide +kernel
  · apply utf8_of_ascii
    intro b hb
    simp only [nestedEmptyArray, List.toList_toArray, List.mem_append,
      List.mem_replicate] at hb
    rcases hb with ⟨_, rfl⟩ | ⟨_, rfl⟩ <;> decide +kernel
  · have h := array_prefix 1023 (nestedEmptyArray 1024).size 1 0 1025 [91, 93] []
      [.arrayOpen, .arrayClose]
      (by intros; rfl) (by intros; simp)
      (empty_array_value _ 0 1023 (List.replicate 1023 93))
    change value _ 1024 ⟨List.replicate 1024 91 ++ List.replicate 1024 93, 0⟩ = _
    rw [show (1024 : Nat) = 1023 + 1 from rfl,
      List.replicate_succ' (a := (91 : UInt8)),
      List.replicate_succ' (a := Event.arrayOpen),
      List.replicate_succ (n := 1023) (a := (93 : UInt8)),
      List.replicate_succ (n := 1023) (a := Event.arrayClose)]
    simpa only [Nat.zero_add, Nat.reduceAdd, List.append_assoc, List.cons_append,
      List.nil_append, List.append_nil] using h

def nestedEmptyObject (n : Nat) : ByteArray :=
  ⟨(List.replicate n (91 : UInt8) ++ [123, 125] ++ List.replicate n 93).toArray⟩

theorem mixedDepth1024 : parse (nestedEmptyObject 1023) = some
    (List.replicate 1023 .arrayOpen ++ [.objectOpen, .objectClose] ++
      List.replicate 1023 .arrayClose) := by
  apply parse_eq_some_of_value _ _ 2048
  · decide +kernel
  · apply utf8_of_ascii
    intro b hb
    simp only [nestedEmptyObject, List.toList_toArray, List.mem_append,
      List.mem_replicate, List.mem_cons, List.not_mem_nil, or_false] at hb
    rcases hb with (⟨_, rfl⟩ | (rfl | rfl)) | ⟨_, rfl⟩ <;> decide +kernel
  · have h := array_prefix 1023 (nestedEmptyObject 1023).size 1 0 1025 [123, 125] []
      [.objectOpen, .objectClose]
      (by intros; rfl) (by intros; simp)
      (empty_object_value _ 0 1023 (List.replicate 1023 93))
    simpa only [maxDepth, nestedEmptyObject, List.toList_toArray, List.append_nil,
      Nat.zero_add, Nat.reduceAdd] using h

#print axioms utf8_of_ascii
#print axioms parse_eq_some_of_value
#print axioms zero_before_close
#print axioms empty_array_value
#print axioms empty_object_value
#print axioms depth1024
#print axioms emptyDepth1024
#print axioms mixedDepth1024
#print axioms array_wrap
#print axioms array_prefix
#print axioms minSigned
#print axioms maxSigned
#print axioms maxUnsigned
#print axioms belowMidpoint
#print axioms atMidpoint
#print axioms aboveDblMax
#print axioms parse_of_size_le
#print axioms parse_at_maxBytes

end JsonSpec
