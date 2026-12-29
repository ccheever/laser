import Blocks.Checker
/-! # What the checker works out about a run is what the run does. Proofs only. -/
namespace Blocks
open Std.Tactic.BVDecide
variable {Γ : Sig}
set_option linter.deprecated false

/-! ## Something stands for each unknown part -/

theorem cell_inj : ∀ {p q c d : Nat}, 2 ^ p * (2 * c + 1) = 2 ^ q * (2 * d + 1) → p = q ∧ c = d
  | 0, 0, _, _, h => by simp at h; omega
  | 0, q + 1, c, d, h => by rw [Nat.pow_succ, Nat.mul_right_comm] at h; simp at h; omega
  | p + 1, 0, c, d, h => by rw [Nat.pow_succ, Nat.mul_right_comm] at h; simp at h; omega
  | p + 1, q + 1, c, d, h => by
    have : 2 ^ p * (2 * c + 1) = 2 ^ q * (2 * d + 1) := by
      rw [Nat.pow_succ, Nat.pow_succ, Nat.mul_right_comm, Nat.mul_right_comm (2 ^ q)] at h; omega
    have := cell_inj this; omega

/-- `σ` is the state before the turns, and `i` the first of them. -/
structure Stands (f : Nat → BVExpr.PackedBitVec) (i : Nat) (σ : St Γ) : Prop where
  turn : f turnAtom = ⟨BitVec.ofNat 64 i⟩
  len : ∀ p, f (lenAtom p) = ⟨BitVec.ofNat 64 (σ.len p)⟩
  var : ∀ x, f (varAtom x) = ⟨σ.var x⟩
  mem : ∀ p c, f (memAtom p c) = ⟨σ.mem p (i + c)⟩
  fit : ∀ p c, f (fitAtom p c) = ⟨BitVec.ofBool (decide (i + c ≤ σ.len p))⟩

open Classical in
theorem stands (i : Nat) (σ : St Γ) (t : Tmp Γ) : ∃ f, Stands f i σ ∧ ∀ x l, l < 16 → f (regAtom x l) = ⟨t x l⟩ := by
  let cell (a : Nat × Nat) : BVExpr.PackedBitVec := ⟨σ.mem a.1 (i + a.2)⟩
  let room (a : Nat × Nat) : BVExpr.PackedBitVec := ⟨BitVec.ofBool (decide (i + a.2 ≤ σ.len a.1))⟩
  let f (n : Nat) : BVExpr.PackedBitVec :=
    if n % 5 = 1 then ⟨BitVec.ofNat 64 (σ.len (n / 5))⟩
    else if n % 5 = 2 then ⟨σ.var (n / 5)⟩
    else if n % 5 = 4 then ⟨t (n / 5 / 16) (n / 5 % 16)⟩
    else if h : ∃ a : Nat × Nat, n / 5 = 2 ^ a.1 * (2 * a.2 + 1) then (if n % 5 = 0 then cell h.choose else room h.choose)
    else ⟨BitVec.ofNat 64 i⟩
  have pick : ∀ n p c, n = 2 ^ p * (2 * c + 1) → ∀ h : ∃ a : Nat × Nat, n = 2 ^ a.1 * (2 * a.2 + 1), h.choose = (p, c) := by
    intro n p c hn h
    have := cell_inj (hn.symm.trans h.choose_spec)
    exact Prod.ext this.1.symm this.2.symm
  refine ⟨f, ⟨?_, ?_, ?_, ?_, ?_⟩, ?_⟩
  · have : ¬ ∃ a : Nat × Nat, turnAtom / 5 = 2 ^ a.1 * (2 * a.2 + 1) := by
      rintro ⟨a, h⟩
      have := Nat.mul_pos (Nat.two_pow_pos a.1) (by omega : 0 < 2 * a.2 + 1)
      simp only [turnAtom] at h; omega
    show (if turnAtom % 5 = 1 then _ else _) = _
    rw [if_neg (by decide), if_neg (by decide), if_neg (by decide), dif_neg this]
  · intro p
    have h1 : lenAtom p % 5 = 1 := by unfold lenAtom; omega
    have h2 : lenAtom p / 5 = p := by unfold lenAtom; omega
    show (if lenAtom p % 5 = 1 then _ else _) = _
    rw [if_pos h1, h2]
  · intro x
    have h1 : varAtom x % 5 = 2 := by unfold varAtom; omega
    have h2 : varAtom x / 5 = x := by unfold varAtom; omega
    show (if varAtom x % 5 = 1 then _ else if varAtom x % 5 = 2 then _ else _) = _
    rw [if_neg (by omega), if_pos h1, h2]
  · intro p c
    have h1 : memAtom p c % 5 = 0 := by unfold memAtom; omega
    have h2 : memAtom p c / 5 = 2 ^ p * (2 * c + 1) := by unfold memAtom; omega
    have h : ∃ a : Nat × Nat, memAtom p c / 5 = 2 ^ a.1 * (2 * a.2 + 1) := ⟨(p, c), h2⟩
    show (if memAtom p c % 5 = 1 then _ else if memAtom p c % 5 = 2 then _ else _) = _
    rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), dif_pos h, if_pos h1]
    exact congrArg cell (pick _ p c h2 h)
  · intro p c
    have h1 : fitAtom p c % 5 = 3 := by unfold fitAtom; omega
    have h2 : fitAtom p c / 5 = 2 ^ p * (2 * c + 1) := by unfold fitAtom; omega
    have h : ∃ a : Nat × Nat, fitAtom p c / 5 = 2 ^ a.1 * (2 * a.2 + 1) := ⟨(p, c), h2⟩
    show (if fitAtom p c % 5 = 1 then _ else if fitAtom p c % 5 = 2 then _ else _) = _
    rw [if_neg (by omega), if_neg (by omega), if_neg (by omega), dif_pos h, if_neg (by omega)]
    exact congrArg room (pick _ p c h2 h)
  · intro x l hl
    have h1 : regAtom x l % 5 = 4 := by unfold regAtom; omega
    have h2 : regAtom x l / 5 / 16 = x := by unfold regAtom; omega
    have h3 : regAtom x l / 5 % 16 = l := by unfold regAtom; omega
    show (if regAtom x l % 5 = 1 then _ else if regAtom x l % 5 = 2 then _ else if regAtom x l % 5 = 4 then _ else _) = _
    rw [if_neg (by omega), if_neg (by omega), if_pos h1, h2, h3]

/-! ## Looking something up -/

variable (f : Nat → BVExpr.PackedBitVec)

theorem val_atom {w n : Nat} {b : BitVec w} (h : f n = ⟨b⟩) : val f (.var n : V w) = b := by
  show (f n).bv.setWidth w = b
  rw [h]; exact BitVec.setWidth_eq b

theorem val_cast {a b : Nat} (h : a = b) (v : V a) : val f (h ▸ v : V b) = h ▸ val f v := by subst h; rfl

theorem look_put {β : Nat → Nat} (r : (x : Nat) → V (β x)) (g : (x : Nat) → BitVec (β x)) (x : Nat) (v : V (β x)) (b : BitVec (β x))
    (hv : val f v = b) (H : ∀ y, val f (r y) = g y) (y : Nat) : val f (if h : x = y then h ▸ v else r y) = put (β := fun x => BitVec (β x)) g x b y := by
  unfold put
  by_cases h : x = y
  · subst h; simp [hv]
  · simp [h, H]

theorem getD_ofFn {n : Nat} (g : Nat → α) (l : Nat) (d : α) : (Array.ofFn fun k : Fin n => g k).getD l d = if l < n then g l else d := by
  by_cases h : l < n <;> simp [Array.getD, h]

theorem upTo_get (n : Nat) (f : Nat → BitVec w) : ((upTo n f).getD · 0) = fun j => if j < n then f j else 0 := funext fun j => getD_ofFn f j 0

theorem look_store (p : Nat) (r : List ((p : Nat) × Nat × V (Γ.mem p))) : ∀ (n b : Nat) (v : Nat → V (Γ.mem p)) (q c : Nat),
    lookMem (List.ofFn (fun l : Fin n => (⟨p, b + l, v l⟩ : (p : Nat) × Nat × V (Γ.mem p))) ++ r) q c =
      if h : p = q then (if b ≤ c ∧ c < b + n then h ▸ v (c - b) else lookMem r q c) else lookMem r q c
  | 0, b, v, q, c => by
    have : ¬ (b ≤ c ∧ c < b + 0) := by omega
    simp only [List.ofFn_zero, List.nil_append, if_neg this]; split <;> rfl
  | n + 1, b, v, q, c => by
    have ih := look_store p r n (b + 1) (fun l => v (l + 1)) q c
    rw [List.ofFn_succ, List.cons_append]
    have e : (List.ofFn fun i : Fin n => (⟨p, b + ↑i.succ, v ↑i.succ⟩ : (p : Nat) × Nat × V (Γ.mem p))) =
        List.ofFn fun l : Fin n => ⟨p, b + 1 + ↑l, v (↑l + 1)⟩ := by
      congr 1; funext l; simp only [Fin.val_succ]; rw [show b + (↑l + 1) = b + 1 + ↑l by omega]
    simp only [lookMem, e, ih, Fin.val_zero, Nat.add_zero]
    by_cases h : p = q
    · subst h
      by_cases h0 : b = c
      · subst h0; simp
      · by_cases h1 : b + 1 ≤ c ∧ c < b + 1 + n
        · have h2 : b ≤ c ∧ c < b + (n + 1) := by omega
          have h3 : c - (b + 1) + 1 = c - b := by omega
          simp [h0, h1, h2, h3]
        · have h2 : ¬ (b ≤ c ∧ c < b + (n + 1)) := by omega
          simp [h0, h1, h2]
    · simp [h]

/-! ## One step -/

/-- `s` is what the checker has worked out, `σ` and `t` are where the run is. Turn `i` was the first one, from `σ₀`. -/
structure Rel (i : Nat) (σ₀ : St Γ) (s : Sy Γ) (σ : St Γ) (t : Tmp Γ) : Prop where
  go : val f s.go = 1#1 ↔ σ.out = .go
  ret : val f s.ret = 1#1 ↔ ∃ v, σ.out = .ret v
  value : ∀ v, σ.out = .ret v → val f s.value = v
  len : σ.len = σ₀.len
  var : ∀ x, val f (lookVar s.var x) = σ.var x
  mem : ∀ p c, val f (lookMem s.mem p c) = σ.mem p (i + c)
  low : ∀ p a, a < i → σ.mem p a = σ₀.mem p a
  tmp : σ.out = .go → ∀ x l, val f (lookTmp s.tmp x l) = t x l

variable {f} {i : Nat} {σ₀ σ : St Γ} {s : Sy Γ} {t : Tmp Γ}

theorem start (hs : Stands f i σ₀) (hg : σ₀.out = .go) : Rel f i σ₀ {} σ₀ fun _ _ => 0 where
  go := by simp [hg]
  ret := by simp [hg]
  value := by simp [hg]
  len := rfl
  var x := val_atom f (hs.var x)
  mem p c := val_atom f (hs.mem p c)
  low _ _ _ := rfl
  tmp _ _ _ := rfl

theorem sym_eval (hs : Stands f i σ₀) (h : Rel f i σ₀ s σ t) (hg : σ.out = .go) (j : Nat) {w : Nat} (e : Ex Γ w) :
    ∀ l, val f (e.sym j s l) = e.eval (i + j) σ t l := by
  induction e with
  | lit v => intro l; rfl
  | var x => intro l; exact h.var x
  | tmp x => intro l; exact h.tmp hg x l
  | turn => intro l; simp [Ex.sym, Ex.eval, val_atom f hs.turn, BitVec.ofNat_add]
  | len p => intro l; simp [Ex.sym, Ex.eval, val_atom f (hs.len p), h.len]
  | bin o a b iha ihb => intro l; simp [Ex.sym, Ex.eval, iha, ihb]
  | eq a b iha ihb => intro l; simp [Ex.sym, Ex.eval, iha, ihb]
  | lt a b iha ihb => intro l; simp [Ex.sym, Ex.eval, iha, ihb]
  | pick c a b ihc iha ihb => intro l; simp [Ex.sym, Ex.eval, ihc, iha, ihb]
  | cut k v a ih => intro l; simp [Ex.sym, Ex.eval, ih]
  | join a ih => intro l; simp only [Ex.sym, Ex.eval, val_cat, ih]
  | half v a ih => intro l; simp [Ex.sym, Ex.eval, ih]
  | cat a b iha ihb => intro l; simp only [Ex.sym, Ex.eval, val_cat, iha, ihb]
  | mix n m a b iha ihb => intro l; simp only [Ex.sym, Ex.eval]; split <;> simp [iha, ihb]
  | any n a ih => intro l; exact val_anyOf f _ _ n fun j _ => ih j
  | sum n a ih => intro l; exact val_sumOf f _ _ n fun j _ => ih j
  | first n v a ih => intro l; exact val_firstOf f v _ _ ih n 0

theorem val_fits (hs : Stands f i σ₀) (h : Rel f i σ₀ s σ t) (p c : Nat) : val f (fits p c) = 1#1 ↔ i + c ≤ σ.len p := by
  rw [fits, val_atom f (hs.fit p c), h.len]
  by_cases h' : i + c ≤ σ₀.len p <;> simp [h']

theorem and_one (a b : BitVec 1) : a &&& b = 1#1 ↔ a = 1#1 ∧ b = 1#1 := by revert a b; decide
theorem or_one (a b : BitVec 1) : a ||| b = 1#1 ↔ a = 1#1 ∨ b = 1#1 := by revert a b; decide
theorem not_one (a : BitVec 1) : ~~~a = 1#1 ↔ a ≠ 1#1 := by revert a; decide

theorem look_tmp (r : List ((x : Nat) × Array (V (Γ.tmp x)))) (H : ∀ y l, val f (lookTmp r y l) = t y l) (x n : Nat) (w : Nat → V (Γ.tmp x))
    (g : Nat → BitVec (Γ.tmp x)) (hw : ∀ l, l < n → val f (w l) = g l) (y l : Nat) :
    val f (lookTmp (⟨x, Array.ofFn fun k : Fin n => w k⟩ :: r) y l) = put (β := fun x => Nat → BitVec (Γ.tmp x)) t x (fun l => if l < n then g l else 0) y l := by
  unfold put
  simp only [lookTmp]
  by_cases h : x = y
  · subst h
    simp only [dite_true, getD_ofFn w]
    by_cases hl : l < n <;> simp [hl, hw]
  · simp [h, H]

theorem put_same {β : Nat → Type} (g : (x : Nat) → β x) (x : Nat) : put g x (g x) = g := by
  funext y; unfold put; split
  · next h => subst h; rfl
  · rfl

/-- A program that stops here, whatever it had worked out. -/
theorem Rel.stop (h : Rel f i σ₀ s σ t) (hg : σ.out = .go) (l : Nat) {s' : Sy Γ} (h1 : val f s'.go ≠ 1#1) (h2 : s'.ret = s.ret) (h3 : s'.var = s.var)
    (h4 : ∀ p c, val f (lookMem s'.mem p c) = val f (lookMem s.mem p c)) : Rel f i σ₀ s' { σ with out := .stop l } t where
  go := by simp [h1]
  ret := by have := h.ret; rw [h2]; simp_all
  value := by simp
  len := h.len
  var := by rw [h3]; exact h.var
  mem p c := by rw [h4]; exact h.mem p c
  low := h.low
  tmp := by simp

/-- The step is taken. With `calm` it is known that it neither stops nor returns. -/
theorem step_rel (hs : Stands f i σ₀) (h : Rel f i σ₀ s σ t) (hg : σ.out = .go) (calm : Bool) (j : Nat) (st : Step Γ)
    (hc : calm = true → (st.run (i + j) σ t).1.out = .go) :
    Rel f i σ₀ (st.sym calm j s) (st.run (i + j) σ t).1 (st.run (i + j) σ t).2 := by
  have hgo : val f s.go = 1#1 := h.go.mpr hg
  have hr : val f s.ret ≠ 1#1 := by rw [Ne, h.ret, hg]; simp
  have ev := fun {w : Nat} (e : Ex Γ w) (l : Nat) => sym_eval hs h hg j e l
  cases st with
  | tmp x n e =>
    refine { h with tmp := fun _ y l => ?_ }
    simp only [Step.run, upTo_get]
    exact look_tmp s.tmp (h.tmp hg) x n _ _ (fun l _ => ev e l) y l
  | load on m x n p off hw =>
    have hf := val_fits hs h p (j + off + n)
    rw [show i + (j + off + n) = i + j + off + n by omega] at hf
    have lanes : ∀ y l, val f (lookTmp ((Step.load on m x n p off hw).sym calm j s).tmp y l) =
        put (β := fun x => Nat → BitVec (Γ.tmp x)) t x (fun l => if l < n then (if on.eval (i + j) σ t 0 = 1#1 then hw ▸ σ.mem p (i + j + off + l) else 0) else 0) y l :=
      look_tmp s.tmp (h.tmp hg) x n (fun l => .choose (on.sym j s 0) (hw ▸ lookMem s.mem p (j + off + l)) (.const 0)) _ (fun l _ => by
        simp only [val_choose, ev, val_cast, h.mem, val_const]
        rw [show i + (j + off + l) = i + j + off + l by omega])
    by_cases ho : on.eval (i + j) σ t 0 = 1#1
    · by_cases hl : i + j + off + n ≤ σ.len p
      · have : (Step.load on m x n p off hw).run (i + j) σ t = (σ, put t x fun l => if l < n then hw ▸ σ.mem p (i + j + off + l) else 0) := by
          simp only [Step.run, ho, hl, ite_true, upTo_get]
        rw [this]
        refine { h with go := ?_, tmp := fun _ y l => ?_ }
        · cases calm <;> simp [Step.sym, and_one, or_one, not_one, hgo, hg, hf.mpr hl]
        · rw [lanes]; simp only [ho, ite_true]
      · have e : (Step.load on m x n p off hw).run (i + j) σ t = ({ σ with out := .stop m }, t) := by
          simp only [Step.run, ho, hl, ite_true, ite_false]
        rw [e] at hc ⊢
        have : calm = false := by cases calm <;> simp_all
        subst this
        have h0 : ¬ val f (fits p (j + off + n)) = 1#1 := fun h' => hl (hf.mp h')
        exact h.stop hg m (by simp [Step.sym, and_one, or_one, not_one, ev, ho, h0]) rfl rfl fun _ _ => rfl
    · have : (Step.load on m x n p off hw).run (i + j) σ t = (σ, put t x fun _ => 0) := by simp only [Step.run, ho, ite_false]
      rw [this]
      refine { h with go := ?_, tmp := fun _ y l => ?_ }
      · cases calm <;> simp [Step.sym, and_one, or_one, not_one, hgo, hg, ev, ho]
      · rw [lanes]; simp only [ho, ite_false, ite_self]
  | need on l c =>
    by_cases ho : on.eval (i + j) σ t 0 = 1#1 ∧ c.eval (i + j) σ t 0 ≠ 1#1
    · have e : (Step.need on l c).run (i + j) σ t = ({ σ with out := .stop l }, t) := by simp only [Step.run]; rw [if_pos ho]
      rw [e] at hc ⊢
      have : calm = false := by cases calm <;> simp_all
      subst this
      exact h.stop hg l (by simp [Step.sym, and_one, or_one, not_one, ev, ho.1, ho.2]) rfl rfl fun _ _ => rfl
    · have : (Step.need on l c).run (i + j) σ t = (σ, t) := by simp only [Step.run]; rw [if_neg ho]
      rw [this]
      cases calm
      · refine { h with go := ?_ }
        have : on.eval (i + j) σ t 0 = 1#1 → c.eval (i + j) σ t 0 = 1#1 := fun h1 => Classical.byContradiction fun h2 => ho ⟨h1, h2⟩
        simp only [Step.sym, val_both, val_either, val_no, and_one, or_one, not_one, ev, hgo, hg, true_and, iff_true, Bool.false_eq_true, ite_false]
        by_cases h1 : on.eval (i + j) σ t 0 = 1#1
        · exact .inr (this h1)
        · exact .inl h1
      · exact h
  | set on x e =>
    have new : ∀ y, val f (lookVar ((Step.set on x e).sym calm j s).var y) =
        put (β := fun x => BitVec (Γ.var x)) σ.var x (if on.eval (i + j) σ t 0 = 1#1 then e.eval (i + j) σ t 0 else σ.var x) y :=
      look_put f (lookVar s.var) σ.var x _ _ (by simp only [val_choose, val_both, and_one, hgo, ev, true_and, h.var]) h.var
    by_cases ho : on.eval (i + j) σ t 0 = 1#1
    · have : (Step.set on x e).run (i + j) σ t = ({ σ with var := put σ.var x (e.eval (i + j) σ t 0) }, t) := by simp only [Step.run, ho, ite_true]
      rw [this]
      exact { h with var := fun y => by rw [new]; simp only [ho, ite_true] }
    · have : (Step.set on x e).run (i + j) σ t = (σ, t) := by simp only [Step.run, ho, ite_false]
      rw [this]
      exact { h with var := fun y => by rw [new]; simp only [ho, ite_false, put_same (β := fun x => BitVec (Γ.var x))] }
  | store on m p n off e =>
    have hf := val_fits hs h p (j + off + n)
    rw [show i + (j + off + n) = i + j + off + n by omega] at hf
    -- What the checker has for an element, if this store counts, and if not.
    have cell : ∀ (g : V 1) (q c : Nat), val f (lookMem ((Array.ofFn fun l : Fin n =>
          (⟨p, j + off + l, .choose (.both g (on.sym j s 0)) (e.sym j s l) (lookMem s.mem p (j + off + l))⟩ : (p : Nat) × Nat × V (Γ.mem p))).toList ++ s.mem) q c) =
        if val f g = 1#1 ∧ on.eval (i + j) σ t 0 = 1#1 then
          put σ.mem p (fun a => if i + j + off ≤ a ∧ a < i + j + off + n then e.eval (i + j) σ t (a - (i + j + off)) else σ.mem p a) q (i + c)
        else σ.mem q (i + c) := by
      intro g q c
      rw [Array.toList_ofFn, look_store p s.mem n (j + off) (fun l => .choose (.both g (on.sym j s 0)) (e.sym j s l) (lookMem s.mem p (j + off + l))) q c]
      unfold put
      by_cases hq : p = q
      · subst hq
        by_cases hr : j + off ≤ c ∧ c < j + off + n
        · have h1 : i + j + off ≤ i + c ∧ i + c < i + j + off + n := by omega
          have h2 : i + c - (i + j + off) = c - (j + off) := by omega
          have h3 : j + off + (c - (j + off)) = c := by omega
          simp only [dite_true, if_pos hr, if_pos h1, val_choose, val_both, and_one, ev, h.mem, h2, h3]
        · have h1 : ¬ (i + j + off ≤ i + c ∧ i + c < i + j + off + n) := by omega
          simp only [dite_true, if_neg hr, if_neg h1, h.mem, ite_self]
      · simp only [dif_neg hq, h.mem, ite_self]
    by_cases ho : on.eval (i + j) σ t 0 = 1#1
    · by_cases hl : i + j + off + n ≤ σ.len p
      · have : (Step.store on m p n off e).run (i + j) σ t = ({ σ with mem :=
            (put σ.mem p fun a => if i + j + off ≤ a ∧ a < i + j + off + n then e.eval (i + j) σ t (a - (i + j + off)) else σ.mem p a) }, t) := by
          simp only [Step.run, ho, hl, ite_true]
        rw [this]
        have hg' : val f ((Step.store on m p n off e).sym calm j s).go = 1#1 := by
          cases calm <;> simp [Step.sym, and_one, or_one, hgo, hf.mpr hl]
        refine { h with go := by simp [hg', hg], mem := fun q c => ?_, low := fun q a ha => ?_ }
        · exact (cell _ q c).trans (if_pos ⟨hg', ho⟩)
        · show put σ.mem p _ q a = _
          rw [← h.low q a ha]
          unfold put
          split
          · next hq => subst hq; simp only []; rw [if_neg (by omega)]
          · rfl
      · have e' : (Step.store on m p n off e).run (i + j) σ t = ({ σ with out := .stop m }, t) := by
          simp only [Step.run, ho, hl, ite_true, ite_false]
        rw [e'] at hc ⊢
        have : calm = false := by cases calm <;> simp_all
        subst this
        have h0 : ¬ val f (fits p (j + off + n)) = 1#1 := fun h' => hl (hf.mp h')
        have hg' : val f ((Step.store on m p n off e).sym false j s).go ≠ 1#1 := by simp [Step.sym, and_one, or_one, not_one, ev, ho, h0]
        exact h.stop hg m hg' rfl rfl fun q c => ((cell _ q c).trans (if_neg fun h' => hg' h'.1)).trans (h.mem q c).symm
    · have : (Step.store on m p n off e).run (i + j) σ t = (σ, t) := by simp only [Step.run, ho, ite_false]
      rw [this]
      refine { h with go := ?_, mem := fun q c => (cell _ q c).trans (if_neg fun h' => ho h'.2) }
      cases calm <;> simp [Step.sym, and_one, or_one, not_one, hgo, hg, ev, ho]
  | ret on e =>
    by_cases ho : on.eval (i + j) σ t 0 = 1#1
    · have e' : (Step.ret on e).run (i + j) σ t = ({ σ with out := .ret (e.eval (i + j) σ t 0) }, t) := by simp only [Step.run, ho, ite_true]
      rw [e'] at hc ⊢
      have : calm = false := by cases calm <;> simp_all
      subst this
      exact { h with
        go := by simp [Step.sym, and_one, not_one, hgo, ev, ho]
        ret := by simp [Step.sym, and_one, or_one, hgo, ev, ho]
        value := by simp [Step.sym, and_one, hgo, ev, ho]
        tmp := by simp }
    · have : (Step.ret on e).run (i + j) σ t = (σ, t) := by simp only [Step.run, ho, ite_false]
      rw [this]
      cases calm
      · exact { h with
          go := by simp [Step.sym, and_one, not_one, hgo, hg, ev, ho]
          ret := by simp [Step.sym, and_one, or_one, hr, hg, ev, ho]
          value := by simp [hg] }
      · exact h

end Blocks
