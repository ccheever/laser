import Blocks.Sound
/-! # A loop with right blocks does what the plain loop does: claims 2 and 3. Proofs only. -/
namespace Blocks
variable {Γ : Sig} {k : Nat} {b : Block Γ} {body : List (Step Γ)}

theorem turns_go (h : σ.out = .go) (n i : Nat) : turns body (n + 1) i σ = turns body n (i + 1) (once i body σ) := by simp [turns, h]

theorem turns_add (a : Nat) : ∀ (i b : Nat) (σ : St Γ), turns body (a + b) i σ = turns body b (i + a) (turns body a i σ) := by
  induction a with
  | zero => intro i b σ; simp [turns]
  | succ a ih =>
    intro i b σ
    by_cases h : σ.out = .go
    · rw [Nat.add_right_comm, turns_go h, turns_go h, ih]; congr 1; omega
    · rw [turns_done _ _ _ _ h, turns_done _ _ _ _ h, turns_done _ _ _ _ h]

theorem step_len (i : Nat) (s : Step Γ) (σ : St Γ) (t : Tmp Γ) : (s.run i σ t).1.len = σ.len := by
  cases s <;> simp only [Step.run] <;> repeat' split
  all_goals rfl

theorem steps_len (i : Nat) : ∀ (b : List (Step Γ)) (σ : St Γ) (t : Tmp Γ), (steps i b σ t).len = σ.len
  | [], _, _ => rfl
  | s :: b, σ, t => by
    by_cases h : σ.out = .go
    · simp only [steps, h, ite_true]; rw [steps_len i b, step_len]
    · rw [steps_done _ _ _ _ h]

theorem turns_len : ∀ (n i : Nat) (σ : St Γ), (turns body n i σ).len = σ.len
  | 0, _, _ => rfl
  | n + 1, i, σ => by
    by_cases h : σ.out = .go
    · rw [turns_go h, turns_len n, once, steps_len]
    · rw [turns_done _ _ _ _ h]

theorem Same.refl (a : St Γ) : Same a a := ⟨rfl, rfl, rfl, fun _ => rfl⟩

theorem Same.eq {a b : St Γ} (h : Same a b) (hg : a.out = .go) : a = b := by
  obtain ⟨h1, h2, h3, h4⟩ := h
  cases a; cases b; simp_all

/-- What a right block does, in the three cases. -/
theorem BlockOK.go (h : BlockOK k b body) (hg : σ.out = .go) (ho : (b i σ).out = .go) : b i σ = turns body k i σ := by
  have := h i σ hg; simp only [ho] at this; exact this.eq ho

theorem BlockOK.ret (h : BlockOK k b body) (hg : σ.out = .go) (ho : (b i σ).out = .ret v) : Same (b i σ) (turns body k i σ) := by
  have := h i σ hg; simp only [ho] at this; exact this

theorem BlockOK.stop (h : BlockOK k b body) (hg : σ.out = .go) (ho : (b i σ).out = .stop l) : { b i σ with out := .go } = σ := by
  have := h i σ hg; simp only [ho] at this; exact this.eq rfl

theorem Same.trans {a b c : St Γ} (h : Same a b) (h' : Same b c) : Same a c :=
  ⟨h.out.trans h'.out, h.mem.trans h'.mem, h.len.trans h'.len, fun hg => (h.var hg).trans (h'.var (h.out ▸ hg))⟩

/-- What is left does the same from states that nobody can tell apart. -/
theorem same_idle {a b : St Γ} (h : Same a b) (hg : a.out ≠ .go) (n i : Nat) : Same a (turns body n i b) := by
  rw [turns_done _ _ _ _ (h.out ▸ hg)]; exact h

theorem plain (lo : Nat) : Right lo body (turns body) := fun _ _ _ _ _ => Same.refl _

theorem claim2 : Claim2 := by
  intro Γ lo k b body rest ok hr n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro i σ hi hσ
    rw [blocks]
    split
    · next hg => rw [turns_done _ _ _ _ hg]; exact Same.refl _
    · next hg =>
      have hg : σ.out = .go := Classical.not_not.mp hg
      split
      · next h =>
        have all : turns body n i σ = turns body (n - k) (i + k) (turns body k i σ) := by rw [← turns_add]; congr 1; omega
        have there : ∃ σ₀, turns body (i + k - lo) lo σ₀ = turns body k i σ := by
          obtain ⟨σ₀, h⟩ := hσ
          refine ⟨σ₀, ?_⟩
          rw [show i + k - lo = (i - lo) + k by omega, turns_add, h, show lo + (i - lo) = i by omega]
        have next := ih (n - k) (by omega) (i + k) (turns body k i σ) (by omega) there
        rw [← all] at next
        simp only []
        split
        · next ho => rw [ok.go hg ho]; exact next
        · next v ho => rw [all]; exact same_idle (ok.ret hg ho) (by rw [ho]; simp) _ _
        · next l ho =>
          rw [ok.stop hg ho]
          have h' := hr k i σ hi hσ
          by_cases hg' : (rest k i σ).out = .go
          · rw [h'.eq hg']; exact next
          · rw [blocks, if_pos hg', all]; exact same_idle h' hg' _ _
      · exact hr n i σ hi hσ

/-! ## With an early start -/

theorem step_still (i : Nat) (s : Step Γ) (hs : still [s] = true) (σ : St Γ) (t : Tmp Γ) (h : (s.run i σ t).1.out = .go) : (s.run i σ t).1 = σ := by
  revert h
  cases s <;> simp_all [still, Step.run] <;> repeat' split
  all_goals simp_all

theorem steps_still (i : Nat) : ∀ (b : List (Step Γ)), still b = true → ∀ (σ : St Γ) (t : Tmp Γ), (steps i b σ t).out = .go → steps i b σ t = σ
  | [], _, _, _, _ => rfl
  | s :: b, hb, σ, t, h => by
    have hb' : still [s] = true ∧ still b = true := by simpa [still] using hb
    by_cases hg : σ.out = .go
    · simp only [steps, hg, ite_true] at h ⊢
      have hg' : (s.run i σ t).1.out = .go := Classical.byContradiction fun hn => hn (steps_done _ b _ _ hn ▸ h)
      have := steps_still i b hb'.2 _ _ h
      rw [this, step_still i s hb'.1 σ t hg']
    · exact steps_done _ _ _ _ hg

/-- Such a loop is where it was as long as it goes on. -/
theorem turns_still (hb : still body = true) : ∀ (n i : Nat) (σ : St Γ), (turns body n i σ).out = .go → turns body n i σ = σ
  | 0, _, _, _ => rfl
  | n + 1, i, σ, h => by
    by_cases hg : σ.out = .go
    · rw [turns_go hg] at h ⊢
      have h' := turns_still hb n _ _ h
      rw [h']; rw [h'] at h; exact steps_still i body hb σ _ h
    · exact turns_done _ _ _ _ hg

theorem claim3 : Claim3 @still := by
  intro Γ lo k b body rest ok hb hr n i σ hi hσ
  unfold last
  split
  · next hg => rw [turns_done _ _ _ _ hg]; exact Same.refl _
  · next hg =>
    have hg : σ.out = .go := Classical.not_not.mp hg
    split
    · next h =>
      -- The loop has got here from `σ` itself.
      have hw : turns body (i - lo) lo σ = σ := by
        obtain ⟨σ₀, h⟩ := hσ
        have := turns_still hb _ _ _ (h ▸ hg)
        rw [this] at h; rw [h] at this; exact this
      -- The turns that are looked at again did nothing the first time, so they do nothing now.
      have before : turns body (k - n) (i + n - k) σ = σ := by
        have e : turns body (i - lo) lo σ = turns body (k - n) (i + n - k) (turns body (i + n - k - lo) lo σ) := by
          rw [show i - lo = (i + n - k - lo) + (k - n) by omega, turns_add]; congr 1; omega
        rw [hw] at e
        have hg' : (turns body (i + n - k - lo) lo σ).out = .go := Classical.byContradiction fun hn => by
          rw [turns_done _ _ _ _ hn] at e; exact hn (e ▸ hg)
        rw [turns_still hb _ _ _ hg'] at e; exact e.symm
      have all : turns body k (i + n - k) σ = turns body n i σ := by
        have := turns_add (body := body) (k - n) (i + n - k) n σ
        rw [before, show k - n + n = k by omega, show i + n - k + (k - n) = i by omega] at this
        exact this
      simp only []
      split
      · next l ho => rw [ok.stop hg ho]; exact hr n i σ hi hσ
      · next hs =>
        cases ho : (b (i + n - k) σ).out with
        | go => rw [ok.go hg ho, all]; exact Same.refl _
        | ret v => rw [← all]; exact ok.ret hg ho
        | stop l => exact absurd ho (hs l)
    · exact hr n i σ hi hσ

end Blocks
