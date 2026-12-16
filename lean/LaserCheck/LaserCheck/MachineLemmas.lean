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

theorem pairs_exact (w : Nat → Word) (x y : Lanes) (n : Nat) :
    sumLanes w (.add (.count x) (.count y)) n =
      sumLanes w (.count x) n + sumLanes w (.count y) n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    simp only [sumLanes, ih, Lanes.read, BitVec.toNat_add, count_exact]
    have hx := ones_le 8 ((x.read w n).setWidth 64)
    have hy := ones_le 8 ((y.read w n).setWidth 64)
    rw [Nat.mod_eq_of_lt (by omega : ones 8 ((x.read w n).setWidth 64) +
      ones 8 ((y.read w n).setWidth 64) < 2^8)]
    omega

theorem pair_exact (w : Nat → Word) (a b : Nat) :
    horizontal w 8 (.count (.word a)) (.count (.word b)) =
    BitVec.ofNat 64 (ones 64 (w a) + ones 64 (w b)) := by
  rw [horizontal, sum_exact, sum_exact, widen_exact]
  have ha := ones_le 64 (w a)
  have hb := ones_le 64 (w b)
  change ones 64 (w a) + ones 64 (w b) < 256
  omega

theorem wide_exact (w : Nat → Word) (a b c d : Nat) :
    horizontal w 16 (.add (.count (.word a)) (.count (.word c)))
      (.add (.count (.word b)) (.count (.word d))) =
    BitVec.ofNat 64 (ones 64 (w a) + ones 64 (w b) + (ones 64 (w c) + ones 64 (w d))) := by
  simp only [horizontal, pairs_exact, sum_exact, show 8*8 = 64 from rfl]
  have ha := ones_le 64 (w a)
  have hb := ones_le 64 (w b)
  have hc := ones_le 64 (w c)
  have hd := ones_le 64 (w d)
  rw [widen_exact 16 _ (by omega)]
  rw [show ∀ a b c d : Nat, a + c + (b + d) = a + b + (c + d) by intros; omega]

theorem swapMiddle (a b c : Word) : a + (b + c) = b + (a + c) := by
  rw [← BitVec.add_assoc, BitVec.add_comm a b, BitVec.add_assoc]

-- Prove one step for *any* serialized update satisfying the equations.
-- Changes in temp names, reassociation or order can use the same induction.
theorem count_loop (u : Update) (n : Nat) (a b total : Word)
    (h : ∀ a b t : Word, advance u [a,b,t] =
      [a >>> 1, b >>> 1, t + (a &&& 1) + (b &&& 1)]) :
    project u n [a,b,total] 2 = total + BitVec.ofNat 64 (ones n a + ones n b) := by
  induction n generalizing a b total with
  | zero => exact (BitVec.add_zero _).symm
  | succ n ih =>
    unfold project
    rw [runSteps, h, ← project, ih, ones, ones]
    rw [show ∀ a b c d : Nat, a + b + (c + d) = a + c + (b + d) by intros; omega]
    simp only [BitVec.ofNat_add, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.add_assoc]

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

theorem four_loop (u : Update) (n : Nat) (a b c d t : Word)
    (h : ∀ a b c d t : Word, advance u [a,b,c,d,t] = [a >>> 1,b >>> 1,c >>> 1,d >>> 1,
        t + (a &&& 1) + (b &&& 1) + (c &&& 1) + (d &&& 1)]) :
    project u n [a,b,c,d,t] 4 =
      t + BitVec.ofNat 64 ((ones n a + ones n b) + (ones n c + ones n d)) := by
  induction n generalizing a b c d t with
  | zero => exact (BitVec.add_zero _).symm
  | succ n ih =>
    unfold project
    rw [runSteps, h, ← project, ih, ones, ones, ones, ones]
    rw [show ∀ a b c d e f g h : Nat, a + b + (c + d) + (e + f + (g + h)) =
      (a + c + (e + g)) + (b + d + (f + h)) by intros; omega]
    simp only [BitVec.ofNat_add, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.add_assoc]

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
  | count | add => simp [Lanes.scalar?] at h
  | bor x y hx hy | eor x y hx hy | bic x y hx hy =>
    cases a : x.scalar? <;> cases b : y.scalar? <;> simp [Lanes.scalar?, a, b] at h
    subst v
    rw [Lanes.read, hx _ a, hy _ b, eval]
    unfold lane
    first | rw [BitVec.extractLsb'_or] | rw [BitVec.extractLsb'_xor]
          | rw [BitVec.extractLsb'_and]; congr 1; exact (lane_not _ i hi).symm

end Laser.Machine
