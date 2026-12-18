import LaserCheck.MachineResult

-- Recurrence lemmas.
-- For selected loops and population counts.
namespace Laser.Machine

theorem ones_le (n : Nat) (x : Word) : ones n x ≤ n := by
  induction n generalizing x with
  | zero => exact Nat.le_refl _
  | succ n ih =>
    rw [ones, BitVec.toNat_and]
    have h : x.toNat &&& 1 ≤ 1 := Nat.and_le_right
    exact Nat.add_comm n 1 ▸ (Nat.add_le_add h (ih (x >>> 1)))

theorem shifts (x : Word) (a b : Nat) : (x >>> a) >>> b = x >>> (a+b) := by
  apply BitVec.eq_of_toNat_eq
  simp only [BitVec.toNat_ushiftRight, Nat.shiftRight_add]

theorem ones_split (m n : Nat) (x : Word) :
    ones (m+n) x = ones m x + ones n (x >>> m) := by
  induction m generalizing x with
  | zero => simp [ones]
  | succ m ih =>
    rw [Nat.succ_add, ones, ih, ones, shifts, Nat.add_comm 1, Nat.add_assoc]

theorem count_exact (x : Word) : (laneCount x).toNat = ones 8 x := by
  rw [laneCount, BitVec.toNat_ofNat, Nat.mod_eq_of_lt]
  exact Nat.lt_of_le_of_lt (ones_le 8 x) (by decide)

theorem widen_exact (k n : Nat) (h : n < 2^k) :
    (BitVec.ofNat k n).setWidth 64 = BitVec.ofNat 64 n := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_setWidth, BitVec.toNat_ofNat, Nat.mod_eq_of_lt h, BitVec.toNat_ofNat]

theorem ones_low (n : Nat) (x y : Word)
    (h : ∀ i, i < n → x.getLsbD i = y.getLsbD i) : ones n x = ones n y := by
  induction n generalizing x y with
  | zero => rfl
  | succ n ih =>
    have lo : x &&& 1 = y &&& 1 := by
      ext i hi
      cases i with
      | zero =>
        simp only [BitVec.getLsbD_and, ← BitVec.getLsbD_eq_getElem, h 0 (Nat.zero_lt_succ _)]
      | succ i => simp [BitVec.getElem_and]
    have rest : ones n (x >>> 1) = ones n (y >>> 1) := by
      apply ih
      intro i hi
      simp only [BitVec.getLsbD_ushiftRight]
      apply h
      omega
    rw [ones, ones, lo, rest]

theorem sum_exact (w : Nat → Word) (j n : Nat) :
    sumLanes w (.count (.word j)) n = ones (8*n) (w j) := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [sumLanes, ih, Lanes.read, Lanes.read, count_exact, Nat.mul_succ, ones_split (8*n)]
    congr 1
    apply ones_low
    intro i hi
    simp [lane, hi, show i < 64 by omega]

-- @ref LLP 0049.011.002#revision — bound every partial byte sum.
def laneBound : Lanes → Nat
  | .count _ => 8
  | .add x y => laneBound x + laneBound y
  | _ => 255

theorem byte_le (x : Byte) : x.toNat ≤ 255 := by
  have h : x.toNat < 256 := x.isLt
  omega

theorem read_le (w : Nat → Word) (i : Nat) (x : Lanes) :
    (x.read w i).toNat ≤ laneBound x := by
  induction x with
  | count x => rw [Lanes.read, count_exact]; exact ones_le _ _
  | add x y hx hy =>
    rw [Lanes.read, BitVec.toNat_add]
    exact Nat.le_trans (Nat.mod_le ..) (Nat.add_le_add hx hy)
  | _ => exact byte_le _

theorem sum_add_exact (w : Nat → Word) (x y : Lanes) (n : Nat)
    (h : laneBound x + laneBound y < 256) :
    sumLanes w (.add x y) n = sumLanes w x n + sumLanes w y n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    have lt := Nat.lt_of_le_of_lt (Nat.add_le_add (read_le w n x) (read_le w n y)) h
    simp only [sumLanes, ih, Lanes.read, BitVec.toNat_add, Nat.mod_eq_of_lt lt]
    omega

theorem sum_le (w : Nat → Word) (x : Lanes) (n : Nat) : sumLanes w x n ≤ 255*n := by
  induction n with
  | zero => exact Nat.le_refl _
  | succ n ih =>
    rw [sumLanes, Nat.mul_succ]
    exact Nat.add_le_add ih (byte_le _)

theorem pair_exact (w : Nat → Word) (a b : Nat) :
    horizontal w 8 (.count (.word a)) (.count (.word b)) =
    BitVec.ofNat 64 (ones 64 (w a) + ones 64 (w b)) := by
  rw [horizontal, sum_exact, sum_exact, widen_exact]
  have ha := ones_le 64 (w a)
  have hb := ones_le 64 (w b)
  change ones 64 (w a) + ones 64 (w b) < 256
  omega

theorem horizontal16 (w : Nat → Word) (x y : Lanes) :
    horizontal w 16 x y = BitVec.ofNat 64 (sumLanes w x 8 + sumLanes w y 8) := by
  rw [horizontal, widen_exact]
  exact Nat.lt_of_le_of_lt (Nat.add_le_add (sum_le ..) (sum_le ..)) (by decide)

theorem swapMiddle (a b c : Word) : a + (b + c) = b + (a + c) := by
  rw [← BitVec.add_assoc, BitVec.add_comm a b, BitVec.add_assoc]

-- One recurrence for any serialized row width. Quantify the actual
-- update over symbolic words before using the induction hypothesis.
def bitTotal (n : Nat) : List Word → Word
  | [] => 0
  | a::xs => BitVec.ofNat 64 (ones n a) + bitTotal n xs

def lows : List Word → Word
  | [] => 0
  | a::xs => (a &&& 1) + lows xs

theorem bitStep (n : Nat) (xs : List Word) :
    bitTotal (n+1) xs = lows xs + bitTotal n (xs.map (fun a : Word => a >>> 1)) := by
  induction xs with
  | nil => rfl
  | cons a xs ih =>
    simp only [List.map_cons, bitTotal, lows, ones, ih, BitVec.ofNat_add,
      BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.add_assoc, swapMiddle]

def allRows : Nat → (List Word → Prop) → Prop
  | 0, p => p []
  | k+1, p => ∀ x : Word, allRows k (fun rest => p (x::rest))

theorem fromRows (k : Nat) (p : List Word → Prop) (h : allRows k p)
    (xs : List Word) (len : xs.length = k) : p xs := by
  induction k generalizing xs p with
  | zero => simp at len; subst xs; exact h
  | succ k ih =>
    cases xs with
    | nil => contradiction
    | cons a xs => exact ih (fun rest => p (a::rest)) (h a) xs (by simpa using len)

theorem splitState (s : List Word) (k : Nat) (len : s.length = k+1) :
    s = s.take k ++ [s.getD k 0] := by
  induction k generalizing s with
  | zero =>
    obtain ⟨a,rfl⟩ := List.length_eq_one_iff.mp len
    rfl
  | succ k ih =>
    cases s with
    | nil => contradiction
    | cons a xs => exact congrArg (List.cons a) (ih xs (by simpa using len))

theorem count_loop (u : Update) (n : Nat) (s : List Word) (k : Nat)
    (len : s.length = k+1)
    (h : allRows k (fun xs => ∀ t : Word,
      advance u (xs ++ [t]) = xs.map (fun a : Word => a >>> 1) ++ [t + lows xs])) :
    project u n s k = s.getD k 0 + bitTotal n (s.take k) := by
  have run (m : Nat) (xs : List Word) (t : Word) (e : xs.length = k) :
      project u m (xs ++ [t]) k = t + bitTotal m xs := by
    induction m generalizing xs t with
    | zero =>
      have z : ∀ ys, bitTotal 0 ys = 0 := by
        intro ys
        induction ys <;> simp [bitTotal, ones, *]
      rw [project, runSteps, z, ← e]
      simp [List.getD]
    | succ m ih =>
      rw [project, runSteps, fromRows k _ h xs e t, ← project, ih _ _ (by simpa using e),
        bitStep, BitVec.add_assoc]
  conv => lhs; rw [splitState s k len]
  exact run n _ _ (by simp [len])

theorem rev_loop (u : Update) (x : Word) (n : Nat)
    (h : ∀ a t : Word, advance u [a,t] = [a >>> 8, (t <<< 8) ||| (a &&& 255)]) :
    runSteps u n [x,0] = [x >>> (8*n), reverseLanes x n] := by
  have last (k : Nat) (s : List Word) :
      runSteps u (k+1) s = advance u (runSteps u k s) := by
    induction k generalizing s with
    | zero => rfl
    | succ k ih => rw [runSteps, ih]; rfl
  induction n with
  | zero => simp [runSteps, reverseLanes]
  | succ n ih =>
    rw [last, ih, h, reverseLanes, lane_mask, Nat.mul_succ, ← shifts]

theorem rev_exact (u : Update) (x : Word)
    (h : ∀ a t : Word, advance u [a,t] = [a >>> 8, (t <<< 8) ||| (a &&& 255)]) :
    project u 8 [x,0] 1 = reverseLanes x 8 := by
  rw [project, rev_loop u x 8 h]
  rfl

end Laser.Machine

-- Maximum lemmas.
namespace Laser.Machine
theorem below (x : Word) (i : Nat) :
    lane x i < 128 ↔ x.getLsbD (8*i+7) = false := by
  have h : (lane x i).getLsbD 7 = x.getLsbD (8*i+7) := by
    simp only [lane, BitVec.getLsbD_extractLsb', show decide (7 < 8) = true from rfl, Bool.true_and]
  rw [← h, BitVec.getLsbD_succ_last, decide_eq_false_iff_not, Nat.not_le]
  rfl

theorem peak_lt (x : Word) : peak x 8 < 128 ↔ x &&& highMask = 0 := by
  have table : ∀ i : Fin 64, highMask.getLsbD i = true ↔
      i.val = 7 ∨ i.val = 15 ∨ i.val = 23 ∨ i.val = 31 ∨
      i.val = 39 ∨ i.val = 47 ∨ i.val = 55 ∨ i.val = 63 := by decide +kernel
  simp only [peak, larger_lt, below, Nat.reduceMul, Nat.reduceAdd]
  constructor
  · intro h
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    rw [BitVec.getLsbD_and]
    rw [show (0 : Word) = 0#64 from rfl, BitVec.getLsbD_zero]
    cases hbit : highMask.getLsbD i
    · simp
    · have t := (table ⟨i, hi⟩).mp hbit
      dsimp at t
      rcases t with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp only [Bool.and_true] <;> grind
  · intro h
    have hn (i : Nat) (hs : highMask.getLsbD i = true) : x.getLsbD i = false := by
      have ha := congrArg (fun y : Word => y.getLsbD i) h
      rw [BitVec.getLsbD_and, hs, Bool.and_true] at ha
      rw [show (0 : Word) = 0#64 from rfl, BitVec.getLsbD_zero] at ha
      exact ha
    repeat' apply And.intro
    all_goals first | decide | (apply hn; decide)

end Laser.Machine

-- Projection lemmas.
namespace Laser.Machine
-- @ref LLP 0046.032#revision — a D projection must preserve each
-- of the eight little-endian byte observations, including the last.
theorem lane_not (x : Word) (i : Nat) (hi : i < 8) :
    lane (~~~x) i = ~~~(lane x i) := by
  ext j hj
  simp only [lane, BitVec.getElem_not, BitVec.getElem_extractLsb']
  rw [BitVec.getLsbD_eq_getElem (by omega : 8*i+j < 64),
      BitVec.getLsbD_eq_getElem (by omega : 8*i+j < 64), BitVec.getElem_not]

theorem projection (xs : Lanes) (w : Nat → Word) (i : Nat) (hi : i < 8)
    (v : Value) (h : xs.scalar? = some v) : xs.read w i = lane (eval w v) i := by
  induction xs generalizing v with
  | word j => simp [Lanes.scalar?] at h; subst v; rfl
  | count | add | pairs | wide | product => simp [Lanes.scalar?] at h
  | bor x y hx hy | eor x y hx hy | bic x y hx hy =>
    cases a : x.scalar? <;> cases b : y.scalar? <;> simp [Lanes.scalar?, a, b] at h
    subst v
    rw [Lanes.read, hx _ a, hy _ b, eval]
    unfold lane
    first | rw [BitVec.extractLsb'_or] | rw [BitVec.extractLsb'_xor]
          | rw [BitVec.extractLsb'_and]; congr 1; exact (lane_not _ i hi).symm

end Laser.Machine

-- Packed lemmas.
namespace Laser.Machine

-- @ref LLP 0049.012.000#revision — compare at an arbitrary byte.
theorem lane_pack (f : Nat → Byte) (i : Nat) (h : i < 8) :
    lane (pack f) i = f i := by
  have step (n : Nat) (lt : i < n) :
      (joinBytes f n).extractLsb' (8*i) 8 = f i := by
    induction n with
    | zero => omega
    | succ k ih =>
      rw [joinBytes, BitVec.extractLsb'_cast]
      by_cases last : i = k
      · subst i
        exact BitVec.extractLsb'_append_eq_left
      · rw [BitVec.extractLsb'_append_eq_of_add_le (by omega : 8*i+8 ≤ 8*k), ih (by omega)]
  exact step 8 h

theorem by_lane (x y : Word) (h : ∀ i, i < 8 → lane x i = lane y i) :
    x = y := by
  apply BitVec.eq_of_getLsbD_eq
  intro j hj
  have eq := congrArg (fun b : Byte => b.getLsbD (j%8)) (h (j/8) (by omega))
  simpa only [lane, BitVec.getLsbD_extractLsb', show decide (j % 8 < 8) = true by simp [show j%8 < 8 by omega],
    Bool.true_and, show 8*(j/8) + j%8 = j by omega] using eq

theorem pack_word (w : Nat → Word) (j : Nat) :
    pack ((Lanes.word j).read w) = w j := by
  apply by_lane
  intro i hi
  rw [lane_pack _ _ hi, Lanes.read]

theorem pack_count (w : Nat → Word) (x : Lanes) :
    pack ((Lanes.count x).read w) = bytePop (pack (x.read w)) := by
  apply by_lane
  intro i hi
  rw [bytePop, lane_pack _ _ hi, lane_pack _ _ hi, lane_pack _ _ hi, Lanes.read]
  rfl

-- @ref LLP 0049.016.000#revision — reorder arithmetic only after
-- decoding both complete source registers and their result halves.
theorem byteAdd_comm (x y : Word) : byteAdd x y = byteAdd y x := by
  unfold byteAdd
  congr 1
  funext i
  rw [Nat.add_comm]

theorem pack_add (w : Nat → Word) (x y : Lanes) :
    pack ((Lanes.add x y).read w) = byteAdd (pack (x.read w)) (pack (y.read w)) := by
  apply by_lane
  intro i hi
  rw [byteAdd, lane_pack _ _ hi, lane_pack _ _ hi, lane_pack _ _ hi, lane_pack _ _ hi, Lanes.read]
  simp only [BitVec.ofNat_add, BitVec.ofNat_toNat, BitVec.setWidth_eq]

theorem sum_packed (w : Nat → Word) (x : Lanes) :
    sumLanes w x 8 = byteTotal (pack (x.read w)) 8 := by
  suffices h : ∀ n, n ≤ 8 → sumLanes w x n = byteTotal (pack (x.read w)) n from h 8 (by decide)
  intro n hn
  induction n with
  | zero => rfl
  | succ n ih => rw [sumLanes, byteTotal, lane_pack _ n (by omega), ih (by omega)]

theorem pack_bor (w : Nat → Word) (x y : Lanes) :
    pack ((Lanes.bor x y).read w) = pack (x.read w) ||| pack (y.read w) := by
  apply by_lane
  intro i hi
  rw [lane_pack _ _ hi, Lanes.read, ← lane_pack (x.read w) i hi, ← lane_pack (y.read w) i hi]
  unfold lane
  rw [BitVec.extractLsb'_or]

theorem pack_eor (w : Nat → Word) (x y : Lanes) :
    pack ((Lanes.eor x y).read w) = pack (x.read w) ^^^ pack (y.read w) := by
  apply by_lane
  intro i hi
  rw [lane_pack _ _ hi, Lanes.read, ← lane_pack (x.read w) i hi, ← lane_pack (y.read w) i hi]
  unfold lane
  rw [BitVec.extractLsb'_xor]

theorem pack_bic (w : Nat → Word) (x y : Lanes) :
    pack ((Lanes.bic x y).read w) = pack (x.read w) &&& ~~~pack (y.read w) := by
  apply by_lane
  intro i hi
  rw [lane_pack _ _ hi, Lanes.read, ← lane_pack (x.read w) i hi, ← lane_pack (y.read w) i hi]
  unfold lane
  rw [BitVec.extractLsb'_and]
  congr 1
  exact (lane_not _ i hi).symm

end Laser.Machine

-- Widening lemmas.
namespace Laser.Machine

-- @ref LLP 0049.013.000#revision — relate an element assembled by the
-- decoder from little-endian bytes to an independent word extraction.
theorem element_pack (f : Nat → Byte) (k j : Nat) (ok : k*j + k ≤ 8) :
    element k f j = fieldNat k (pack f) j := by
  have part (n : Nat) (le : n ≤ k) :
      joinBytes (fun i => f (k*j+i)) n = (pack f).extractLsb' (8*(k*j)) (8*n) := by
    induction n with
    | zero => apply BitVec.eq_of_getLsbD_eq; intro i hi; omega
    | succ n ih =>
      rw [joinBytes, ih (by omega), ← lane_pack f (k*j+n) (by omega)]
      unfold lane
      rw [BitVec.extractLsb'_append_extractLsb'_eq_extractLsb' (by omega : 8*(k*j+n) = 8*(k*j)+8*n)]
      apply BitVec.eq_of_getLsbD_eq; intro i hi; simp [hi]
  exact congrArg BitVec.toNat (part k (Nat.le_refl _))

-- @ref LLP 0049.017.007#revision — the machine multiplies byte-built
-- elements. The portable load observes one half of a tape word.
theorem pack_product (j : Nat) (ok : j < 2) (w : Nat → Word) (x y : Lanes) :
    pack ((Lanes.product j x y).read w) =
    BitVec.ofNat 64 (fieldNat 4 (pack (x.read w)) j) *
    BitVec.ofNat 64 (fieldNat 4 (pack (y.read w)) j) := by
  apply by_lane
  intro i hi
  rw [lane_pack _ _ hi, Lanes.read, element_pack _ _ _ (by omega),
      element_pack _ _ _ (by omega), BitVec.ofNat_mul]

theorem extend32 (x : BitVec 32) :
    BitVec.ofNat 64 x.toNat = x.setWidth 64 := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.toNat_setWidth, BitVec.toNat_ofNat]

theorem lower32 (x : Word) :
    BitVec.ofNat 64 (fieldNat 4 x 0) = x &&& BitVec.ofNat 64 4294967295 := by
  unfold fieldNat
  rw [extend32]
  change (x.extractLsb' 0 32).setWidth 64 = x &&& (BitVec.allOnes 32).setWidth 64
  ext j hj
  simp only [BitVec.getElem_setWidth, BitVec.getLsbD_extractLsb', Nat.zero_add,
    BitVec.getElem_and, BitVec.getLsbD_allOnes, BitVec.getLsbD_eq_getElem hj]
  exact Bool.and_comm _ _

theorem upper32 (x : Word) :
    BitVec.ofNat 64 (fieldNat 4 x 1) = x >>> 32 := by
  unfold fieldNat
  rw [extend32]
  change (x.extractLsb' 32 32).setWidth 64 = _
  ext j hj
  simp only [BitVec.getElem_setWidth, BitVec.getLsbD_extractLsb', BitVec.getElem_ushiftRight]
  by_cases h : j < 32
  · simp [h]
  · simp [h, BitVec.getLsbD_of_ge _ _ (by omega : 64 ≤ 32+j)]

theorem pack_pairs (k : Nat) (size : k = 1 ∨ k = 2 ∨ k = 4) (w : Nat → Word) (x : Lanes) :
    pack ((Lanes.pairs k x).read w) = pairSum k (pack (x.read w)) := by
  apply by_lane
  intro i hi
  rw [pairSum, lane_pack _ _ hi, lane_pack _ _ hi, Lanes.read,
      element_pack _ _ _ (by rcases size with rfl|rfl|rfl <;> omega),
      element_pack _ _ _ (by rcases size with rfl|rfl|rfl <;> omega)]

theorem fieldAdd_comm (k : Nat) (x y : Word) : fieldAdd k x y = fieldAdd k y x := by
  unfold fieldAdd
  congr 1
  funext i
  rw [Nat.add_comm]

theorem pack_wide (k : Nat) (size : k = 2 ∨ k = 4 ∨ k = 8)
    (w : Nat → Word) (x y : Lanes) :
    pack ((Lanes.wide k x y).read w) = fieldAdd k (pack (x.read w)) (pack (y.read w)) := by
  apply by_lane
  intro i hi
  have fit : k*(i/k)+k ≤ 8 := by rcases size with rfl|rfl|rfl <;> omega
  rw [fieldAdd, lane_pack _ _ hi, lane_pack _ _ hi, Lanes.read,
      element_pack _ _ _ fit, element_pack _ _ _ fit]

theorem pair_last (x : Word) :
    pairSum 4 x = BitVec.ofNat 64 (fieldTotal 4 x (8/4)) := by
  apply by_lane
  intro i hi
  rw [pairSum, lane_pack _ _ hi]
  simp only [partByte, show i/(2*4) = 0 by omega, show i%(2*4) = i by omega]
  change lane _ i = lane (BitVec.ofNat 64 (fieldTotal 4 x 2)) i
  simp [fieldTotal]

theorem add_last (x y : Word) : fieldAdd 8 x y = x + y := by
  apply by_lane
  intro i hi
  rw [fieldAdd, lane_pack _ _ hi]
  simp [partByte, Nat.mod_eq_of_lt hi, Nat.div_eq_of_lt hi, fieldNat, BitVec.ofNat_add]

theorem total_pack (k : Nat) (size : k = 2 ∨ k = 4) (f : Nat → Byte) :
    wideTotal k f (8/k) = fieldTotal k (pack f) (8/k) := by
  suffices ∀ n, n ≤ 8/k → wideTotal k f n = fieldTotal k (pack f) n from this _ (Nat.le_refl _)
  intro n hn
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [wideTotal, fieldTotal, ih (by omega), element_pack _ _ _ (by rcases size with rfl|rfl <;> omega)]

theorem total_bound (k : Nat) (x : Word) (n : Nat) :
    fieldTotal k x n ≤ (2^(8*k)-1)*n := by
  induction n with
  | zero => simp [fieldTotal]
  | succ n ih =>
    have lt : fieldNat k x n < 2^(8*k) := BitVec.isLt _
    rw [fieldTotal, Nat.mul_succ]
    omega

theorem wide_exact (k : Nat) (size : k = 2 ∨ k = 4) (w : Nat → Word) (x y : Lanes) :
    wideReduce w k x y = BitVec.ofNat 64
      (fieldTotal k (pack (x.read w)) (8/k) + fieldTotal k (pack (y.read w)) (8/k)) := by
  rw [wideReduce, total_pack k size, total_pack k size, widen_exact]
  exact Nat.lt_of_le_of_lt (Nat.add_le_add (total_bound ..) (total_bound ..))
    (by rcases size with rfl|rfl <;> decide)

end Laser.Machine
