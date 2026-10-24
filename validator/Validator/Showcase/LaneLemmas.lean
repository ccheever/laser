import Validator.Showcase.Fragment

/-!
[inferred] Reusable layer investment: packing, lanes, comparison masks, SHRN
and CTZ. No lexer-specific predicates occur in this module.
-- @ref LLP 0002.003#2-the-precedents-and-the-route-they-point-to — proved primitives.
-/
namespace Validator.Showcase

theorem pack_extract (w n : Nat) (f : Nat → BitVec w) (i : Nat) (hi : i < n) :
    (pack w n f).extractLsb' (w*i) w = f i := by
  induction n with
  | zero => omega
  | succ n ih =>
    simp only [pack, BitVec.extractLsb'_cast]
    by_cases h : i < n
    · have hm := Nat.mul_le_mul_left w (show i+1 ≤ n by omega)
      rw [BitVec.extractLsb'_append_eq_of_add_le (by simpa [Nat.mul_add, Nat.mul_comm, Nat.add_comm] using hm)]
      exact ih h
    · have e : i = n := by omega
      subst i
      rw [Nat.mul_comm w n, BitVec.extractLsb'_append_eq_left]

@[simp] theorem lane_pack (f : Nat → Byte) (i : Nat) (hi : i < 16) :
    lane (pack 8 16 f) i = f i := pack_extract 8 16 f i hi

@[simp] theorem lane_splat (b : Byte) (i : Nat) (hi : i < 16) :
    lane (splat b) i = b := lane_pack _ _ hi
@[simp] theorem lane_zip (f : Byte → Byte → Byte) (a b : V128) (i : Nat) (hi : i < 16) :
    lane (zipBytes f a b) i = f (lane a i) (lane b i) := lane_pack _ _ hi

@[simp] theorem lane_or (a b : V128) (i : Nat) :
    lane (a ||| b) i = lane a i ||| lane b i := BitVec.extractLsb'_or
@[simp] theorem lane_and (a b : V128) (i : Nat) :
    lane (a &&& b) i = lane a i &&& lane b i := BitVec.extractLsb'_and
@[simp] theorem lane_not (a : V128) (i : Nat) (hi : i < 16) :
    lane (~~~a) i = ~~~lane a i := by
  apply BitVec.eq_of_getLsbD_eq
  intro j hj
  simp [lane, show 8*i+j < 128 by omega, hj]

@[simp] theorem truth_or (a b : Bool) : truthByte a ||| truthByte b = truthByte (a || b) := by
  cases a <;> cases b <;> decide
@[simp] theorem truth_and (a b : Bool) : truthByte a &&& truthByte b = truthByte (a && b) := by
  cases a <;> cases b <;> decide
@[simp] theorem truth_not (a : Bool) : ~~~truthByte a = truthByte (!a) := by
  cases a <;> decide

theorem pack_bits (w n : Nat) (hw : 0 < w) (f : Nat → BitVec w) (j : Nat)
    (hj : j < n*w) : (pack w n f).getLsbD j = (f (j/w)).getLsbD (j%w) := by
  have h := pack_extract w n f (j/w) (by exact (Nat.div_lt_iff_lt_mul hw).2 (by simpa [Nat.mul_comm] using hj))
  have hb := congrArg (fun b => b.getLsbD (j%w)) h
  simpa [BitVec.getLsbD_extractLsb', Nat.mod_lt _ hw,
    Nat.div_add_mod j w] using hb

theorem pack_congr (w n : Nat) (f g : Nat → BitVec w)
    (h : ∀ i, i < n → f i = g i) : pack w n f = pack w n g := by
  induction n with
  | zero => rfl
  | succ n ih => simp only [pack, h n (by omega), ih (fun i hi => h i (by omega))]

theorem shrn_truth (v : V128) (f : Nat → Bool)
    (h : ∀ i, i < 16 → lane v i = truthByte (f i)) :
    shrn4 v = pack 4 16 (fun i => if f i then 15#4 else 0#4) := by
  apply pack_congr
  intro i hi
  rw [h i hi]
  cases hf : f i <;> simp only [truthByte, Bool.false_eq_true, ↓reduceIte]
  all_goals split <;> decide


/-- [inferred] CTZ is characterized by a first set bit, or by the width when zero. -/
theorem ctz_characterization (x : U64) (k : Nat) (hk : k ≤ 64)
    (before : ∀ j, j < k → x.getLsbD j = false)
    (boundary : k < 64 → x.getLsbD k = true) : x.ctz.toNat = k := by
  have hc : x.ctz.toNat ≤ 64 := BitVec.clz_le
  have upper : x.ctz.toNat ≤ k := by
    by_cases h : x.ctz.toNat ≤ k
    · exact h
    · have hf := BitVec.getLsbD_false_of_lt_ctz (x := x) (i := k) (by omega)
      have ht := boundary (by omega)
      simp_all
  have lower : k ≤ x.ctz.toNat := by
    by_cases h : k ≤ x.ctz.toNat
    · exact h
    · have hn : x ≠ 0 := BitVec.ctz_lt_iff_ne_zero.mp (by
        change x.ctz.toNat < 64
        omega)
      have ht := BitVec.getLsbD_true_ctz_of_ne_zero hn
      have hf := before x.ctz.toNat (by omega)
      simp_all
  omega

def boundaryMask (keep : Nat → Bool) : U64 :=
  pack 4 16 (fun i => if keep i then 0#4 else 15#4)

theorem boundaryMask_bits (keep : Nat → Bool) (j : Nat) (hj : j < 64) :
    (boundaryMask keep).getLsbD j = !(keep (j/4)) := by
  rw [boundaryMask, pack_bits 4 16 (by decide) _ j hj]
  have hm : j%4 = 0 ∨ j%4 = 1 ∨ j%4 = 2 ∨ j%4 = 3 := by omega
  rcases hm with h | h | h | h <;> cases keep (j/4) <;> simp [h]

theorem mask_distance (keep : Nat → Bool) (k : Nat) (hk : k ≤ 16)
    (before : ∀ j, j < k → keep j = true)
    (boundary : k < 16 → keep k = false) :
    ((boundaryMask keep).ctz >>> 2).toNat = k := by
  have hc : (boundaryMask keep).ctz.toNat = 4*k := by
    apply ctz_characterization _ _ (by omega)
    · intro j hj
      rw [boundaryMask_bits _ _ (by omega), before (j/4) (by omega)]
      rfl
    · intro h
      rw [boundaryMask_bits _ _ h, show 4*k/4 = k by omega, boundary (by omega)]
      rfl
  simp [BitVec.toNat_ushiftRight, hc, Nat.shiftRight_eq_div_pow]

/-- [inferred] The core's memory load exposes exactly its addressed byte lanes. -/
theorem readLE_byte (m : Mem) (a : Addr) (n i : Nat) (hi : i < n) :
    (m.readLE a n).extractLsb' (8*i) 8 = m (a + BitVec.ofNat 64 i) := by
  induction n generalizing a i with
  | zero => omega
  | succ n ih =>
    simp only [Mem.readLE, BitVec.extractLsb'_cast]
    cases i with
    | zero => simp [BitVec.extractLsb'_append_eq_right]
    | succ i =>
      rw [BitVec.extractLsb'_append_eq_of_le (by omega)]
      have he : 8*(i+1)-8 = 8*i := by omega
      rw [he, ih (a+1) i (by omega)]
      congr 1
      simp [Nat.add_comm i 1, BitVec.ofNat_add, BitVec.add_assoc]

@[simp] theorem lane_load (m : Mem) (a : Addr) (i : Nat) (hi : i < 16) :
    lane (m.readLE a 16) i = m (a + BitVec.ofNat 64 i) := readLE_byte m a 16 i hi


theorem vector_distance (v : V128) (keep : Nat → Bool) (k : Nat)
    (lanes : ∀ i, i < 16 → lane v i = truthByte (keep i))
    (hk : k ≤ 16) (before : ∀ i, i < k → keep i = true)
    (boundary : k < 16 → keep k = false) :
    ((shrn4 (~~~v)).ctz >>> 2).toNat = k := by
  have hm : shrn4 (~~~v) = boundaryMask keep := by
    rw [shrn_truth (~~~v) (fun i => !keep i) (by
      intro i hi; rw [lane_not _ _ hi, lanes i hi, truth_not])]
    apply pack_congr
    intro i _
    cases keep i <;> rfl
  rw [hm]
  exact mask_distance keep k hk before boundary
end Validator.Showcase
