import Blocks.Kept
import Blocks.Own
/-!
# A loop around blocks that keep registers does what the plain loop does

`KeptOK` is what has to be true of one block, wherever it runs. It has no loop in it. The rest here are proofs.
-/
namespace Blocks
variable {Γ : Sig} {body : List (Step Γ)}

/-- What a block may look at is there. -/
def Kept.There (a : Kept Γ) (i : Nat) (len : Nat → Nat) : Prop := ∀ x ∈ a.reach, i + x.2 ≤ len x.1

/-- `Hold i j σ t` says what registers `t` mean before turn `i`, `j` blocks after `enter`. **What they stand for is what `leave` would make
of them.** So nobody has to write that down, and there is only one thing to show: a block and then `leave` is `leave` and then `k` turns. -/
structure KeptOK (a : Kept Γ) (body : List (Step Γ)) (Hold : Nat → Nat → St Γ → Tmp Γ → Prop) : Prop where
  enter : ∀ i σ t, σ.out = .go → a.There i σ.len →
    let x := runs i a.enter (σ, a.hold t)
    if x.1.out = .go then x.1 = σ ∧ Hold i 0 σ x.2 ∧ a.out i σ x.2 = σ else { x.1 with out := .go } = σ
  block : ∀ i j σ t, σ.out = .go → a.There i σ.len → j < a.most → Hold i j σ t →
    let x := runs i a.block (σ, a.hold t)
    match x.1.out with
    | .go => x.1.len = σ.len ∧ (a.out (i + a.k) x.1 x.2).out = .go ∧ Hold (i + a.k) (j + 1) x.1 x.2 ∧ a.out (i + a.k) x.1 x.2 = turns body a.k i (a.out i σ t)
    | .ret _ => Same x.1 (turns body a.k i (a.out i σ t))
    | .stop _ => a.out i x.1 x.2 = a.out i σ t

theorem fold_min (a : Kept Γ) (len : Nat → Nat) (i : Nat) : ∀ (l : List (Nat × Nat)) (m : Nat),
    let r := l.foldl (fun m x => min m (if i + x.2 ≤ len x.1 then (len x.1 - i - x.2) / a.k + 1 else 0)) m
    r ≤ m ∧ ∀ c, c < r → ∀ x ∈ l, i + c * a.k + x.2 ≤ len x.1
  | [], m => by simp
  | y :: l, m => by
    have ih := fold_min a len i l (min m (if i + y.2 ≤ len y.1 then (len y.1 - i - y.2) / a.k + 1 else 0))
    simp only [List.foldl_cons, List.mem_cons, forall_eq_or_imp] at ih ⊢
    refine ⟨by omega, fun c hc => ⟨?_, ih.2 c hc⟩⟩
    have h : c < if i + y.2 ≤ len y.1 then (len y.1 - i - y.2) / a.k + 1 else 0 := by omega
    split at h
    · have := Nat.div_mul_le_self (len y.1 - i - y.2) a.k
      have := Nat.mul_le_mul_right a.k (Nat.le_of_lt_succ h)
      omega
    · omega

theorem room_most (a : Kept Γ) (len : Nat → Nat) (n i : Nat) : a.room len n i ≤ a.most :=
  Nat.le_trans (fold_min a len i a.reach _).1 (Nat.min_le_left ..)

theorem room_there (a : Kept Γ) (len : Nat → Nat) (n i c : Nat) (h : c < a.room len n i) : a.There (i + c * a.k) len :=
  (fold_min a len i a.reach _).2 c h

variable {Hold : Nat → Nat → St Γ → Tmp Γ → Prop}

theorem spin_ok {a : Kept Γ} (ok : KeptOK a body Hold) : ∀ (m i j : Nat) (σ : St Γ) (t : Tmp Γ), σ.out = .go → Hold i j σ t → j + m ≤ a.most →
    (∀ c, c < m → a.There (i + c * a.k) σ.len) →
    let y := a.spin m i σ t
    match y.2.1.out with
    | .go => y.1 = m ∧ a.out (i + m * a.k) y.2.1 y.2.2 = turns body (m * a.k) i (a.out i σ t)
    | .ret _ => Same y.2.1 (turns body (m * a.k) i (a.out i σ t))
    | .stop _ => y.1 < m ∧ a.out (i + y.1 * a.k) y.2.1 y.2.2 = turns body (y.1 * a.k) i (a.out i σ t)
  | 0, i, j, σ, t, hg, _, _, _ => by simp [Kept.spin, hg, turns]
  | m + 1, i, j, σ, t, hg, hh, hm, hr => by
    have hb := ok.block i j σ t hg (by simpa using hr 0 (by omega)) (by omega) hh
    have more : ∀ c, (c + 1) * a.k = a.k + c * a.k := fun c => by rw [Nat.add_mul, Nat.one_mul, Nat.add_comm]
    simp only [Kept.spin] at hb ⊢
    cases ho : (runs i a.block (σ, a.hold t)).1.out with
    | go =>
      simp only [ho, ite_true] at hb ⊢
      obtain ⟨hl, _, hh', he⟩ := hb
      have ih := spin_ok ok m (i + a.k) (j + 1) _ _ ho hh' (by omega) (by
        intro c hc; rw [hl]
        have := hr (c + 1) (by omega)
        rw [more] at this; rwa [Nat.add_assoc])
      simp only [he] at ih
      cases ho' : (a.spin m (i + a.k) (runs i a.block (σ, a.hold t)).1 (runs i a.block (σ, a.hold t)).2).2.1.out with
      | go =>
        simp only [ho'] at ih ⊢
        rw [more, turns_add, ← ih.2, ← Nat.add_assoc]; exact ⟨by rw [ih.1], rfl⟩
      | ret v =>
        simp only [ho'] at ih ⊢
        rw [more, turns_add]; exact ih
      | stop l =>
        simp only [ho'] at ih ⊢
        rw [more, turns_add, ← ih.2, ← Nat.add_assoc]; exact ⟨by omega, rfl⟩
    | ret v =>
      simp only [ho] at hb ⊢
      simp only [reduceCtorEq, ite_false, ho]
      rw [more, turns_add]; exact same_idle hb (by rw [ho]; simp) _ _
    | stop l =>
      simp only [ho] at hb ⊢
      simp only [reduceCtorEq, ite_false, ho]
      simpa [turns] using hb

theorem reached {lo n i : Nat} {σ : St Γ} (hi : lo ≤ i) (hσ : ∃ σ₀, turns body (i - lo) lo σ₀ = σ) : ∃ σ₀, turns body (i + n - lo) lo σ₀ = turns body n i σ := by
  obtain ⟨σ₀, h⟩ := hσ
  exact ⟨σ₀, by rw [show i + n - lo = (i - lo) + n by omega, turns_add, h, show lo + (i - lo) = i by omega]⟩

/-- **Whatever is in the registers at the start, the loop does what the plain loop does.** -/
theorem kept_right {a : Kept Γ} (ok : KeptOK a body Hold) (junk : Nat → Tmp Γ) {lo : Nat} {rest fin : Does Γ} (hr : Right lo body rest)
    (hf : Right lo body fin) : Right lo body (kept a junk rest fin) := by
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro i σ hi hσ
    rw [kept]
    split
    · next hg => rw [turns_done _ _ _ _ hg]; exact Same.refl _
    · next hg =>
      have hg : σ.out = .go := Classical.not_not.mp hg
      split
      · next h =>
        have he := ok.enter i σ (junk i) hg (by simpa using room_there a σ.len n i 0 h.2.1)
        simp only [] at he ⊢
        split
        · next hx =>
          rw [if_pos hx] at he
          have hs := spin_ok ok (a.room σ.len n i) i 0 σ _ hg he.2.1 (by have := room_most a σ.len n i; omega) fun c hc => room_there a σ.len n i c hc
          simp only [he.2.2, he.1] at hs ⊢
          have split' : ∀ c, c ≤ n → turns body n i σ = turns body (n - c) (i + c) (turns body c i σ) := by
            intro c hc; rw [← turns_add]; congr 1; omega
          split
          · next v ho =>
            simp only [ho] at hs
            rw [split' _ h.2.2]; exact same_idle hs (by rw [ho]; simp) _ _
          · next ho =>
            simp only [ho] at hs
            rw [hs.1, hs.2, split' _ h.2.2]
            exact ih _ (by have := Nat.mul_le_mul_right a.k h.2.1; omega) _ _ (by omega) (reached hi hσ)
          · next l ho =>
            simp only [ho] at hs
            have hc : (a.spin (a.room σ.len n i) i σ (runs i a.enter (σ, a.hold (junk i))).2).1 * a.k + a.k ≤ n := by
              have := Nat.mul_le_mul_right a.k (Nat.succ_le_of_lt hs.1)
              rw [Nat.succ_mul] at this; omega
            rw [hs.2]
            generalize (a.spin (a.room σ.len n i) i σ (runs i a.enter (σ, a.hold (junk i))).2).1 * a.k = c at hc ⊢
            have h1 := hr a.k (i + c) (turns body c i σ) (by omega) (reached hi hσ)
            rw [split' _ hc, turns_add]
            by_cases hg' : (rest a.k (i + c) (turns body c i σ)).out = .go
            · rw [h1.eq hg', show i + (c + a.k) = i + c + a.k by omega]
              exact ih _ (by omega) _ _ (by omega) (reached (by omega) (reached hi hσ))
            · rw [kept, if_pos hg']; exact same_idle h1 hg' _ _
        · next hx => rw [if_neg hx] at he; rw [he]; exact hf n i σ hi hσ
      · exact hf n i σ hi hσ

/-- So one block by itself is right like any other, and claim 3 lets it start early. -/
theorem one_ok {a : Kept Γ} (ok : KeptOK a body Hold) (junk : Nat → Tmp Γ) : BlockOK a.k (a.one junk) body := by
  intro i σ hg
  let P (τ : St Γ) : Prop := match τ.out with | .stop _ => Same { τ with out := .go } σ | _ => Same τ (turns body a.k i σ)
  have give : ∀ (τ : St Γ), { τ with out := .go } = σ → P { τ with out := .stop 0 } := by
    intro τ h; show Same { τ with out := .go } σ; rw [h]; exact Same.refl _
  show P (a.one junk i σ)
  unfold Kept.one
  by_cases h : a.room σ.len a.k i = 0
  · rw [if_pos h]; exact give σ (by cases σ; simp_all)
  · rw [if_neg h]
    have h : 0 < a.room σ.len a.k i := Nat.pos_of_ne_zero h
    have there : a.There i σ.len := by simpa using room_there a σ.len a.k i 0 h
    have he := ok.enter i σ (junk i) hg there
    simp only [] at he ⊢
    by_cases hx : (runs i a.enter (σ, a.hold (junk i))).1.out = .go
    · rw [if_pos hx] at he
      rw [if_pos hx]
      have hb := ok.block i 0 σ _ hg there (Nat.lt_of_lt_of_le h (room_most ..)) he.2.1
      simp only [he.1, he.2.2] at hb ⊢
      cases ho : (runs i a.block (σ, a.hold (runs i a.enter (σ, a.hold (junk i))).2)).1.out with
      | go =>
        simp only [ho] at hb ⊢
        simp only [P, hb.2.1]; rw [hb.2.2.2]; exact Same.refl _
      | ret v => simp only [ho, P] at hb ⊢; exact hb
      | stop l => simp only [ho] at hb ⊢; exact give _ (by rw [hb]; cases σ; simp_all)
    · rw [if_neg hx] at he
      rw [if_neg hx]; exact give _ he

end Blocks
