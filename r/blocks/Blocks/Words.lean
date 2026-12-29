import Blocks.Formula
/-! # Each formula of the checker means what the core says. Proofs only, nothing here has to be read to trust the result. -/
namespace Blocks
open Std.Tactic.BVDecide

/-- What a formula is worth, if this is what stands for the unknown parts. The library has the same with a table, see `eval_table`. -/
def val (f : Nat → BVExpr.PackedBitVec) : V w → BitVec w
  | .var idx => (f idx).bv.setWidth w
  | .const v => v
  | .extract s l e => (val f e).extractLsb' s l
  | .bin a op b => op.eval (val f a) (val f b)
  | .un op a => op.eval (val f a)
  | .append a b h => h ▸ (val f a ++ val f b)
  | .replicate n e h => h ▸ BitVec.replicate n (val f e)
  | .shiftLeft a b => val f a <<< val f b
  | .shiftRight a b => val f a >>> val f b
  | .arithShiftRight a b => BitVec.sshiftRight' (val f a) (val f b)

/-- The first `n + 1` of them as a table. -/
def table (f : Nat → α) : Nat → Lean.RArray α
  | 0 => .leaf (f 0)
  | n + 1 => .branch (n + 1) (table f n) (.leaf (f (n + 1)))

theorem get_table (f : Nat → α) : ∀ n i, i ≤ n → (table f n).get i = f i
  | 0, i, h => by simp_all [table, Lean.RArray.get]
  | n + 1, i, h => by
    simp only [table, Lean.RArray.get_eq_getImpl, Lean.RArray.getImpl]
    simp only [← Lean.RArray.get_eq_getImpl]
    by_cases h' : i < n + 1
    · simp [h', get_table f n i (by omega)]
    · have : i = n + 1 := by omega
      simp [this, Lean.RArray.get]

/-- A formula looks only at a table's beginning. -/
theorem eval_table (f : Nat → BVExpr.PackedBitVec) (e : V w) : ∃ n, ∀ m, n ≤ m → e.eval (table f m) = val f e := by
  induction e with
  | var idx => exact ⟨idx, fun m h => by rw [BVExpr.eval_var, BVExpr.Assignment.get, get_table f m idx h]; rfl⟩
  | const v => exact ⟨0, fun _ _ => rfl⟩
  | extract s l e ih => obtain ⟨n, h⟩ := ih; exact ⟨n, fun m hm => by simp [val, h m hm]⟩
  | bin a op b iha ihb =>
    obtain ⟨n, h⟩ := iha; obtain ⟨n', h'⟩ := ihb
    exact ⟨max n n', fun m hm => by simp [val, h m (by omega), h' m (by omega)]⟩
  | un op a ih => obtain ⟨n, h⟩ := ih; exact ⟨n, fun m hm => by simp [val, h m hm]⟩
  | append a b h iha ihb =>
    obtain ⟨n, h⟩ := iha; obtain ⟨n', h'⟩ := ihb
    exact ⟨max n n', fun m hm => by simp [val, BVExpr.eval, h m (by omega), h' m (by omega)]⟩
  | replicate k e h ih => obtain ⟨n, h⟩ := ih; exact ⟨n, fun m hm => by simp [val, BVExpr.eval, h m hm]⟩
  | shiftLeft a b iha ihb =>
    obtain ⟨n, h⟩ := iha; obtain ⟨n', h'⟩ := ihb
    exact ⟨max n n', fun m hm => by simp [val, BVExpr.eval, h m (by omega), h' m (by omega)]⟩
  | shiftRight a b iha ihb =>
    obtain ⟨n, h⟩ := iha; obtain ⟨n', h'⟩ := ihb
    exact ⟨max n n', fun m hm => by simp [val, BVExpr.eval, h m (by omega), h' m (by omega)]⟩
  | arithShiftRight a b iha ihb =>
    obtain ⟨n, h⟩ := iha; obtain ⟨n', h'⟩ := ihb
    exact ⟨max n n', fun m hm => by simp [val, BVExpr.eval, h m (by omega), h' m (by omega)]⟩

def valP (f : Nat → BVExpr.PackedBitVec) : BVPred → Bool
  | .bin a op b => op.eval (val f a) (val f b)
  | .getLsbD e i => (val f e).getLsbD i

def valQ (f : Nat → BVExpr.PackedBitVec) (q : Q) : Bool := BoolExpr.eval (valP f) q

theorem evalQ_table (f : Nat → BVExpr.PackedBitVec) (q : Q) : ∃ n, ∀ m, n ≤ m → BVLogicalExpr.eval (table f m) q = valQ f q := by
  induction q with
  | literal p =>
    cases p with
    | bin a op b =>
      obtain ⟨n, h⟩ := eval_table f a; obtain ⟨n', h'⟩ := eval_table f b
      exact ⟨max n n', fun m hm => by simp [valQ, valP, BVLogicalExpr.eval, BVPred.eval, h m (by omega), h' m (by omega)]⟩
    | getLsbD e i => obtain ⟨n, h⟩ := eval_table f e; exact ⟨n, fun m hm => by simp [valQ, valP, BVLogicalExpr.eval, BVPred.eval, h m hm]⟩
  | const b => exact ⟨0, fun _ _ => rfl⟩
  | not x ih => obtain ⟨n, h⟩ := ih; exact ⟨n, fun m hm => by have := h m hm; simp_all [valQ, BVLogicalExpr.eval]⟩
  | gate g x y ihx ihy =>
    obtain ⟨n, h⟩ := ihx; obtain ⟨n', h'⟩ := ihy
    exact ⟨max n n', fun m hm => by have := h m (by omega); have := h' m (by omega); simp_all [valQ, BVLogicalExpr.eval]⟩
  | ite c x y ihc ihx ihy =>
    obtain ⟨n, h⟩ := ihc; obtain ⟨n', h'⟩ := ihx; obtain ⟨n'', h''⟩ := ihy
    exact ⟨max n (max n' n''), fun m hm => by
      have := h m (by omega); have := h' m (by omega); have := h'' m (by omega); simp_all [valQ, BVLogicalExpr.eval]⟩

/-- **What a certificate is good for.** This is the only place where the library's checker comes in. -/
theorem never (q : Q) (cert : String) (h : Reflect.verifyBVExpr q cert = true) (f) : valQ f q = false := by
  obtain ⟨n, hn⟩ := evalQ_table f q
  rw [← hn n (Nat.le_refl n)]
  exact Reflect.unsat_of_verifyBVExpr_eq_true q cert h (table f n)

/-! ## The words that the library doesn't have -/

theorem one_or (c : BitVec 1) : c = 0#1 ∨ c = 1#1 := by revert c; decide

variable (f : Nat → BVExpr.PackedBitVec)

@[simp] theorem val_const (v : BitVec w) : val f (.const v) = v := rfl
@[simp] theorem val_extract (e : V w) : val f (.extract s l e) = (val f e).extractLsb' s l := rfl
@[simp] theorem val_or (a b : V w) : val f (V.or a b) = val f a ||| val f b := rfl
@[simp] theorem val_and (a b : V w) : val f (V.and a b) = val f a &&& val f b := rfl
@[simp] theorem val_not (a : V w) : val f (V.not a) = ~~~ val f a := rfl
@[simp] theorem val_add (a b : V w) : val f (V.add a b) = val f a + val f b := rfl
@[simp] theorem val_append (a : V v) (b : V w) : val f (.append a b rfl) = val f a ++ val f b := rfl

theorem bit_of (n w : Nat) (h : n < 2 ^ (1 + w)) : n >>> w % 2 = if 2 ^ w ≤ n then 1 else 0 := by
  rw [Nat.shiftRight_eq_div_pow]
  have h2 : 2 ^ (1 + w) = 2 * 2 ^ w := by rw [Nat.pow_add, Nat.pow_one]
  have hp : 0 < 2 ^ w := Nat.two_pow_pos w
  split
  · have : n / 2 ^ w = 1 := by
      apply Nat.div_eq_of_lt_le <;> omega
    simp [this]
  · simp [Nat.div_eq_of_lt (by omega : n < 2 ^ w)]

theorem top_of (y : BitVec (1 + w)) : y.extractLsb' w 1 = BitVec.ofBool (decide (2 ^ w ≤ y.toNat)) := by
  apply BitVec.eq_of_toNat_eq
  rw [BitVec.extractLsb'_toNat, Nat.pow_one, bit_of _ _ y.isLt]
  by_cases h : 2 ^ w ≤ y.toNat <;> simp [h]

theorem not_ofBool (b : Bool) : ~~~ BitVec.ofBool b = BitVec.ofBool !b := by cases b <;> rfl

theorem toNat_front (x : BitVec w) : (0#1 ++ x).toNat = x.toNat := by simp

@[simp] theorem val_eq (a b : V w) : val f (V.eq a b) = BitVec.ofBool (val f a == val f b) := by
  have hx : ∀ x : BitVec w, ((0#1 ++ x) + (0#1 ++ BitVec.allOnes w)).extractLsb' w 1 = BitVec.ofBool (x != 0#w) := by
    intro x
    have h2 : 2 ^ (1 + w) = 2 * 2 ^ w := by rw [Nat.pow_add, Nat.pow_one]
    have hp : 0 < 2 ^ w := Nat.two_pow_pos w
    have hl := x.isLt
    rw [top_of, BitVec.toNat_add, toNat_front, toNat_front, BitVec.toNat_allOnes, Nat.mod_eq_of_lt (by omega)]
    congr 1
    rw [Bool.eq_iff_iff, decide_eq_true_eq, bne_iff_ne]
    constructor
    · intro h h'; subst h'; simp only [BitVec.toNat_zero] at h; omega
    · intro h
      have : x.toNat ≠ 0 := fun h' => h (BitVec.eq_of_toNat_eq (by simpa using h'))
      omega
  have : val f (V.eq a b) = ~~~ (((0#1 ++ (val f a ^^^ val f b)) + (0#1 ++ BitVec.allOnes w)).extractLsb' w 1) := rfl
  rw [this, hx, not_ofBool]
  congr 1
  by_cases h : val f a = val f b
  · simp [h]
  · have : val f a ^^^ val f b ≠ 0#w := fun h' => h (BitVec.xor_eq_zero_iff.mp h')
    have h1 : (val f a ^^^ val f b != 0#w) = true := by simpa using this
    have h2 : (val f a == val f b) = false := by simpa using h
    rw [h1, h2]; rfl

@[simp] theorem val_lt (a b : V w) : val f (V.lt a b) = BitVec.ofBool ((val f a).ult (val f b)) := by
  have h2 : 2 ^ (1 + w) = 2 * 2 ^ w := by rw [Nat.pow_add, Nat.pow_one]
  have hp : 0 < 2 ^ w := Nat.two_pow_pos w
  have : val f (V.lt a b) = ~~~ (((0#1 ++ val f b) + ~~~ (0#1 ++ val f a)).extractLsb' w 1) := rfl
  have ha := (val f a).isLt
  have hb := (val f b).isLt
  rw [this, top_of, not_ofBool, BitVec.toNat_add, BitVec.toNat_not, toNat_front, toNat_front]
  congr 1
  show _ = decide ((val f a).toNat < (val f b).toNat)
  by_cases h : (val f a).toNat < (val f b).toNat
  · have : ((val f b).toNat + (2 ^ (1 + w) - 1 - (val f a).toNat)) % 2 ^ (1 + w) = (val f b).toNat - (val f a).toNat - 1 := by
      rw [Nat.mod_eq_sub_mod (by omega), Nat.mod_eq_of_lt (by omega)]; omega
    rw [this, decide_eq_false (by omega), decide_eq_true h]; rfl
  · rw [Nat.mod_eq_of_lt (by omega), decide_eq_true (by omega), decide_eq_false h]; rfl

@[simp] theorem val_pick (c : V 1) (a b : V w) : val f (V.pick c a b) = if val f c = 1#1 then val f a else val f b := by
  have hm : ∀ (m : BitVec 1) (h : w = 1 * w), (h ▸ BitVec.replicate w m : BitVec w) = if m = 1#1 then BitVec.allOnes w else 0#w := by
    intro m h
    apply BitVec.eq_of_getLsbD_eq
    intro i hi
    have : (h ▸ BitVec.replicate w m : BitVec w).getLsbD i = (BitVec.replicate w m).getLsbD i := by
      have : ∀ (v : Nat) (h : w = v) (x : BitVec v), (h ▸ x : BitVec w).getLsbD i = x.getLsbD i := by intro v h x; subst h; rfl
      exact this _ h _
    rw [this, BitVec.getLsbD_replicate]
    rcases one_or m with rfl | rfl <;> simp [hi, Nat.mod_one]
  have : val f (V.pick c a b) = ((Nat.one_mul w).symm ▸ BitVec.replicate w (val f c) : BitVec w) &&& val f a
      ||| ~~~ ((Nat.one_mul w).symm ▸ BitVec.replicate w (val f c) : BitVec w) &&& val f b := rfl
  rw [this, hm _ (Nat.one_mul w).symm]
  split <;> simp

/-! ## What is put together with less -/

@[simp] theorem val_no (a : V w) : val f (V.no a) = ~~~ val f a := by
  unfold V.no
  split
  · rfl
  · split
    · rfl
    · exact (BitVec.not_not).symm
  · rfl

@[simp] theorem val_both (a b : V w) : val f (V.both a b) = val f a &&& val f b := by
  unfold V.both
  split
  · next h => subst h; simp
  · split
    · next h => subst h; simp
    · rfl

@[simp] theorem val_either (a b : V w) : val f (V.either a b) = val f a ||| val f b := by
  unfold V.either
  split
  · next h => subst h; simp
  · split
    · next h => subst h; simp
    · rfl

theorem all_xor (x : BitVec w) : BitVec.allOnes w ^^^ x = ~~~x ∧ x ^^^ BitVec.allOnes w = ~~~x := by
  constructor <;> apply BitVec.eq_of_getLsbD_eq <;> intro i hi <;> simp [hi]

@[simp] theorem val_other (a b : V w) : val f (V.other a b) = val f a ^^^ val f b := by
  unfold V.other
  split
  · next h => subst h; simp [(all_xor _).1]
  · split
    · next h => subst h; simp [(all_xor _).2]
    · rfl

@[simp] theorem val_op (o : Op) (a b : V w) : val f (V.op o a b) = o.on (val f a) (val f b) := by
  cases o <;> simp only [V.op, Op.on, val_either, val_both, val_other, val_add] <;> try rfl
  unfold V.sub
  split
  · next h => subst h; simp [BitVec.allOnes_sub_eq_not]
  · simp only [val_add, val_not, val_const]
    rw [BitVec.sub_eq_add_neg, BitVec.neg_eq_not_add]; rfl

theorem val_anyOf (g : Nat → V 1) (h : Nat → BitVec 1) : ∀ n, (∀ j, j < n → val f (g j) = h j) → val f (V.anyOf g n) = anyOf h n
  | 0, _ => rfl
  | n + 1, H => by simp [V.anyOf, anyOf, val_anyOf g h n (fun j hj => H j (by omega)), H n (by omega)]

theorem val_sumOf (g : Nat → V w) (h : Nat → BitVec w) : ∀ n, (∀ j, j < n → val f (g j) = h j) → val f (V.sumOf g n) = sumOf h n
  | 0, _ => rfl
  | n + 1, H => by simp [V.sumOf, sumOf, val_sumOf g h n (fun j hj => H j (by omega)), H n (by omega)]

theorem val_firstOf (v : Nat) (g : Nat → V 1) (h : Nat → BitVec 1) (H : ∀ j, val f (g j) = h j) :
    ∀ n a, val f (V.firstOf v g n a) = firstOf v h n a
  | 0, _ => rfl
  | n + 1, a => by simp [V.firstOf, firstOf, val_firstOf v g h H n (a + 1), H a]

@[simp] theorem val_choose (c : V 1) (a b : V w) : val f (V.choose c a b) = if val f c = 1#1 then val f a else val f b := by
  unfold V.choose
  split
  · next h => subst h; simp
  · split
    · next h => subst h; simp
    · exact val_pick f c a b

theorem val_app {l r : Nat} (a : V l) (b : V r) (h : w = l + r) : val f (.append a b h) = h ▸ (val f a ++ val f b) := rfl

theorem cut_app {l r : Nat} (a : BitVec l) (b : BitVec r) (s v : Nat) :
    (s + v ≤ r → (a ++ b).extractLsb' s v = b.extractLsb' s v) ∧ (r ≤ s → (a ++ b).extractLsb' s v = a.extractLsb' (s - r) v) := by
  constructor <;> intro h <;> apply BitVec.eq_of_getLsbD_eq <;> intro i hi <;> simp only [BitVec.getLsbD_extractLsb', BitVec.getLsbD_append, hi, decide_true, Bool.true_and]
  · rw [ite_eq_left (by omega)]
  · rw [ite_eq_right (by omega)]; congr 1; omega

@[simp] theorem val_cut (s v : Nat) (e : V w) : val f (V.cut s v e) = (val f e).extractLsb' s v := by
  induction e generalizing s with
  | extract s' len a ih =>
    unfold V.cut
    split
    · next h => obtain ⟨rfl, rfl⟩ := h; simp
    · dsimp only; split
      · next h' =>
        rw [ih]; apply BitVec.eq_of_getLsbD_eq; intro i hi
        simp only [val_extract, BitVec.getLsbD_extractLsb', hi, decide_true, Bool.true_and, show s + i < len by omega]; congr 1; omega
      · rfl
  | append a b h iha ihb =>
    unfold V.cut
    split
    · next h => obtain ⟨rfl, rfl⟩ := h; simp
    · subst h; dsimp only; split
      · next h' => rw [ihb, val_app]; exact ((cut_app _ _ s v).1 h').symm
      · split
        · next h' => rw [iha, val_app]; exact ((cut_app _ _ s v).2 h').symm
        · rfl
  | _ => unfold V.cut; split <;> first | rfl | (next h => obtain ⟨rfl, rfl⟩ := h; simp)

@[simp] theorem val_cat {v w : Nat} (a : V v) (b : V w) : val f (V.cat a b) = val f a ++ val f b := by
  unfold V.cat
  split
  · rfl
  · next s _ x t _ y =>
    split
    · next h =>
      subst h
      split
      · next h' =>
        obtain ⟨rfl, rfl⟩ := h'
        rw [val_cut]; apply BitVec.eq_of_getLsbD_eq; intro i hi
        simp only [val_extract, BitVec.getLsbD_extractLsb', BitVec.getLsbD_append, hi, decide_true, Bool.true_and]
        split
        · next h' => simp [h']
        · next h' => rw [show ∀ t, t + w + (i - w) = t + i by omega]; simp [show i - w < v by omega]
      · rfl
    · rfl
  · rfl

@[simp] theorem val_same (a b : V w) : val f (V.same a b) = BitVec.ofBool (val f a == val f b) := by
  unfold V.same
  split
  · rw [val_eq]; congr 1; exact Bool.beq_comm
  · exact val_eq f a b

/-! ## Questions -/

@[simp] theorem valQ_is (a : V 1) : valQ f (Q.is a) = decide (val f a = 1#1) := by
  simp [valQ, Q.is, valP, BVBinPred.eval]; rfl
@[simp] theorem valQ_differ (a b : V w) : valQ f (Q.differ a b) = decide (val f a ≠ val f b) := by
  simp [valQ, Q.differ, valP, BVBinPred.eval]; rfl
@[simp] theorem valQ_and (a b : Q) : valQ f (Q.and a b) = (valQ f a && valQ f b) := rfl
@[simp] theorem valQ_not (a : Q) : valQ f (.not a) = !valQ f a := rfl

end Blocks
