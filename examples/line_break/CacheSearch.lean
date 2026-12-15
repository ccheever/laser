import Std

/- @ref LLP 0038#shaped-run-cache — mathematical model of the guarded
   search. The predicate reads the chosen key column. A failed probe
   returns none here so that the proof must exclude it even when the
   legitimate result is zero. No extraction or claim about C or Rust. -/
namespace CacheSearch

def probe (len : Nat) (p : Nat → Bool) : Nat → Nat → Nat → Option Nat
  | 0, _, _ => none
  | k+1, base, width =>
    let mid := base + width / 2
    if width = 0 ∨ mid ≥ len ∨ mid ≥ 2^32 then none
    else if width = 1 then some (if p mid then base+1 else base)
    else probe len p k (if p mid then mid else base) (width - width/2)

def Prefix (len : Nat) (p : Nat → Bool) (cut : Nat) : Prop :=
  ∀ i, i < len → (p i = true ↔ i < cut)

-- Every nonempty interval reaches a valid answer, even on unsorted
-- input. A prefix predicate additionally determines that answer.
theorem window (len : Nat) (p : Nat → Bool) (narrow : len < 2^32)
    (budget base width : Nat) (lo : 0 < width) (hi : base + width ≤ len)
    (size : width ≤ 2^budget) :
    ∃ pos, probe len p (budget+1) base width = some pos ∧
      base ≤ pos ∧ pos ≤ base+width ∧
      ∀ cut, Prefix len p cut → base ≤ cut → cut ≤ base+width → pos = cut := by
  induction budget generalizing base width with
  | zero =>
    have one : width = 1 := by simp at size; omega
    subst width
    have h : base < len := by omega
    have small : base < 2^32 := by omega
    refine ⟨if p base then base+1 else base, ?_, ?_, ?_, ?_⟩
    · simp [probe, Nat.not_le.mpr h, Nat.not_le.mpr small]
    · split <;> omega
    · split <;> omega
    · intro cut ord a b
      simp only [ord base h]
      split <;> omega
  | succ k ih =>
    have h : base + width / 2 < len := by omega
    have small : base + width / 2 < 2^32 := by omega
    rw [probe]
    simp only [ite_eq_right (show ¬ (width = 0 ∨ base + width / 2 ≥ len ∨
        base + width / 2 ≥ 2^32) by omega)]
    by_cases one : width = 1
    · subst width
      simp only [ite_true, Nat.reduceDiv, Nat.add_zero]
      refine ⟨_, rfl, ?_, ?_, ?_⟩
      · split <;> omega
      · split <;> omega
      · intro cut ord a b
        simp only [ord base (by omega)]
        split <;> omega
    rw [ite_eq_right one]
    rw [Nat.pow_succ] at size
    let next := if p (base + width/2) then base + width/2 else base
    obtain ⟨pos, eq, a, b, exactCut⟩ := ih next (width - width/2)
      (by omega) (by unfold next; split <;> omega) (by omega)
    refine ⟨pos, eq, ?_, ?_, ?_⟩
    · unfold next at a; split at a <;> omega
    · unfold next at b; split at b <;> omega
    · intro cut ord bot top
      apply exactCut cut ord
      · unfold next; simp only [ord (base + width/2) h]; split <;> omega
      · unfold next; simp only [ord (base + width/2) h]; split <;> omega

theorem rank (len : Nat) (p : Nat → Bool) (narrow : len < 2^32) :
    ∃ pos, (if len = 0 then some 0 else probe len p 33 0 len) = some pos ∧
      pos ≤ len ∧ ∀ cut, Prefix len p cut → cut ≤ len → pos = cut := by
  by_cases z : len = 0
  · subst len; simp; intros; omega
  rw [ite_eq_right z]
  obtain ⟨pos, eq, _, b, found⟩ := window len p narrow 32 0 len
    (by omega) (by omega) (by omega)
  exact ⟨pos, eq, by omega, fun cut ord h => found cut ord (by omega) (by omega)⟩

#print axioms rank
end CacheSearch

/- @ref LLP 0038#certifying-every-cut — the fresh direct run is strictly
   increasing. One row per byte plus endpoint bounds forces identity.
   The producer and safety mask are premises, not verified machine code. -/
namespace CacheSearch

def Rising (f : Nat → Nat) (n : Nat) : Prop :=
  ∀ i, i+1 < n → f i < f (i+1)

theorem distance {n : Nat} {f : Nat → Nat} (inc : Rising f n)
    (i j : Nat) (order : i ≤ j) (bound : j < n) :
    f i + j ≤ f j + i := by
  induction j with
  | zero =>
    have z : i = 0 := by omega
    subst i
    omega
  | succ j ih =>
    by_cases eq : i = j + 1
    · subst i
      omega
    have prev := ih (by omega) (by omega)
    have step := inc j bound
    omega

theorem dense {n : Nat} {f : Nat → Nat} (inc : Rising f n)
    (first : f 0 = 0) (last : f (n-1) = n-1)
    (i : Nat) (inside : i < n) : f i = i := by
  have low := distance inc 0 i (by omega) inside
  have high := distance inc i (n-1) (by omega) (by omega)
  omega

-- A query preceding the end finds its own row. The exclusive end
-- is already safe by the original endpoint rule.
theorem everyCut {n : Nat} {f : Nat → Nat} (inc : Rising f n)
    (first : f 0 = 0) (last : f (n-1) = n-1) (small : n < 2^32)
    (safe : Nat → Prop) (flags : ∀ i, i < n → safe i)
    (b : Nat) (within : b ≤ n) :
    b = n ∨ (probe n (fun i => decide (f i ≤ b)) 33 0 n = some (b+1) ∧
              f b = b ∧ safe b) := by
  by_cases atEnd : b = n
  · exact Or.inl atEnd
  have inside : b < n := by omega
  have narrow : 0 < n := by omega
  have pref : Prefix n (fun i => decide (f i ≤ b)) (b+1) := by
    intro i hi
    simp [dense inc first last i hi, Nat.lt_succ_iff]
  obtain ⟨pos, result, _, exactPos⟩ := rank n (fun i => decide (f i ≤ b)) small
  rw [ite_eq_right (by omega : ¬ n = 0), exactPos (b+1) pref (by omega)] at result
  exact Or.inr ⟨result, dense inc first last b inside, flags b inside⟩

#print axioms everyCut
end CacheSearch

/- @ref LLP 0038#paired-glyph-searches — the width sequence depends
   only on the input size. Even an unordered public glyph array must
   produce the same two ranks as separate probes on the same data. -/
namespace CacheSearch

def both (len : Nat) (p q : Nat → Bool) :
    Nat → Nat → Nat → Nat → Option (Nat × Nat)
  | 0, _, _, _ => none
  | k+1, a, b, w =>
    let x := a + w / 2
    let y := b + w / 2
    if w = 0 ∨ x ≥ len ∨ x ≥ 2^32 ∨ y ≥ len ∨ y ≥ 2^32 then none
    else if w = 1 then
      some ((if p x then a+1 else a), (if q y then b+1 else b))
    else both len p q k (if p x then x else a) (if q y then y else b) (w - w/2)

theorem together {len : Nat} {p q : Nat → Bool} (k a b w i j : Nat)
    (first : probe len p k a w = some i)
    (last : probe len q k b w = some j) :
    both len p q k a b w = some (i,j) := by
  induction k generalizing a b w with
  | zero => simp [probe] at first
  | succ k ih =>
    simp only [probe] at first last
    simp only [both]
    split at first
    · contradiction
    split at last
    · contradiction
    rw [ite_eq_right (by omega)]
    split
    · rename_i h
      simp only [h, ite_true, Option.some.injEq] at first last
      simp only [h, first, last]
    · rename_i h
      rw [ite_eq_right h] at first last
      exact ih _ _ _ first last

theorem pairedRanks (len : Nat) (p q : Nat → Bool) (small : len < 2^32) :
    ∃ i j, (if len = 0 then some (0,0) else both len p q 33 0 0 len) = some (i,j) ∧
      i ≤ len ∧ j ≤ len ∧
      (∀ c, Prefix len p c → c ≤ len → i = c) ∧
      (∀ c, Prefix len q c → c ≤ len → j = c) := by
  obtain ⟨i, h, hi, ci⟩ := rank len p small
  obtain ⟨j, g, hj, cj⟩ := rank len q small
  refine ⟨i, j, ?_, hi, hj, ci, cj⟩
  by_cases z : len = 0
  · simp only [z, ite_true, Option.some.injEq] at h g
    simp [z, ← h, ← g]
  · rw [ite_eq_right z] at h g ⊢
    exact together _ _ _ _ _ _ h g

#print axioms together
#print axioms pairedRanks
end CacheSearch

/- @ref LLP 0038#paired-cut-checks — the final equality test and
   safety bit can use the two candidates directly. The key order
   and the contents of the safety mask are arbitrary. -/
namespace CacheSearch

def accepts (key : Nat → Nat) (mask : Nat → Bool) (byte : Nat) : Nat → Bool
  | 0 => false
  | i + 1 => decide (key i = byte) && mask i

def candidates (len l r : Nat) (key : Nat → Nat) (mask : Nat → Bool) :
    Nat → Nat → Nat → Nat → Option (Bool × Bool)
  | 0, _, _, _ => none
  | k+1, a, b, w =>
    let x := a + w / 2
    let y := b + w / 2
    if w = 0 ∨ x ≥ len ∨ x ≥ 2^32 ∨ y ≥ len ∨ y ≥ 2^32 then none
    else if w = 1 then some (decide (key x = l) && mask x, decide (key y = r) && mask y)
    else candidates len l r key mask k (if key x ≤ l then x else a)
      (if key y ≤ r then y else b) (w - w/2)

theorem finalBit (key : Nat → Nat) (mask : Nat → Bool) (i t : Nat)
    (base : i = 0 ∨ key i ≤ t) :
    accepts key mask t (if decide (key i ≤ t) then i+1 else i) =
      (decide (key i = t) && mask i) := by
  by_cases h : key i ≤ t
  · simp [accepts, h]
  · have ne : key i ≠ t := by omega
    have z := base.resolve_right h
    simp [h, ne, show accepts key mask t i = false by rw [z]; rfl]

theorem fused (len l r : Nat) (key : Nat → Nat) (mask : Nat → Bool) (k a b w : Nat)
    (ha : a = 0 ∨ key a ≤ l) (hb : b = 0 ∨ key b ≤ r) :
    candidates len l r key mask k a b w =
      (both len (fun i => decide (key i ≤ l)) (fun i => decide (key i ≤ r)) k a b w).map
        (fun ij => (accepts key mask l ij.1, accepts key mask r ij.2)) := by
  induction k generalizing a b w with
  | zero => rfl
  | succ k ih =>
    simp only [candidates, both]
    split
    · rfl
    split
    · rename_i hw
      subst w
      simp only [Nat.reduceDiv, Nat.add_zero, Option.map_some]
      rw [finalBit key mask a l ha, finalBit key mask b r hb]
    · simp only [decide_eq_true_eq]
      apply ih
      · split
        · exact Or.inr (by assumption)
        · exact ha
      · split
        · exact Or.inr (by assumption)
        · exact hb

theorem sameCuts (len l r : Nat) (key : Nat → Nat) (mask : Nat → Bool)
    (small : len < 2^32) :
    let one := fun b =>
      (if len = 0 then some 0 else probe len (fun i => decide (key i ≤ b)) 33 0 len).map
        (accepts key mask b)
    let pair := if len = 0 then some (false,false) else candidates len l r key mask 33 0 0 len
    ∃ x y, one l = some x ∧ one r = some y ∧ pair = some (x,y) := by
  dsimp only
  by_cases z : len = 0
  · exact ⟨false, false, by simp [z, accepts], by simp [z, accepts], by simp [z]⟩
  obtain ⟨i, a, _, _⟩ := rank len (fun t => decide (key t ≤ l)) small
  obtain ⟨j, b, _, _⟩ := rank len (fun t => decide (key t ≤ r)) small
  refine ⟨accepts key mask l i, accepts key mask r j, by rw [a]; rfl, by rw [b]; rfl, ?_⟩
  rw [ite_eq_right z] at a b ⊢
  rw [fused _ _ _ _ _ _ _ _ _ (Or.inl rfl) (Or.inl rfl), together _ _ _ _ _ _ a b]
  rfl

#print axioms sameCuts
end CacheSearch

/- @ref LLP 0038#walking-a-borrowed-run — an arbitrary hint is safe
   after checking the predecessor in strictly increasing live rows.
   Compare both answers with the two older mathematical probes. -/
namespace CacheSearch

def resumeAt (f : Nat → Nat) (n key hint : Nat) : Nat :=
  if 0 < hint ∧ hint ≤ n ∧ f (hint - 1) < key then hint else 0

def seek (f : Nat → Nat) (n key : Nat) : Nat → Nat → Nat
  | 0, i => i
  | fuel+1, i =>
      if i < n ∧ f i < key then seek f n key fuel (i+1) else i

theorem seekPrefix {f : Nat → Nat} {n key : Nat} (inc : Rising f n) (fuel i : Nat)
    (inside : i ≤ n) (left : n ≤ i + fuel) (prior : ∀ j, j < i → f j < key) :
    let pos := seek f n key fuel i
    pos ≤ n ∧ ∀ j, j < n → (f j < key ↔ j < pos) := by
  induction fuel generalizing i with
  | zero =>
    simp only [seek]
    exact ⟨inside, fun j hj => ⟨fun _ => by omega, prior j⟩⟩
  | succ fuel ih =>
    simp only [seek]
    split
    · rename_i h
      apply ih _ (by omega) (by omega)
      intro j hj
      by_cases eq : j = i
      · exact eq ▸ h.2
      · exact prior j (by omega)
    · refine ⟨inside, fun j hj => ⟨?_, prior j⟩⟩
      intro lt
      by_cases h : j < i
      · exact h
      have := distance inc i j (by omega) hj
      omega

theorem resumed {f : Nat → Nat} {n key : Nat} (inc : Rising f n) (hint : Nat) :
    let pos := seek f n key n (resumeAt f n key hint)
    pos ≤ n ∧ ∀ j, j < n → (f j < key ↔ j < pos) := by
  apply seekPrefix inc
  · unfold resumeAt; split <;> omega
  · omega
  · intro j hj
    unfold resumeAt at hj
    split at hj
    · have := distance inc j (hint-1) (by omega) (by omega)
      omega
    · omega

theorem exactRank {n : Nat} {p : Nat → Bool} (small : n < 2^32)
    (i : Nat) (inside : i ≤ n) (pref : Prefix n p i) :
    (if n = 0 then some 0 else probe n p 33 0 n) = some i := by
  obtain ⟨pos, result, _, exactPos⟩ := rank n p small
  rwa [exactPos i pref inside] at result

theorem bothUses {f : Nat → Nat} {n key pos : Nat} (inc : Rising f n)
    (small : n < 2^32) (inside : pos ≤ n)
    (pref : ∀ j, j < n → (f j < key ↔ j < pos)) (mask : Nat → Bool) :
    (if n = 0 then some 0 else probe n (fun i => decide (f i < key)) 33 0 n) = some pos ∧
    (if n = 0 then some 0 else probe n (fun i => decide (f i ≤ key)) 33 0 n).map
      (accepts f mask key) = some (if pos < n ∧ f pos = key then mask pos else false) := by
  constructor
  · apply exactRank small _ inside
    intro j hj
    simpa using pref j hj
  · by_cases hit : pos < n ∧ f pos = key
    · rw [ite_eq_left hit]
      have upper : Prefix n (fun i => decide (f i ≤ key)) (pos+1) := by
        intro j hj
        simp only [decide_eq_true_eq]
        rcases Nat.lt_trichotomy j pos with h | h | h
        · have := (pref j hj).mpr h
          omega
        · subst j; omega
        · have := distance inc pos j (by omega) hj
          omega
      rw [exactRank small _ (by omega) upper]
      simp [accepts, hit.2]
    · rw [ite_eq_right hit]
      have upper : Prefix n (fun i => decide (f i ≤ key)) pos := by
        intro j hj
        simp only [decide_eq_true_eq]
        have := pref j hj
        by_cases h : pos < j
        · have d := distance inc pos j (by omega) hj
          have p := pref pos (by omega)
          omega
        · by_cases eq : pos = j
          · subst j; omega
          · omega
      rw [exactRank small _ inside upper]
      cases pos with
      | zero => rfl
      | succ k =>
        have d := (pref k (by omega)).mpr (by omega)
        simp [accepts, Nat.ne_of_lt d]

theorem seekPair {f : Nat → Nat} {n lo hi : Nat} (inc : Rising f n)
    (ordered : lo < hi) (hint : Nat) :
    let first := seek f n lo n (resumeAt f n lo hint)
    let stop := seek f n hi n first
    first ≤ n ∧ stop ≤ n ∧
    (∀ i, i < n → (f i < lo ↔ i < first)) ∧
    (∀ i, i < n → (f i < hi ↔ i < stop)) := by
  obtain ⟨bound, before⟩ := resumed (key := lo) inc hint
  have endPos := seekPrefix (key := hi) inc n _ bound (by omega) (by
    intro i h
    exact Nat.lt_trans ((before i (by omega)).mpr h) ordered)
  exact ⟨bound, endPos.1, before, endPos.2⟩

#print axioms seekPair
#print axioms bothUses
end CacheSearch

/- @ref LLP 0038#dense-run-widths — no assumption about mask
   completeness. An absent word supplies false, and the two run
   boundaries override masks. Model the guard and the rank arithmetic. -/
namespace CacheSearch

def offsetOK (f : Nat → Nat) (base n : Nat) : Prop :=
  ∀ i, i < n → base ≤ f i ∧ f i - base = i

theorem offsetRank {f : Nat → Nat} {base n key : Nat}
    (checked : offsetOK f base n) (small : n < 2^32)
    (lo : base ≤ key) (hi : key ≤ base+n) (mask : Nat → Bool) :
    let pos := key - base
    (if n = 0 then some 0 else probe n (fun i => decide (f i < key)) 33 0 n) = some pos ∧
    (pos = 0 ∨ pos = n ∨
     (if n = 0 then some 0 else probe n (fun i => decide (f i ≤ key)) 33 0 n).map
       (accepts f mask key) = some (mask pos)) := by
  have inc : Rising f n := by
    intro i h
    obtain ⟨a,b⟩ := checked i (by omega)
    obtain ⟨c,d⟩ := checked (i+1) h
    omega
  have pref : ∀ j, j < n → (f j < key ↔ j < key-base) := by
    intro j h
    obtain ⟨a,b⟩ := checked j h
    omega
  obtain ⟨idx, bit⟩ := bothUses inc small (by omega) pref mask
  refine ⟨idx, ?_⟩
  by_cases endKey : key-base = n
  · exact Or.inr (Or.inl endKey)
  have h : key-base < n := by omega
  obtain ⟨a,b⟩ := checked (key-base) h
  have eq : f (key-base) = key := by omega
  exact Or.inr (Or.inr (by simpa [h, eq] using bit))

-- A scan after ceil(n / 256) earlier eligible requests can charge at
-- most 256 visited rows to each of those requests, even on rejection.
theorem charged (n requests : Nat) (waited : (n+255)/256 ≤ requests) :
    n ≤ 256*requests := by omega

#print axioms offsetRank
#print axioms charged
end CacheSearch

/- @ref LLP 0038#short-run-searches-and-native-calls — a successful
   scan is enough even for repeated and unordered cluster keys. -/
namespace CacheSearch

theorem allInside (len lo hi : Nat) (key : Nat → Nat) (rtl : Bool)
    (small : len < 2^32)
    (checked : ∀ i, i < len → lo ≤ key i ∧ key i < hi) :
    let p := fun i => decide (key i < lo) != rtl
    let q := fun i => decide (key i < hi) != rtl
    (if len = 0 then some (0,0) else both len p q 33 0 0 len) =
      some (if rtl then (len,0) else (0,len)) := by
  intro p q
  obtain ⟨i, j, hits, _, _, left, right⟩ := pairedRanks len p q small
  rw [hits]
  cases rtl
  · have a : i = 0 := by
      apply left 0 _ (by omega)
      intro k h
      simp [p, Nat.not_lt.mpr (checked k h).1]
    have b : j = len := by
      apply right len _ (Nat.le_refl _)
      intro k h
      simp [q, h, (checked k h).2]
    simp [a, b]
  · have a : i = len := by
      apply left len _ (Nat.le_refl _)
      intro k h
      simp [p, h, Nat.not_lt.mpr (checked k h).1]
    have b : j = 0 := by
      apply right 0 _ (by omega)
      intro k h
      simp [q, (checked k h).2]
    simp [a, b]

#print axioms allInside
end CacheSearch
