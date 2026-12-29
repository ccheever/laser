import Blocks.Words
import Std.Data.HashSet
/-!
# Sums, without a solver

Solvers need forever to see that two sums in another order are the same. So this file brings a word into one form, a number and parts with
factors, and compares those. The same form shows that a sum has room: it is at most so much, because each of its parts is, or because it is a
part of a larger sum that has room. LLP 0068.000 planned this half of the checker, and LLP 0068.010 needs it for what registers add up over
many blocks. Everything here is proved, nothing has to be read to trust the result.
-/
namespace Blocks
open Std.Tactic.BVDecide

/-- A word that isn't taken apart any further. -/
abbrev Part := (w : Nat) × V w
instance : Hashable Part := ⟨fun a => hash a.2⟩

abbrev Parts := List (Nat × Part)

structure Lin where
  c : Nat
  ts : Parts

variable (f : Nat → BVExpr.PackedBitVec)

def Part.nat (a : Part) : Nat := (val f a.2).toNat
def total : Parts → Nat
  | [] => 0
  | (k, a) :: r => k * a.nat f + total r
def Lin.nat (l : Lin) : Nat := l.c + total f l.ts

/-- What is true when a question is asked. -/
structure Known where
  most : List (Part × Nat) := []                                     -- a part is at most so much
  ones : Std.HashSet Part := {}                                      -- a part is at least 1
  sums : List (Lin × Nat) := []                                      -- a sum is at most so much
  pairs : List (Lin × Lin) := []                                     -- the first is at most the second

structure Known.Holds (k : Known) : Prop where
  most : ∀ p ∈ k.most, p.1.nat f ≤ p.2
  ones : ∀ p ∈ k.ones, 1 ≤ p.nat f
  sums : ∀ p ∈ k.sums, p.1.nat f ≤ p.2
  pairs : ∀ p ∈ k.pairs, p.1.nat f ≤ p.2.nat f

variable {f}

theorem Known.Holds.more_ones {k : Known} (h : k.Holds f) {a : Part} (ha : 1 ≤ a.nat f) : Known.Holds f { k with ones := k.ones.insert a } :=
  { h with ones := fun p hp => (Std.HashSet.mem_insert.mp hp).elim (fun e => eq_of_beq e ▸ ha) (h.ones p) }
theorem Known.Holds.more_most {k : Known} (h : k.Holds f) {a : Part} {n : Nat} (ha : a.nat f ≤ n) : Known.Holds f { k with most := (a, n) :: k.most } :=
  { h with most := fun p hp => (List.mem_cons.mp hp).elim (fun e => e ▸ ha) (h.most p) }
theorem Known.Holds.more_sums {k : Known} (h : k.Holds f) {l : Lin} {n : Nat} (hl : l.nat f ≤ n) : Known.Holds f { k with sums := (l, n) :: k.sums } :=
  { h with sums := fun p hp => (List.mem_cons.mp hp).elim (fun e => e ▸ hl) (h.sums p) }

theorem Known.Holds.more_pairs {k : Known} (h : k.Holds f) {l m : Lin} (hl : l.nat f ≤ m.nat f) : Known.Holds f { k with pairs := (l, m) :: k.pairs } :=
  { h with pairs := fun p hp => (List.mem_cons.mp hp).elim (fun e => e ▸ hl) (h.pairs p) }

/-! ## How much a sum can be -/

def Known.top (k : Known) (a : Part) : Nat := min (2 ^ a.1 - 1) ((k.most.lookup a).getD (2 ^ a.1))
def Known.low (k : Known) (a : Part) : Nat := if k.ones.contains a then 1 else 0

theorem lookup_mem [BEq α] [LawfulBEq α] {l : List (α × β)} {a : α} {b : β} (h : l.lookup a = some b) : (a, b) ∈ l := by
  induction l with
  | nil => simp at h
  | cons x l ih =>
    obtain ⟨x, y⟩ := x
    simp only [List.lookup] at h
    split at h
    · next h' => simp at h h'; subst h; subst h'; simp
    · exact List.mem_cons_of_mem _ (ih h)

theorem Known.le_top {k : Known} (h : k.Holds f) (a : Part) : a.nat f ≤ k.top a := by
  have h1 : a.nat f ≤ 2 ^ a.1 - 1 := by have := (val f a.2).isLt; unfold Part.nat; omega
  have h0 : 0 < 2 ^ a.1 := Nat.two_pow_pos _
  unfold Known.top
  cases hl : k.most.lookup a with
  | none => simp only [Option.getD_none]; omega
  | some b => have := h.most _ (lookup_mem hl); simp only [Option.getD_some]; simp only at this; omega

theorem Known.low_le {k : Known} (h : k.Holds f) (a : Part) : k.low a ≤ a.nat f := by
  unfold Known.low; split
  · next h' => exact h.ones a (Std.HashSet.mem_iff_contains.mpr h')
  · omega

def Known.tops (k : Known) : Parts → Nat
  | [] => 0
  | (m, a) :: r => m * k.top a + k.tops r
def Known.lows (k : Known) : Parts → Nat
  | [] => 0
  | (m, a) :: r => m * k.low a + k.lows r

theorem Known.le_tops {k : Known} (h : k.Holds f) : ∀ l, total f l ≤ k.tops l
  | [] => Nat.le_refl _
  | (m, a) :: r => Nat.add_le_add (Nat.mul_le_mul_left _ (k.le_top h a)) (k.le_tops h r)
theorem Known.lows_le {k : Known} (h : k.Holds f) : ∀ l, k.lows l ≤ total f l
  | [] => Nat.le_refl _
  | (m, a) :: r => Nat.add_le_add (Nat.mul_le_mul_left _ (k.low_le h a)) (k.lows_le h r)

/-- In one order, and each part once. Two of these can be compared in one go. -/
def pack : Parts → Parts
  | (m, a) :: (n, b) :: r => if a = b then pack ((m + n, a) :: r) else (m, a) :: pack ((n, b) :: r)
  | l => l
termination_by l => l.length
def before (a b : Nat × Part) : Bool := hash a.2.2 ≤ hash b.2.2
def tidy (l : Parts) : Parts := pack (l.mergeSort before)

theorem total_pack (l : Parts) : total f (pack l) = total f l := by
  fun_induction pack l with
  | case1 m n b r ih => rw [ih]; simp only [total, Nat.add_mul]; omega
  | case2 m a n b r h ih => simp only [total] at ih ⊢; rw [ih]
  | case3 l => rfl

theorem total_perm {a b : Parts} (h : a.Perm b) : total f a = total f b := by
  induction h with
  | nil => rfl
  | cons x _ ih => simp only [total, ih]
  | swap x y l => simp only [total]; omega
  | trans _ _ h1 h2 => exact h1.trans h2

theorem total_tidy (l : Parts) : total f (tidy l) = total f l := (total_pack _).trans (total_perm (List.mergeSort_perm l before))

/-- What the first has that the second hasn't, at most, and what is left of the second. Both are tidy, or it finds less. -/
def Known.over (k : Known) : Parts → Parts → Nat × Parts
  | [], l => (0, l)
  | (m, a) :: r, [] => let (x, l) := k.over r []; (m * k.top a + x, l)
  | (m, a) :: r, (n, b) :: l =>
    if a = b then let (x, l') := k.over r l; ((m - n) * k.top a + x, (n - m, b) :: l')
    else if hash a.2 ≤ hash b.2 then let (x, l') := k.over r ((n, b) :: l); (m * k.top a + x, l')
    else let (x, l') := k.over ((m, a) :: r) l; (x, (n, b) :: l')
termination_by a b => a.length + b.length

theorem Known.over_le {k : Known} (h : k.Holds f) (a l : Parts) : total f a + total f (k.over a l).2 ≤ (k.over a l).1 + total f l := by
  fun_induction Known.over k a l with
  | case1 l => simp [total]
  | case2 m a r x l e ih =>
    have := Nat.mul_le_mul_left m (k.le_top h a)
    simp only [e, total] at ih ⊢; omega
  | case3 m r n b l x l' e ih =>
    have h1 := Nat.mul_le_mul_left (m - n) (k.le_top h b)
    have h2 : m * b.nat f + (n - m) * b.nat f = (m - n) * b.nat f + n * b.nat f := by rw [← Nat.add_mul, ← Nat.add_mul]; congr 1; omega
    simp only [e, total] at ih ⊢; omega
  | case4 m a r n b l _ _ x l' e ih =>
    have := Nat.mul_le_mul_left m (k.le_top h a)
    simp only [e, total] at ih ⊢; omega
  | case5 m a r n b l _ _ x l' e ih => simp only [e, total] at ih ⊢; omega

/-- Is the first never more than the second? -/
def Known.under (k : Known) (a b : Lin) : Bool := let (x, l) := k.over (tidy a.ts) (tidy b.ts); a.c + x ≤ b.c + k.lows l

theorem Known.under_le {k : Known} (h : k.Holds f) {a b : Lin} (hu : k.under a b = true) : a.nat f ≤ b.nat f := by
  have h1 := k.over_le h (tidy a.ts) (tidy b.ts)
  have h2 := k.lows_le h (k.over (tidy a.ts) (tidy b.ts)).2
  simp only [Known.under, decide_eq_true_eq, total_tidy] at hu h1
  unfold Lin.nat; omega

/-- The same with the help of one thing that is known: what holds after `r` is added on the left and `l` on the right, holds without them if `l ≤ r`. -/
def Known.least (k : Known) (a b : Lin) : Bool :=
  k.under a b || k.pairs.any fun (l, r) => k.under ⟨a.c + r.c, r.ts ++ a.ts⟩ ⟨b.c + l.c, l.ts ++ b.ts⟩

/-- Is it at most `n`? By itself, or as a part of a sum that is known. Those are tidy. -/
def Known.below (k : Known) (a : Lin) (n : Nat) : Bool :=
  a.c + k.tops a.ts ≤ n || (!k.sums.isEmpty &&
    let ts := tidy a.ts
    k.sums.any fun (b, m) => let (x, l) := k.over ts b.ts; a.c + x + m ≤ n + b.c + k.lows l)

theorem Known.below_le {k : Known} (h : k.Holds f) {a : Lin} {n : Nat} (hb : k.below a n = true) : a.nat f ≤ n := by
  simp only [Known.below, Bool.or_eq_true, Bool.and_eq_true, decide_eq_true_eq, List.any_eq_true] at hb
  rcases hb with hb | ⟨_, ⟨b, m⟩, hm, hb⟩
  · have := k.le_tops h a.ts; unfold Lin.nat; omega
  · have h1 := k.over_le h (tidy a.ts) b.ts
    have h2 := k.lows_le h (k.over (tidy a.ts) b.ts).2
    have h3 := h.sums _ hm
    simp only [Lin.nat, total_tidy] at h1 h3 hb ⊢; omega

/-! ## Into that form. All factors are below `2 ^ w`. -/

def scale (w v : Nat) (l : Parts) : Parts := l.map fun (k, a) => (v * k % 2 ^ w, a)
def Lin.one (e : V w) : Lin := ⟨0, [(1, ⟨w, e⟩)]⟩
def Lin.add (w : Nat) (a b : Lin) : Lin := ⟨(a.c + b.c) % 2 ^ w, b.ts ++ a.ts⟩
def Lin.times (w v : Nat) (a : Lin) : Lin := ⟨v * a.c % 2 ^ w, scale w v a.ts⟩
/-- `-1 - a` -/
def Lin.minus (w : Nat) (a : Lin) : Lin := .add w ⟨2 ^ w - 1, []⟩ (.times w (2 ^ w - 1) a)

theorem ofNat_same {a b w : Nat} (h : a % 2 ^ w = b % 2 ^ w) : BitVec.ofNat w a = BitVec.ofNat w b := by
  apply BitVec.eq_of_toNat_eq; simpa using h
theorem ofNat_mod (a w : Nat) : BitVec.ofNat w (a % 2 ^ w) = BitVec.ofNat w a := ofNat_same (Nat.mod_mod _ _)

theorem total_append (a b : Parts) : total f (a ++ b) = total f a + total f b := by
  induction a with
  | nil => simp [total]
  | cons x a ih => obtain ⟨k, p⟩ := x; simp only [List.cons_append, total, ih]; omega

theorem Known.least_le {k : Known} (h : k.Holds f) {a b : Lin} (hu : k.least a b = true) : a.nat f ≤ b.nat f := by
  simp only [Known.least, Bool.or_eq_true, List.any_eq_true] at hu
  rcases hu with hu | ⟨⟨l, r⟩, hm, hu⟩
  · exact k.under_le h hu
  · have h1 := k.under_le h hu
    have h2 := h.pairs _ hm
    simp only [Lin.nat, total_append] at h1 h2 ⊢; omega

theorem total_scale (w v : Nat) (l : Parts) : BitVec.ofNat w (total f (scale w v l)) = BitVec.ofNat w (v * total f l) := by
  induction l with
  | nil => simp [scale, total]
  | cons x l ih =>
    obtain ⟨k, p⟩ := x
    simp only [scale, List.map_cons, total] at ih ⊢
    rw [BitVec.ofNat_add, ih, Nat.mul_add, BitVec.ofNat_add, ← Nat.mul_assoc]
    congr 1
    exact ofNat_same (by rw [Nat.mul_mod, Nat.mod_mod, ← Nat.mul_mod])

theorem nat_one (e : V w) : val f e = BitVec.ofNat w ((Lin.one e).nat f) := by
  simp [Lin.one, Lin.nat, total, Part.nat]
theorem nat_add (w : Nat) (a b : Lin) : BitVec.ofNat w ((Lin.add w a b).nat f) = BitVec.ofNat w (a.nat f) + BitVec.ofNat w (b.nat f) := by
  simp only [Lin.add, Lin.nat, total_append, BitVec.ofNat_add, ofNat_mod]; ac_rfl
theorem nat_times (w v : Nat) (a : Lin) : BitVec.ofNat w ((Lin.times w v a).nat f) = BitVec.ofNat w v * BitVec.ofNat w (a.nat f) := by
  simp only [Lin.times, Lin.nat, BitVec.ofNat_add, ofNat_mod, total_scale, BitVec.ofNat_mul, BitVec.mul_add]
theorem nat_minus (w : Nat) (a : Lin) : BitVec.ofNat w ((Lin.minus w a).nat f) = ~~~BitVec.ofNat w (a.nat f) := by
  have h : BitVec.ofNat w (2 ^ w - 1) = -1#w := by
    apply BitVec.eq_of_toNat_eq
    have : 0 < 2 ^ w := Nat.two_pow_pos w
    rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega), ← BitVec.toNat_allOnes, ← BitVec.neg_one_eq_allOnes]
  rw [Lin.minus, nat_add, nat_times, h]
  simp only [Lin.nat, total, Nat.add_zero, h]
  rw [BitVec.neg_mul, BitVec.one_mul, BitVec.not_eq_neg_add, BitVec.sub_eq_add_neg, BitVec.add_comm]

/-- `c`, `a` and `b`, if this is `a if c else b`. -/
def asPick (e : V w) : Option (V 1 × V w × V w) :=
  match e with
  | .bin (.bin (.replicate (w := u) _ c _) _ a) _ (.bin _ _ b) =>
    if h : u = 1 then if e = V.pick (h ▸ c) a b then some (h ▸ c, a, b) else none else none
  | _ => none

theorem asPick_eq {e : V w} {c : V 1} {a b : V w} (h : asPick e = some (c, a, b)) : e = V.pick c a b := by
  unfold asPick at h
  split at h
  · split at h
    · split at h
      · next h' => simp only [Option.some.injEq, Prod.mk.injEq] at h; obtain ⟨rfl, rfl, rfl⟩ := h; exact h'
      · simp at h
    · simp at h
  · simp at h

/-- `a` and `b`, if this is `a < b`. -/
def asLt (e : V 1) : Option ((w : Nat) × V w × V w) :=
  match e with
  | .un _ x => match x with
    | .extract _ _ y => match y with
      | .bin p _ q => match p, q with
        | .append (r := v) _ b _, .un _ z => match z with
          | .append (r := u) _ a _ => if h : u = v then if e = V.lt (h ▸ a) b then some ⟨v, h ▸ a, b⟩ else none else none
          | _ => none
        | _, _ => none
      | _ => none
    | _ => none
  | _ => none

theorem asLt_eq {e : V 1} {p : (w : Nat) × V w × V w} (h : asLt e = some p) : e = V.lt p.2.1 p.2.2 := by
  unfold asLt at h
  repeat' split at h
  all_goals first
    | (next h' => simp only [Option.some.injEq] at h; subst h; exact h')
    | simp at h

/-- What is added to `b` to get `a`. -/
def asMore (a b : V w) : Option (V w) :=
  match a with
  | .bin p .add q => if p = b then some q else if q = b then some p else none
  | _ => none

theorem asMore_eq {a b x : V w} (h : asMore a b = some x) : val f a = val f b + val f x := by
  unfold asMore at h
  split at h
  · next p q =>
    have e : val f (.bin p .add q) = val f p + val f q := rfl
    split at h
    · next h' => simp only [Option.some.injEq] at h; subst h h'; exact e
    · split at h
      · next h' => simp only [Option.some.injEq] at h; subst h h'; rw [e, BitVec.add_comm]
      · simp at h
  · simp at h

/-- `a if c else b`, where the form of `b` is known. -/
def linPick (k : Known) (w : Nat) (l : Lin) (c : V 1) (a b : V w) : Lin :=
  if k.top ⟨1, c⟩ = 0 then l else
  match a, b with
  | .const x, .const y => .add w ⟨y.toNat, []⟩ (.times w (x - y).toNat (.one c))
  | a, b => match asMore a b with
    | some x => match x with
      | .const x => .add w l (.times w x.toNat (.one c))
      | x => .add w l (.one (.pick c x (.const 0)))
    | none => .one (.pick c a b)

/-- The low bits of a word, or a word with zeros in front. -/
def linCut (k : Known) (u w : Nat) (l : Lin) (a : V u) : Lin :=
  if w ≤ u then .times w 1 l else if k.below l (2 ^ u - 1) then l else .one (.extract 0 w a)

/-- `a` above `b` -/
def linApp (k : Known) (l r : Nat) (x y : Lin) (a : V l) (b : V r) : Lin :=
  if k.below y (2 ^ r - 1) then .add (l + r) y (.times (l + r) (2 ^ r) x) else .one (.append a b rfl)

/-- The form of a word. The first number only says how deep to look. -/
def lin (k : Known) : Nat → {w : Nat} → V w → Lin
  | 0, _, e => .one e
  | n + 1, w, e =>
    match asPick e with
    | some (c, a, b) => linPick k w (lin k n b) c a b
    | none =>
      match e with
      | .const v => ⟨v.toNat, []⟩
      | .bin a op b => match op with
        | .add => .add w (lin k n a) (lin k n b)
        | .mul => match b with
          | .const v => .times w v.toNat (lin k n a)
          | _ => .one e
        | _ => .one e
      | .un op a => match op with
        | .not => .minus w (lin k n a)
        | _ => .one e
      | .extract (w := u) s _ a => if s = 0 then linCut k u w (lin k n a) a else .one e
      | .append (l := l) (r := r) a b _ => linApp k l r (lin k n a) (lin k n b) a b
      | e => .one e

theorem exact_toNat {k : Known} (h : k.Holds f) {l : Lin} {e : V w} (hl : val f e = BitVec.ofNat w (l.nat f)) (hb : k.below l (2 ^ w - 1) = true) :
    (val f e).toNat = l.nat f := by
  have := k.below_le h hb
  have : 0 < 2 ^ w := Nat.two_pow_pos w
  rw [hl, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]

theorem bit_times (w : Nat) (c : BitVec 1) (x : BitVec w) : x * BitVec.ofNat w c.toNat = if c = 1#1 then x else 0#w := by
  rcases one_or c with rfl | rfl <;> simp

theorem nat_bit (w : Nat) (c : V 1) (x : BitVec w) :
    BitVec.ofNat w ((Lin.times w x.toNat (.one c)).nat f) = if val f c = 1#1 then x else 0#w := by
  rw [nat_times, BitVec.ofNat_toNat, BitVec.setWidth_eq, ← bit_times]
  simp [Lin.one, Lin.nat, total, Part.nat]

theorem bit_nat (b : BitVec 1) : (1 ≤ b.toNat ↔ b = 1#1) ∧ (b.toNat = 0 ↔ b = 0#1) := by revert b; decide

theorem linPick_eq {k : Known} (hk : k.Holds f) {w : Nat} {l : Lin} {c : V 1} {a b : V w} (h : val f b = BitVec.ofNat w (l.nat f)) :
    val f (.pick c a b) = BitVec.ofNat w ((linPick k w l c a b).nat f) := by
  unfold linPick
  split
  · next h' =>
    have := k.le_top hk ⟨1, c⟩
    have h0 : val f c = 0#1 := (bit_nat _).2.mp (by simp only [Part.nat] at this; omega)
    rw [val_pick, h0, ← h]; rfl
  split
  · next x y =>
    rw [nat_add, nat_bit]
    simp only [val_pick, val_const, Lin.nat, total, Nat.add_zero, BitVec.ofNat_toNat, BitVec.setWidth_eq]
    split
    · rw [BitVec.add_comm, BitVec.sub_add_cancel]
    · simp
  · split
    · next x hm =>
      split
      · next x => rw [nat_add, nat_bit, ← h, val_pick, asMore_eq hm]; split <;> simp
      · rw [nat_add, ← nat_one, ← h, val_pick, val_pick, asMore_eq hm]; split <;> simp
    · exact nat_one _

theorem linCut_eq {k : Known} (hk : k.Holds f) {u : Nat} (w : Nat) {l : Lin} {a : V u} (h : val f a = BitVec.ofNat u (l.nat f)) :
    val f (.extract 0 w a) = BitVec.ofNat w ((linCut k u w l a).nat f) := by
  unfold linCut
  split
  · next hu =>
    rw [nat_times, val_extract, h, BitVec.mul_comm]
    apply BitVec.eq_of_toNat_eq
    have : 2 ^ w ∣ 2 ^ u := Nat.pow_dvd_pow 2 hu
    simp [BitVec.extractLsb'_toNat, Nat.mod_mod_of_dvd _ this]
  · split
    · next hb =>
      rw [val_extract, ← exact_toNat hk h hb]
      apply BitVec.eq_of_toNat_eq
      simp [BitVec.extractLsb'_toNat]
    · exact nat_one _

theorem linApp_eq {k : Known} (hk : k.Holds f) {l r : Nat} {x y : Lin} {a : V l} {b : V r} (ha : val f a = BitVec.ofNat l (x.nat f))
    (hb : val f b = BitVec.ofNat r (y.nat f)) : val f (.append a b rfl : V (l + r)) = BitVec.ofNat (l + r) ((linApp k l r x y a b).nat f) := by
  unfold linApp
  split
  · next h =>
    rw [nat_add, nat_times, ← exact_toNat hk hb h]
    apply BitVec.eq_of_toNat_eq
    have h1 : (val f a).toNat = x.nat f % 2 ^ l := by rw [ha, BitVec.toNat_ofNat]
    have h2 := (val f b).isLt
    have h3 : val f (.append a b rfl : V (l + r)) = val f a ++ val f b := rfl
    rw [h3, BitVec.toNat_append, ← Nat.shiftLeft_add_eq_or_of_lt h2, Nat.shiftLeft_eq, h1, BitVec.toNat_add, BitVec.toNat_mul,
      BitVec.toNat_ofNat, BitVec.toNat_ofNat, BitVec.toNat_ofNat, ← Nat.mul_mod, ← Nat.add_mod, Nat.pow_add, Nat.mul_comm (2 ^ l)]
    have h4 : 2 ^ r * x.nat f % (2 ^ r * 2 ^ l) = 2 ^ r * (x.nat f % 2 ^ l) := Nat.mul_mod_mul_left ..
    have h5 : x.nat f % 2 ^ l < 2 ^ l := Nat.mod_lt _ (Nat.two_pow_pos l)
    have h6 : 2 ^ r * (x.nat f % 2 ^ l + 1) ≤ 2 ^ r * 2 ^ l := Nat.mul_le_mul_left _ h5
    rw [Nat.mul_add, Nat.mul_one] at h6
    have h7 : (val f b).toNat % (2 ^ r * 2 ^ l) = (val f b).toNat := Nat.mod_eq_of_lt (by omega)
    have h8 : ((val f b).toNat + 2 ^ r * (x.nat f % 2 ^ l)) % (2 ^ r * 2 ^ l) = (val f b).toNat + 2 ^ r * (x.nat f % 2 ^ l) := Nat.mod_eq_of_lt (by omega)
    rw [Nat.add_mod, h4, h7, h8, Nat.mul_comm (x.nat f % 2 ^ l), Nat.add_comm]
  · exact nat_one _

theorem lin_eq {k : Known} (h : k.Holds f) : ∀ (n : Nat) {w : Nat} (e : V w), val f e = BitVec.ofNat w ((lin k n e).nat f)
  | 0, _, e => nat_one e
  | n + 1, w, e => by
    have ih := @lin_eq k h n
    unfold lin
    split
    · next hp => rw [asPick_eq hp]; exact linPick_eq h (ih _)
    · split
      · simp [Lin.nat, total]
      · split
        · rw [nat_add, ← ih, ← ih]; rfl
        · split
          · rw [nat_times, ← ih, BitVec.ofNat_toNat, BitVec.setWidth_eq, BitVec.mul_comm]; rfl
          · exact nat_one _
        · exact nat_one _
      · split
        · rw [nat_minus, ← ih]; rfl
        · exact nat_one _
      · split
        · next h0 => subst h0; exact linCut_eq h _ (ih _)
        · exact nat_one _
      · next hw _ => subst hw; exact linApp_eq h (ih _) (ih _)
      · exact nat_one _

/-! ## Are two of them the same? -/

/-- Without these, if they are there. -/
def gone (w k : Nat) (a : Part) : Parts → Option Parts
  | [] => none
  | (m, b) :: r => if a = b ∧ m % 2 ^ w = k % 2 ^ w then some r else (gone w k a r).map ((m, b) :: ·)

theorem gone_eq (w k : Nat) (a : Part) : ∀ {l l' : Parts}, gone w k a l = some l' → BitVec.ofNat w (total f l) = BitVec.ofNat w (k * a.nat f + total f l')
  | [], _, h => by simp [gone] at h
  | (m, b) :: r, l', h => by
    unfold gone at h
    split at h
    · next h' =>
      simp only [Option.some.injEq] at h; subst h; obtain ⟨rfl, h'⟩ := h'
      simp only [total, BitVec.ofNat_add, BitVec.ofNat_mul, ofNat_same h']
    · simp only [Option.map_eq_some_iff] at h
      obtain ⟨r', hr, rfl⟩ := h
      have := gone_eq w k a hr
      simp only [total, BitVec.ofNat_add] at this ⊢
      rw [this]; ac_rfl

def alike (w : Nat) : Parts → Parts → Bool
  | [], l => l.all fun (k, _) => k % 2 ^ w == 0
  | (k, a) :: r, l => if k % 2 ^ w = 0 then alike w r l else match gone w k a l with
    | some l' => alike w r l'
    | none => false

theorem no_factor {w k : Nat} (h : k % 2 ^ w = 0) (x : Nat) : BitVec.ofNat w (k * x) = 0#w := by
  rw [BitVec.ofNat_mul, ofNat_same (b := 0) (by simpa using h)]; simp

theorem alike_eq (w : Nat) : ∀ a b, alike w a b = true → BitVec.ofNat w (total f a) = BitVec.ofNat w (total f b)
  | [], l, h => by
    induction l with
    | nil => rfl
    | cons x l ih =>
      obtain ⟨k, a⟩ := x
      simp only [alike, List.all_cons, Bool.and_eq_true, beq_iff_eq] at h ih
      simp only [total, BitVec.ofNat_add, no_factor h.1, BitVec.zero_add] at ih ⊢
      exact ih h.2
  | (k, a) :: r, l, h => by
    unfold alike at h
    split at h
    · next h' => simp only [total, BitVec.ofNat_add, no_factor h', BitVec.zero_add]; exact alike_eq w r l h
    · split at h
      · next l' hg => rw [gone_eq w k a hg, total, BitVec.ofNat_add, BitVec.ofNat_add, alike_eq w r l' h]
      · simp at h

def Lin.alike (w : Nat) (a b : Lin) : Bool := a.c % 2 ^ w == b.c % 2 ^ w && Blocks.alike w (tidy a.ts) (tidy b.ts)

theorem Lin.alike_eq {w : Nat} {a b : Lin} (h : a.alike w b = true) : BitVec.ofNat w (a.nat f) = BitVec.ofNat w (b.nat f) := by
  simp only [Lin.alike, Bool.and_eq_true, beq_iff_eq] at h
  have := Blocks.alike_eq (f := f) w _ _ h.2
  rw [total_tidy, total_tidy] at this
  rw [Lin.nat, Lin.nat, BitVec.ofNat_add, BitVec.ofNat_add, ofNat_same h.1, this]

/-! ## Is a bit always the same? -/

def deep : Nat := 1000000

def Known.fits (k : Known) (w : Nat) (l : Lin) : Bool := k.below l (2 ^ w - 1)

/-- `a` after `not` -/
def asNot (e : V 1) : Option (V 1) := match e with
  | .un op a => match op with | .not => some a | _ => none
  | _ => none

theorem asNot_eq {e a : V 1} (h : asNot e = some a) : val f e = ~~~val f a := by
  unfold asNot at h
  repeat' split at h
  all_goals first | (simp only [Option.some.injEq] at h; subst h; rfl) | simp at h

def sure : Nat → Known → V 1 → Option Bool
  | 0, _, _ => none
  | n + 1, k, e =>
    if k.ones.contains ⟨1, e⟩ then some true else if k.top ⟨1, e⟩ = 0 then some false else
    match asLt e with
    | some p =>
      let x := lin k deep p.2.1
      let y := lin k deep p.2.2
      if k.fits p.1 x && k.fits p.1 y then
        if k.least y x then some false else if k.least ⟨x.c + 1, x.ts⟩ y then some true else none
      else none
    | none => match asNot e with
      | some a => (sure n k a).map (!·)
      | none => match e with
        | .const v => some (v == 1)
        | .bin a op b => match op with
          | .and => match sure n k a with
            | some true => sure n k b
            | some false => some false
            | none => if sure n k b = some false then some false else none
          | .or => match sure n k a with
            | some true => some true
            | some false => sure n k b
            | none => match asNot a with
              | some c => if sure n { k with ones := k.ones.insert ⟨1, c⟩ } b = some true then some true else none
              | none => if sure n k b = some true then some true else none
          | _ => none
        | _ => none

theorem and_known (x : BitVec 1) : 0#1 &&& x = 0#1 ∧ x &&& 0#1 = 0#1 ∧ 1#1 &&& x = x := by revert x; decide
theorem or_known (x : BitVec 1) : 1#1 ||| x = 1#1 ∧ x ||| 1#1 = 1#1 ∧ 0#1 ||| x = x := by revert x; decide

theorem sure_lt {k : Known} (hk : k.Holds f) {e : V 1} {p : (w : Nat) × V w × V w} (he : asLt e = some p)
    (hf : (k.fits p.1 (lin k deep p.2.1) && k.fits p.1 (lin k deep p.2.2)) = true) :
    val f e = BitVec.ofBool (decide ((lin k deep p.2.1).nat f < (lin k deep p.2.2).nat f)) := by
  simp only [Bool.and_eq_true, Known.fits] at hf
  rw [asLt_eq he, val_lt, ← exact_toNat hk (lin_eq hk deep p.2.1) hf.1, ← exact_toNat hk (lin_eq hk deep p.2.2) hf.2]; rfl

theorem sure_eq : ∀ (n : Nat) {k : Known} (_ : k.Holds f) {e : V 1} {b : Bool}, sure n k e = some b → val f e = BitVec.ofBool b
  | 0, _, _, _, _, h => by simp [sure] at h
  | n + 1, k, hk, e, b, h => by
    have ih := @sure_eq n
    unfold sure at h
    split at h
    · next h' => cases h; exact (bit_nat _).1.mp (hk.ones ⟨1, e⟩ (Std.HashSet.mem_iff_contains.mpr h'))
    split at h
    · next h' =>
      cases h
      have := k.le_top hk ⟨1, e⟩
      exact (bit_nat _).2.mp (by simp only [Part.nat] at this; omega)
    split at h
    · next p he =>
      dsimp only at h
      split at h
      · next hf =>
        rw [sure_lt hk he hf]
        split at h
        · next hu => cases h; have := k.least_le hk hu; rw [decide_eq_false (by omega)]
        · split at h
          · next hu =>
            cases h
            have := k.least_le hk hu
            have e : (⟨(lin k deep p.2.1).c + 1, (lin k deep p.2.1).ts⟩ : Lin).nat f = (lin k deep p.2.1).nat f + 1 := by simp only [Lin.nat]; omega
            rw [decide_eq_true (by omega)]
          · cases h
      · cases h
    split at h
    · next a ha =>
      simp only [Option.map_eq_some_iff] at h
      obtain ⟨x, hx, rfl⟩ := h
      rw [asNot_eq ha, ih hk hx, not_ofBool]
    split at h
    · cases h; next v _ _ _ _ => rcases one_or v with rfl | rfl <;> rfl
    · split at h
      · next a c _ _ _ _ _ =>
        show val f a &&& val f c = _
        split at h
        · next ha => rw [ih hk ha, ih hk h]; exact (and_known _).2.2
        · next ha => cases h; rw [ih hk ha]; exact (and_known _).1
        · split at h
          · next hc => cases h; rw [ih hk hc]; exact (and_known _).2.1
          · cases h
      · next a c _ _ _ _ _ =>
        show val f a ||| val f c = _
        split at h
        · next ha => cases h; rw [ih hk ha]; exact (or_known _).1
        · next ha => rw [ih hk ha, ih hk h]; exact (or_known _).2.2
        · split at h
          · next d hd =>
            split at h
            · next hc =>
              cases h
              rw [asNot_eq hd]
              rcases one_or (val f d) with h0 | h1
              · rw [h0]; exact (or_known _).1
              · rw [ih (hk.more_ones (by simp only [Part.nat, h1]; decide)) hc]; exact (or_known _).2.1
            · cases h
          · split at h
            · next hc => cases h; rw [ih hk hc]; exact (or_known _).2.1
            · cases h
      · cases h
    · cases h

/-! ## What follows from what is known -/

def Known.sum (k : Known) (l : Lin) (n : Nat) : Known :=
  match l.ts with
  | [(m, a)] => if l.c = 0 ∧ m = 1 then { k with most := (a, n) :: k.most } else { k with sums := (l, n) :: k.sums }
  | ts => { k with sums := (⟨l.c, tidy ts⟩, n) :: k.sums }

theorem Known.sum_holds {k : Known} (h : k.Holds f) {l : Lin} {n : Nat} (hl : l.nat f ≤ n) : (k.sum l n).Holds f := by
  unfold Known.sum
  split
  · next m a e =>
    split
    · next h' => exact h.more_most (by simpa [Lin.nat, total, e, h'.1, h'.2] using hl)
    · exact h.more_sums hl
  · exact h.more_sums (by simpa [Lin.nat, total_tidy] using hl)

/-- Both ways to know that `l` is at most `m`. Only short ones are kept as they are, since each is tried for each question: two words of eight bytes and a bit more. -/
def Known.pair (k : Known) (l m : Lin) : Known :=
  let k := k.sum l (m.c + k.tops m.ts)
  if m.ts.isEmpty || l.ts.isEmpty || l.ts.length + m.ts.length > 20 then k else { k with pairs := (l, m) :: k.pairs }

theorem Known.pair_holds {k : Known} (h : k.Holds f) {l m : Lin} (hl : l.nat f ≤ m.nat f) : (k.pair l m).Holds f := by
  have h' : (k.sum l (m.c + k.tops m.ts)).Holds f := k.sum_holds h (by have := k.le_tops h m.ts; simp only [Lin.nat] at hl ⊢; omega)
  unfold Known.pair
  dsimp only
  split
  · exact h'
  · exact h'.more_pairs hl

/-- This is less. -/
def Known.less (k : Known) (w : Nat) (x y : V w) : Known :=
  let l := lin k deep x
  let m := lin k deep y
  if k.fits w l && k.fits w m then k.pair ⟨l.c + 1, l.ts⟩ m |>.sum l (m.c + k.tops m.ts - 1) else k

/-- The second is not more than the first. If the first is the second and something else, that has not wrapped. -/
def Known.more (k : Known) (w : Nat) (x y : V w) : Known :=
  let l := lin k deep x
  let m := lin k deep y
  let k' := if k.fits w l && k.fits w m then k.pair m l else k
  match asMore x y with
  | some z => let o := lin k deep z; if k.fits w m && k.fits w o then k'.sum ⟨m.c + o.c, o.ts ++ m.ts⟩ (2 ^ w - 1) else k'
  | none => k'

theorem Known.less_holds {k : Known} (h : k.Holds f) {w : Nat} {x y : V w} (hl : (val f x).toNat < (val f y).toNat) : (k.less w x y).Holds f := by
  unfold Known.less
  dsimp only
  split
  · next hf =>
    simp only [Bool.and_eq_true, Known.fits] at hf
    have hx := exact_toNat h (lin_eq h deep x) hf.1
    have hy := exact_toNat h (lin_eq h deep y) hf.2
    have := k.le_tops h (lin k deep y).ts
    refine Known.sum_holds (k.pair_holds h ?_) ?_ <;> simp only [Lin.nat] at hx hy ⊢ <;> omega
  · exact h

theorem Known.more_holds {k : Known} (h : k.Holds f) {w : Nat} {x y : V w} (hl : (val f y).toNat ≤ (val f x).toNat) : (k.more w x y).Holds f := by
  have h' : (if (k.fits w (lin k deep x) && k.fits w (lin k deep y)) = true then
      k.pair (lin k deep y) (lin k deep x) else k).Holds f := by
    split
    · next hf =>
      simp only [Bool.and_eq_true, Known.fits] at hf
      have hx := exact_toNat h (lin_eq h deep x) hf.1
      have hy := exact_toNat h (lin_eq h deep y) hf.2
      exact k.pair_holds h (by omega)
    · exact h
  unfold Known.more
  dsimp only
  split
  · next z hz =>
    split
    · next hf =>
      simp only [Bool.and_eq_true, Known.fits] at hf
      have hy := exact_toNat h (lin_eq h deep y) hf.1
      have hz' := exact_toNat h (lin_eq h deep z) hf.2
      refine Known.sum_holds h' ?_
      rw [asMore_eq hz, BitVec.toNat_add] at hl
      have l1 := (val f y).isLt
      have l2 := (val f z).isLt
      have : (val f y).toNat + (val f z).toNat < 2 ^ w := by
        apply Classical.byContradiction; intro hn
        rw [Nat.mod_eq_sub_mod (by omega), Nat.mod_eq_of_lt (by omega)] at hl; omega
      simp only [Lin.nat, total_append] at hy hz' ⊢; omega
    · exact h'
  · exact h'

/-- This bit is `b`. -/
def learn : Nat → Bool → V 1 → Known → Known
  | 0, _, _, k => k
  | n + 1, b, e, k =>
    match asLt e with
    | some p => if b then k.less p.1 p.2.1 p.2.2 else k.more p.1 p.2.1 p.2.2
    | none => match asNot e with
      | some a => learn n (!b) a k
      | none =>
        let one := if b then { k with ones := k.ones.insert ⟨1, e⟩ } else { k with most := (⟨1, e⟩, 0) :: k.most }
        match e with
        | .bin a op c => match op with
          | .and => if b then learn n true c (learn n true a k) else one
          | .or => if b then one else learn n false c (learn n false a k)
          | _ => one
        | _ => one

theorem learn_holds : ∀ (n : Nat) (b : Bool) (e : V 1) {k : Known}, k.Holds f → val f e = BitVec.ofBool b → (learn n b e k).Holds f
  | 0, _, _, _, h, _ => h
  | n + 1, b, e, k, h, he => by
    have ih := @learn_holds n
    have one : (if b = true then { k with ones := k.ones.insert (⟨1, e⟩ : Part) } else { k with most := ((⟨1, e⟩ : Part), 0) :: k.most } : Known).Holds f := by
      cases b
      · exact h.more_most (by simp only [Part.nat, he]; decide)
      · exact h.more_ones (by simp only [Part.nat, he]; decide)
    unfold learn
    split
    · next p ha =>
      rw [asLt_eq ha, val_lt] at he
      have e : (val f p.2.1).ult (val f p.2.2) = decide ((val f p.2.1).toNat < (val f p.2.2).toNat) := rfl
      rw [e] at he
      cases b
      · refine Known.more_holds h (Classical.byContradiction fun hn => ?_)
        rw [decide_eq_true (by omega)] at he; exact absurd he (by decide)
      · refine Known.less_holds h (Classical.byContradiction fun hn => ?_)
        rw [decide_eq_false (by omega)] at he; exact absurd he (by decide)
    split
    · next a ha => exact ih _ a h (by rw [← not_ofBool, ← he, asNot_eq ha, BitVec.not_not])
    dsimp only
    split
    · split
      · next a c _ _ _ =>
        cases b
        · exact one
        · have : val f a &&& val f c = 1#1 := he
          have z : ∀ x y : BitVec 1, x &&& y = 1#1 → x = 1#1 ∧ y = 1#1 := by decide
          exact ih _ c (ih _ a h (z _ _ this).1) (z _ _ this).2
      · next a c _ _ _ =>
        cases b
        · have : val f a ||| val f c = 0#1 := he
          have z : ∀ x y : BitVec 1, x ||| y = 0#1 → x = 0#1 ∧ y = 0#1 := by decide
          exact ih _ c (ih _ a h (z _ _ this).1) (z _ _ this).2
        · exact one
      · exact one
    · exact one

/-- `a`, if this asks whether bit `a` is 1. -/
def asIs (q : Q) : Option (V 1) := match q with
  | .literal (.bin (w := w) a op b) => if h : w = 1 then if q = Q.is (h ▸ a) then some (h ▸ a) else none else none
  | _ => none

theorem asIs_eq {q : Q} {a : V 1} (h : asIs q = some a) : valQ f q = decide (val f a = 1#1) := by
  unfold asIs at h
  repeat' split at h
  all_goals first
    | (next h' => simp only [Option.some.injEq] at h; subst h; rw [h', valQ_is])
    | simp at h

/-- The same for a question. The right part comes first, because `room` goes from few elements to many. -/
def learnQ : Q → Known → Known
  | .gate g p q, k => match g with
    | .and => learnQ p (learnQ q k)
    | .or => match p with
      | .not p => match asIs p with
        | some a => if sure deep k a = some true then learnQ q k else k
        | none => k
      | _ => k
    | _ => k
  | q, k => match asIs q with
    | some a => learn deep true a k
    | none => k

theorem learnQ_holds (q : Q) : ∀ {k : Known}, k.Holds f → valQ f q = true → (learnQ q k).Holds f := by
  have plain : ∀ (q : Q) {k : Known}, k.Holds f → valQ f q = true → (match asIs q with | some a => learn deep true a k | none => k : Known).Holds f := by
    intro q k h hq
    split
    · next a ha => rw [asIs_eq ha, decide_eq_true_eq] at hq; exact learn_holds _ _ _ h hq
    · exact h
  induction q with
  | gate g p q ihp ihq =>
    intro k h hq
    unfold learnQ
    split
    · have : (valQ f p && valQ f q) = true := hq
      rw [Bool.and_eq_true] at this
      exact ihp (ihq h this.2) this.1
    · split
      · next p' =>
        split
        · next a ha =>
          split
          · next hs =>
            have h1 : (!valQ f p' || valQ f q) = true := hq
            have h2 := sure_eq _ h hs
            rw [asIs_eq ha, h2] at h1
            exact ihq h (by simpa using h1)
          · exact h
        · exact h
      · exact h
    · exact h
  | literal p => intro k h hq; exact plain _ h hq
  | const b => intro k h hq; exact plain _ h hq
  | not q _ => intro k h hq; exact plain _ h hq
  | ite c x y _ _ _ => intro k h hq; exact plain _ h hq

/-- Can this be seen to be false? -/
def easy (k : Known) (q : Q) : Bool := match q with
  | .not q => match asIs q with
    | some a => sure deep k a == some true
    | none => match q with
      | .literal (.bin (w := w) a op b) => match op with
        | .eq => (lin k deep a).alike w (lin k deep b)
        | _ => false
      | _ => false
  | _ => false

theorem easy_false {k : Known} (h : k.Holds f) {q : Q} (he : easy k q = true) : valQ f q = false := by
  unfold easy at he
  split at he
  · next q =>
    show (!valQ f q) = false
    split at he
    · next a ha =>
      rw [asIs_eq ha, sure_eq _ h (by simpa using he)]; rfl
    · split at he
      · split at he
        · next a b _ _ =>
          show (!(val f a == val f b)) = false
          rw [lin_eq h deep a, lin_eq h deep b, Lin.alike_eq he]; simp
        · simp at he
      · simp at he
  · simp at he

/-! ## Is it worth a look?

A bit that says "the loop still runs" is used twice in the one for the next turn. In memory that is one thing, but whoever walks through it sees
twice as much with every turn. So first count, and leave a large question to the solver. Nothing depends on this for being right. -/

/-- What is left of `n` after a step for each part of a word that `lin` looks at. -/
def walk : Nat → Nat → {w : Nat} → V w → Nat
  | 0, _, _, _ => 0
  | _, 0, _, _ => 0
  | d + 1, n + 1, _, e => match asPick e with
    | some (_, _, b) => walk d n b
    | none => match e with
      | .bin a op b => match op with
        | .add => walk d (walk d n a) b
        | .mul => walk d n a
        | _ => n
      | .un _ a => walk d n a
      | .extract _ _ a => walk d n a
      | .append a b _ => walk d (walk d n a) b
      | _ => n

/-- The same for `sure` and a bit. -/
def walkBit : Nat → Nat → V 1 → Nat
  | 0, _, _ => 0
  | _, 0, _ => 0
  | d + 1, n + 1, e => match asLt e with
    | some p => walk deep (walk deep n p.2.1) p.2.2
    | none => match asNot e with
      | some a => walkBit d n a
      | none => match e with
        | .bin a _ b => walkBit d (walkBit d n a) b
        | _ => n

/-- The same for a question. -/
def walkQ : Nat → Q → Nat
  | 0, _ => 0
  | n + 1, q => match asIs q with
    | some a => walkBit deep n a
    | none => match q with
      | .literal (.bin a _ b) => walk deep (walk deep n a) b
      | .not q => walkQ n q
      | .gate _ p q => walkQ (min n (walkQ n p)) q
      | _ => n
termination_by _ q => sizeOf q

def small (q : Q) : Bool := walkQ 1000000 q != 0

theorem nothing : Known.Holds f {} := ⟨by simp, by simp, by simp, by simp⟩

end Blocks
