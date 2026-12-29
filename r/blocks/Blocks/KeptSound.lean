import Blocks.KeptLoops
import Blocks.KeptCheck
/-! # A yes of the checker for blocks that keep registers can be believed. Proofs only. -/
namespace Blocks
open Std.Tactic.BVDecide
variable {Γ : Sig} {f : Nat → BVExpr.PackedBitVec} {i : Nat} {σ₀ σ : St Γ} {s : Sy Γ} {t : Tmp Γ}

/-! ## What the steps do -/

theorem runs_done (i : Nat) (b : List (Step Γ)) (x : St Γ × Tmp Γ) (h : x.1.out ≠ .go) : runs i b x = x := by cases b <;> simp [runs, h]

theorem runs_cons {i : Nat} {st : Step Γ} {b : List (Step Γ)} {x : St Γ × Tmp Γ} (h : x.1.out = .go) :
    runs i (st :: b) x = runs i b (st.run i x.1 x.2) := by simp [runs, h]

theorem runs_rel (hs : Stands f i σ₀) (calm : Bool) (j : Nat) : ∀ (b : List (Step Γ)) {s : Sy Γ} {x : St Γ × Tmp Γ}, Rel f i σ₀ s x.1 x.2 →
    (calm = true → (runs (i + j) b x).1.out = .go) → Rel f i σ₀ (symRuns calm j b s) (runs (i + j) b x).1 (runs (i + j) b x).2
  | [], _, _, h, _ => h
  | st :: b, s, x, h, hc => by
    by_cases hg : x.1.out = .go
    · rw [runs_cons hg] at hc ⊢
      refine runs_rel hs calm j b (step_rel hs h hg calm j st fun h' => ?_) hc
      exact Classical.byContradiction fun hn => hn (runs_done _ b _ hn ▸ hc h')
    · rw [runs_done _ _ _ hg] at hc ⊢
      have : calm = false := by cases calm <;> simp_all
      subst this
      exact fold_idle j (st :: b) h hg

theorem quiet_runs (i : Nat) : ∀ (b : List (Step Γ)) (x : St Γ × Tmp Γ), b.all Step.quiet = true → (runs i b x).1 = x.1
  | [], _, _ => rfl
  | s :: b, x, h => by
    simp only [List.all_cons, Bool.and_eq_true] at h
    by_cases hg : x.1.out = .go
    · rw [runs_cons hg, quiet_runs i b _ h.2]; cases s <;> simp_all [Step.quiet, Step.run]
    · rw [runs_done _ _ _ hg]

theorem sets_runs (i : Nat) : ∀ (b : List (Step Γ)) (x : St Γ × Tmp Γ), b.all Step.sets = true →
    (runs i b x).1.out = x.1.out ∧ (runs i b x).1.mem = x.1.mem ∧ (runs i b x).1.len = x.1.len
  | [], _, _ => ⟨rfl, rfl, rfl⟩
  | s :: b, x, h => by
    simp only [List.all_cons, Bool.and_eq_true] at h
    by_cases hg : x.1.out = .go
    · rw [runs_cons hg]
      have := sets_runs i b (s.run i x.1 x.2) h.2
      cases s with
      | tmp => exact this
      | set on y e =>
        simp only [Step.run] at this ⊢
        split at this <;> simp_all
      | _ => simp [Step.sets] at h
    · rw [runs_done _ _ _ hg]; exact ⟨rfl, rfl, rfl⟩

theorem looks_runs (i : Nat) : ∀ (b : List (Step Γ)) (x : St Γ × Tmp Γ), b.all Step.looks = true →
    { (runs i b x).1 with out := .go } = ({ x.1 with out := .go } : St Γ)
  | [], _, _ => rfl
  | s :: b, x, h => by
    simp only [List.all_cons, Bool.and_eq_true] at h
    by_cases hg : x.1.out = .go
    · rw [runs_cons hg, looks_runs i b _ h.2]
      cases s <;> simp only [Step.looks, Bool.false_eq_true, false_and] at h <;> simp only [Step.run] <;> repeat' split
      all_goals rfl
    · rw [runs_done _ _ _ hg]

theorem runs_len (i : Nat) : ∀ (b : List (Step Γ)) (x : St Γ × Tmp Γ), (runs i b x).1.len = x.1.len
  | [], _ => rfl
  | s :: b, x => by
    by_cases hg : x.1.out = .go
    · rw [runs_cons hg, runs_len i b, step_len]
    · rw [runs_done _ _ _ hg]

theorem reads_eval (i : Nat) (σ : St Γ) {t t' : Tmp Γ} {w : Nat} (e : Ex Γ w) (h : ∀ x ∈ e.reads, t x = t' x) : e.eval i σ t = e.eval i σ t' := by
  induction e with
  | tmp x => exact h x (by simp [Ex.reads])
  | lit | var | turn | len => rfl
  | bin o a b iha ihb | eq a b iha ihb | lt a b iha ihb | cat a b iha ihb | mix n m a b iha ihb =>
    simp only [Ex.reads, List.mem_append] at h
    funext l; simp only [Ex.eval, iha fun x hx => h x (.inl hx), ihb fun x hx => h x (.inr hx)]
  | pick c a b ihc iha ihb =>
    simp only [Ex.reads, List.mem_append] at h
    funext l; simp only [Ex.eval, ihc fun x hx => h x (.inl (.inl hx)), iha fun x hx => h x (.inl (.inr hx)), ihb fun x hx => h x (.inr hx)]
  | cut _ _ a ih | join a ih | half _ a ih | any _ a ih | sum _ a ih | first _ _ a ih => funext l; simp only [Ex.eval, ih h]

theorem reads_runs (i : Nat) : ∀ (b : List (Step Γ)) (σ : St Γ) (t t' : Tmp Γ), b.all Step.sets = true → (∀ x ∈ reads b, t x = t' x) →
    (runs i b (σ, t)).1 = (runs i b (σ, t')).1
  | [], _, _, _, _, _ => rfl
  | s :: b, σ, t, t', h, ht => by
    simp only [List.all_cons, Bool.and_eq_true] at h
    by_cases hg : σ.out = .go
    · rw [runs_cons hg, runs_cons hg]
      cases s with
      | tmp x n e =>
        simp only [reads, List.mem_append, List.mem_filter, decide_eq_true_eq] at ht
        have he := reads_eval i σ e fun x hx => ht x (.inl hx)
        refine reads_runs i b σ _ _ h.2 fun y hy => ?_
        simp only [he, put]
        split
        · next hxy => subst hxy; rfl
        · next hxy => exact ht y (.inr ⟨hy, fun h => hxy h.symm⟩)
      | set on x e =>
        simp only [reads, List.mem_append] at ht
        simp only [Step.run, reads_eval i σ on fun x hx => ht x (.inl (.inl hx)), reads_eval i σ e fun x hx => ht x (.inl (.inr hx))]
        split <;> exact reads_runs i b _ _ _ h.2 fun y hy => ht y (.inr hy)
      | _ => simp [Step.sets] at h
    · rw [runs_done _ _ _ hg, runs_done _ _ _ hg]

theorem sure_run {reach : List (Nat × Nat)} (i : Nat) (s : Step Γ) (x : St Γ × Tmp Γ) (h : s.sure reach = true) (hr : ∀ y ∈ reach, i + y.2 ≤ x.1.len y.1)
    (hg : ∀ l, x.1.out ≠ .stop l) (l : Nat) : (s.run i x.1 x.2).1.out ≠ .stop l := by
  have near : ∀ {p n off : Nat}, (reach.any fun x => x.1 = p ∧ off + n ≤ x.2) = true → i + off + n ≤ x.1.len p := by
    intro p n off h
    obtain ⟨y, hy, h⟩ := List.any_eq_true.mp h
    simp only [Bool.decide_and, Bool.and_eq_true, decide_eq_true_eq] at h
    have := hr y hy; rw [h.1] at this; omega
  cases s with
  | tmp => exact hg l
  | load on m y n p off hw => simp only [Step.run]; rw [if_pos (near h)]; split <;> exact hg l
  | need => simp [Step.sure] at h
  | set => simp only [Step.run]; split <;> exact hg l
  | store on m p n off e => simp only [Step.run]; rw [if_pos (near h)]; split <;> exact hg l
  | ret on e =>
    simp only [Step.run]; split
    · exact fun h => by cases h
    · exact hg l

theorem sure_runs {reach : List (Nat × Nat)} (i : Nat) : ∀ (b : List (Step Γ)) (x : St Γ × Tmp Γ), b.all (Step.sure reach) = true →
    (∀ y ∈ reach, i + y.2 ≤ x.1.len y.1) → (∀ l, x.1.out ≠ .stop l) → ∀ l, (runs i b x).1.out ≠ .stop l
  | [], _, _, _, hg => hg
  | s :: b, x, h, hr, hg => by
    simp only [List.all_cons, Bool.and_eq_true] at h
    by_cases h' : x.1.out = .go
    · rw [runs_cons h']
      exact sure_runs i b _ h.2 (by rw [step_len]; exact hr) (sure_run i s x h.1 hr hg)
    · rw [runs_done _ _ _ h']; exact hg

/-- Whoever gives up has nothing to undo. -/
theorem spare_runs {reach : List (Nat × Nat)} {l : List Nat} (i : Nat) : ∀ (b : List (Step Γ)) (x : St Γ × Tmp Γ), spare reach l b = true → x.1.out = .go →
    (∀ y ∈ reach, i + y.2 ≤ x.1.len y.1) → ∀ {m}, (runs i b x).1.out = .stop m →
    { (runs i b x).1 with out := .go } = x.1 ∧ ∀ y ∈ l, (runs i b x).2 y = x.2 y
  | [], x, _, hg, _, m, h => by simp [runs, hg] at h
  | s :: b, x, h, hg, hr, m, hm => by
    simp only [spare, Bool.and_eq_true, Bool.or_eq_true] at h
    rw [runs_cons hg] at hm ⊢
    have hl : ∀ y ∈ reach, i + y.2 ≤ (s.run i x.1 x.2).1.len y.1 := by rw [step_len]; exact hr
    by_cases h' : (s.run i x.1 x.2).1.out = .go
    · rcases h.2 with h2 | h2
      · exact absurd hm (sure_runs i b _ h2 hl (by rw [h']; simp) m)
      · have ih := spare_runs i b _ h.1 h' hl hm
        have : (s.run i x.1 x.2).1 = x.1 ∧ ∀ y ∈ l, (s.run i x.1 x.2).2 y = x.2 y := by
          have other : ∀ (y : Nat) (v : Nat → BitVec (Γ.tmp y)), (¬ l.contains y) = true → ∀ z ∈ l, put (β := fun x => Nat → BitVec (Γ.tmp x)) x.2 y v z = x.2 z := by
            intro y v hy z hz; unfold put; split
            · next e => subst e; simp [hz] at hy
            · rfl
          cases s with
          | tmp y n e => exact ⟨rfl, other y _ (by simpa [Step.spares] using h2)⟩
          | load on m y n p off hw =>
            have o := fun v => other y v (by simpa [Step.spares] using h2)
            simp only [Step.run] at h' ⊢
            split
            · split
              · exact ⟨rfl, o _⟩
              · next h1 h3 => rw [if_pos h1, if_neg h3] at h'; simp at h'
            · exact ⟨rfl, o _⟩
          | need on l' c =>
            simp only [Step.run] at h' ⊢
            split
            · next h1 => rw [if_pos h1] at h'; simp at h'
            · exact ⟨rfl, fun _ _ => rfl⟩
          | ret on e =>
            simp only [Step.run] at h' ⊢
            split
            · next h1 => rw [if_pos h1] at h'; simp at h'
            · exact ⟨rfl, fun _ _ => rfl⟩
          | set | store => simp [Step.spares] at h2
        exact ⟨ih.1.trans this.1, fun y hy => (ih.2 y hy).trans (this.2 y hy)⟩
    · -- This step has stopped, and changed nothing.
      rw [runs_done _ _ _ h'] at hm ⊢
      cases s <;> simp only [Step.run] at h' hm ⊢ <;> repeat' split at *
      all_goals first
        | (refine ⟨?_, fun _ _ => rfl⟩; cases hx : x.1; simp_all; done)
        | simp_all

/-! ## Registers -/

theorem look_regs (b : Nat) (g : (x : Nat) → Nat → V (Γ.tmp x)) (x l : Nat) : ∀ js : List Nat,
    lookTmp (js.map fun j => ⟨b + j, Array.ofFn fun l : Fin 16 => g (b + j) l⟩) x l = if (∃ j ∈ js, b + j = x) ∧ l < 16 then g x l else .const 0
  | [] => by simp [lookTmp]
  | j :: js => by
    simp only [List.map_cons, lookTmp, look_regs b g x l js, List.mem_cons, exists_eq_or_imp]
    by_cases h : b + j = x
    · subst h; simp only [dite_true, true_or, true_and, getD_ofFn (g (b + j))]
    · simp only [h, dite_false, false_or]

theorem look_range (a : Kept Γ) (g : (x : Nat) → Nat → V (Γ.tmp x)) (x l : Nat) :
    lookTmp ((List.range a.count).map fun j => ⟨a.base + j, Array.ofFn fun l : Fin 16 => g (a.base + j) l⟩) x l =
      if a.base ≤ x ∧ x < a.base + a.count ∧ l < 16 then g x l else .const 0 := by
  rw [look_regs]
  have : ((∃ j ∈ List.range a.count, a.base + j = x) ∧ l < 16) ↔ (a.base ≤ x ∧ x < a.base + a.count ∧ l < 16) := by
    constructor
    · rintro ⟨⟨j, hj, rfl⟩, hl⟩; have := List.mem_range.mp hj; omega
    · rintro ⟨h1, h2, h3⟩; exact ⟨⟨x - a.base, List.mem_range.mpr (by omega), by omega⟩, h3⟩
  simp only [this]

theorem Rel.holds (a : Kept Γ) (h : Rel f i σ₀ s σ t) : Rel f i σ₀ (a.holds s) σ (a.hold t) := by
  refine { h with tmp := ?_ }
  intro hg x l
  show val f (lookTmp ((List.range a.count).map fun j => ⟨a.base + j, Array.ofFn fun l : Fin 16 => lookTmp s.tmp (a.base + j) l⟩) x l) = _
  rw [look_range a (lookTmp s.tmp)]; unfold Kept.hold; split
  · exact h.tmp hg x l
  · rfl

theorem begin_rel (a : Kept Γ) (hs : Stands f i σ) (ht : ∀ x l, l < 16 → f (regAtom x l) = ⟨t x l⟩) (hg : σ.out = .go) :
    Rel f i σ (a.unknown : Sy Γ) σ (a.hold t) := by
  refine { start hs hg with tmp := ?_ }
  intro _ x l
  show val f (lookTmp ((List.range a.count).map fun j => ⟨a.base + j, Array.ofFn fun l : Fin 16 => .var (regAtom (a.base + j) l)⟩) x l) = _
  rw [look_range a (fun x l => .var (regAtom x l))]; unfold Kept.hold; split
  · next h => exact val_atom f (ht x l h.2.2)
  · rfl

theorem hold_hold (a : Kept Γ) (t : Tmp Γ) : a.hold (a.hold t) = a.hold t := by funext x l; simp only [Kept.hold]; split <;> rfl

/-! ## The questions -/

theorem apart_same {a b : V w} (h : ∀ q ∈ Q.apart a b, valQ f q = false) : val f a = val f b := by
  unfold Q.apart at h
  split at h
  · next e => rw [e]
  · exact no_differ (h _ (by simp))

theorem vars_same {s s' : Sy Γ} {τ τ' : St Γ} {t' : Tmp Γ} (h : Rel f i σ₀ s τ t) (h' : Rel f i σ₀ s' τ' t')
    (hq : ∀ q ∈ sameVars s s', valQ f q = false) : τ.var = τ'.var := by
  funext x
  rw [← h.var, ← h'.var]
  by_cases hc : x ∈ vars (s.var ++ s'.var)
  · exact (apart_same fun q hm => hq q (List.mem_flatMap.mpr ⟨x, hc, hm⟩)).symm
  · simp only [vars, List.mem_eraseDups, List.map_append, List.mem_append, not_or] at hc
    rw [look_var_new _ x (by simpa [vars] using hc.1), look_var_new _ x (by simpa [vars] using hc.2)]

theorem mem_same {s s' : Sy Γ} {τ τ' : St Γ} {t' : Tmp Γ} (h : Rel f i σ₀ s τ t) (h' : Rel f i σ₀ s' τ' t')
    (hq : ∀ q ∈ sameMem s s', valQ f q = false) : τ.mem = τ'.mem := by
  funext p a
  by_cases ha : a < i
  · rw [h.low p a ha, h'.low p a ha]
  · have : τ.mem p (i + (a - i)) = τ'.mem p (i + (a - i)) := by
      rw [← h.mem, ← h'.mem]
      by_cases hc : (p, a - i) ∈ cells (s.mem ++ s'.mem)
      · have hq := fun q hm => hq q (List.mem_flatMap.mpr ⟨(p, a - i), hc, hm⟩)
        simp only [] at hq
        split at hq
        · next e => rw [e]
        · exact (same_bytes _ _ fun n hn => no_differ (hq _ (List.mem_map.mpr ⟨n, List.mem_range.mpr hn, rfl⟩))).symm
      · simp only [cells, List.mem_eraseDups, List.map_append, List.mem_append, not_or] at hc
        rw [look_mem_new _ p _ (by simpa [cells] using hc.1), look_mem_new _ p _ (by simpa [cells] using hc.2)]
    rwa [show i + (a - i) = a by omega] at this

theorem same_all {a b : St Γ} (h1 : a.out = b.out) (h2 : a.mem = b.mem) (h3 : a.len = b.len) (h4 : a.var = b.var) : a = b := by
  cases a; cases b; cases h1; cases h2; cases h3; cases h4; rfl

/-- What `t` means before turn `i`, `j` blocks after `enter`. -/
def Kept.Means (a : Kept Γ) (h : Hints Γ) (i j : Nat) (σ : St Γ) (t : Tmp Γ) : Prop :=
  a.hold (runs i h.pre (σ, a.hold t)).2 = a.hold t ∧ (∀ x ∈ h.keep, ∀ l, l < x.1 → x.2.eval i σ (a.hold t) l = 1#1) ∧ (a.hold t a.mark 0).toNat = j

theorem stays_true {a : Kept Γ} {h : Hints Γ} (hs : Stands f i σ₀) (hp : h.pre.all Step.quiet = true) (hr : Rel f i σ₀ s σ (a.hold t)) (hg : σ.out = .go) (j : Nat)
    (hq : ∀ q ∈ a.stays h j s, valQ f q = false) :
    a.hold (runs (i + j) h.pre (σ, a.hold t)).2 = a.hold t ∧ ∀ x ∈ h.keep, ∀ l, l < x.1 → x.2.eval (i + j) σ (a.hold t) l = 1#1 := by
  have hgo : (runs (i + j) h.pre (σ, a.hold t)).1 = σ := quiet_runs _ _ _ hp
  have hr' := runs_rel hs true j h.pre (x := (σ, a.hold t)) hr fun _ => by rw [hgo]; exact hg
  constructor
  · funext x l
    simp only [Kept.hold]
    split
    · next hx =>
      have := apart_same (f := f) fun q hm => hq q (List.mem_append_left _ (List.mem_flatMap.mpr ⟨x - a.base, List.mem_range.mpr (by omega),
        List.mem_flatMap.mpr ⟨l, List.mem_range.mpr hx.2.2, hm⟩⟩))
      rw [show a.base + (x - a.base) = x by omega, hr.tmp hg, hr'.tmp (by rw [hgo]; exact hg)] at this
      rw [← this]; simp only [Kept.hold, if_pos hx]
    · rfl
  · intro x hx l hl
    have := not_is (hq _ (List.mem_append_right _ (List.mem_flatMap.mpr ⟨x, hx, List.mem_map.mpr ⟨l, List.mem_range.mpr hl, rfl⟩⟩)))
    rwa [sym_eval hs hr hg] at this

theorem fitting_true {a : Kept Γ} (hs : Stands f i σ₀) (h : a.There i σ₀.len) (l : List (Nat × Nat)) : valQ f (a.fitting l) = true := by
  refine valQ_all _ fun q hq => ?_
  obtain ⟨x, hx, rfl⟩ := List.mem_map.mp hq
  simp only [List.mem_eraseDups, List.mem_filter, List.any_eq_true, Bool.decide_and, Bool.and_eq_true, decide_eq_true_eq] at hx
  obtain ⟨_, y, hy, h1, h2⟩ := hx
  have := h y hy
  refine is_true ?_
  rw [fits, val_atom f (hs.fit x.1 x.2)]
  rw [h1] at this
  simp only [show i + x.2 ≤ σ₀.len x.1 by omega, decide_true]; rfl

/-- **If the checker says yes, the block is right wherever it runs.** -/
theorem kept_ok {a : Kept Γ} {h : Hints Γ} {body : List (Step Γ)} {c1 c2 : List String} (hv : a.ok h body c1 c2 = true) : KeptOK a body (a.Means h) := by
  simp only [Kept.ok, Kept.shape, Bool.and_eq_true, decide_eq_true_eq] at hv
  obtain ⟨⟨⟨⟨⟨⟨⟨⟨hc, hmost⟩, hen⟩, hbl⟩, hle⟩, hpre⟩, hsp⟩, he⟩, hb⟩ := hv
  have same : ∀ {τ : St Γ}, τ.out = .go → { τ with out := .go } = τ := by intro τ h; cases τ; simp_all
  constructor
  · intro i σ t hg there
    obtain ⟨f, hs, ht⟩ := stands i σ t
    have hu := begin_rel a hs ht hg
    have r1 := runs_rel hs false 0 a.enter (x := (σ, a.hold t)) hu (by simp)
    rw [Nat.add_zero] at r1
    have hl := looks_runs i a.enter (σ, a.hold t) hen
    simp only [same hg] at hl
    simp only []
    split
    · next ho =>
      have hx : (runs i a.enter (σ, a.hold t)).1 = σ := (same ho).symm.trans hl
      have known := fun q hq => judged_all he ⟨_, q⟩ (List.mem_map.mpr ⟨q, hq, rfl⟩) f (both_true (fitting_true hs there _) (is_true (r1.go.mpr ho)))
      have r2 := runs_rel hs true 0 a.enter (x := (σ, a.hold t)) hu (by simp [ho])
      rw [Nat.add_zero, hx] at r2
      have r3 := r2.holds a
      have hq1 := stays_true hs hpre r3 hg 0 fun q hq => known q (List.mem_append_left _ (List.mem_append_right _ hq))
      have hq2 := apart_same fun q hq => known q (List.mem_append_right _ hq)
      rw [r3.tmp hg] at hq2
      refine ⟨hx, ⟨hq1.1, hq1.2, by rw [Kept.hold] at hq2 ⊢; rw [hq2]; exact Nat.zero_mod _⟩, ?_⟩
      unfold Kept.out; rw [same hg]
      have hout := sets_runs i a.leave (σ, a.hold (runs i a.enter (σ, a.hold t)).2) hle
      have r4 := runs_rel hs true 0 a.leave (x := (σ, _)) r3 (fun _ => by rw [Nat.add_zero]; exact hout.1.trans hg)
      rw [Nat.add_zero] at r4
      have hvar := vars_same (start hs hg) r4 fun q hq => known q (List.mem_append_left _ (List.mem_append_left _ hq))
      exact same_all hout.1 hout.2.1 hout.2.2 hvar.symm
    · exact hl
  · intro i j σ t hg there hj hh
    obtain ⟨f, hs, ht⟩ := stands i σ t
    have hu := begin_rel a hs ht hg
    have hgo : (runs i h.pre (σ, a.hold t)).1 = σ := quiet_runs _ _ _ hpre
    have r0 := runs_rel hs true 0 h.pre (x := (σ, a.hold t)) hu (by simp [hgo, hg])
    rw [Nat.add_zero, hgo] at r0
    have r0 : Rel f i σ (a.before h) σ _ := r0.holds a
    rw [hh.1] at r0
    -- What is known.
    have k1 : valQ f (a.known h body) = true := by
      refine both_true (fitting_true hs there _) (both_true (valQ_all _ fun q hq => ?_) (is_true ?_))
      · obtain ⟨x, hx, hq⟩ := List.mem_flatMap.mp hq
        obtain ⟨l, hl, rfl⟩ := List.mem_map.mp hq
        refine is_true ?_
        rw [sym_eval hs r0 hg, Nat.add_zero]; exact hh.2.1 x hx l (List.mem_range.mp hl)
      · rw [val_lt, r0.tmp hg, val_const]
        have : (a.hold t a.mark 0).ult (BitVec.ofNat (Γ.tmp a.mark) a.most) = true := by
          rw [BitVec.ult, BitVec.toNat_ofNat, Nat.mod_eq_of_lt hmost, hh.2.2]; simpa using hj
        rw [this]; rfl
    -- Where the plain loop starts.
    have hS := sets_runs i a.leave (σ, a.hold t) hle
    have p0 := runs_rel hs true 0 a.leave (x := (σ, a.hold t)) r0 (by simp [hS.1, hg])
    rw [Nat.add_zero] at p0
    have hSg : (a.out i σ t).out = .go := by unfold Kept.out; rw [same hg, hS.1]; exact hg
    have eS : a.out i σ t = (runs i a.leave (σ, a.hold t)).1 := by unfold Kept.out; rw [same hg]
    rw [← eS] at p0
    have b1 := runs_rel hs false 0 a.block (x := (σ, a.hold t)) r0 (by simp)
    rw [Nat.add_zero] at b1
    have hlen := runs_len i a.block (σ, a.hold t)
    simp only []
    generalize hx : runs i a.block (σ, a.hold t) = x at *
    cases ho : x.1.out with
    | go =>
      simp only []
      have known := fun q hq => judged_all hb ⟨_, q⟩ (List.mem_append_left _ (List.mem_map.mpr ⟨q, hq, rfl⟩)) f (both_true k1 (is_true (b1.go.mpr ho)))
      have b2 := runs_rel hs true 0 a.block (x := (σ, a.hold t)) r0 (by simp [hx, ho])
      rw [Nat.add_zero, hx] at b2
      have b2 := b2.holds a
      obtain ⟨hpg, t'', hp⟩ := turns_calm hs body a.k 0 p0 hSg fun s hs' => not_is (known _ (List.mem_append_left _ (List.mem_map.mpr ⟨s, hs', rfl⟩)))
      rw [Nat.add_zero] at hpg hp
      have hL := sets_runs (i + a.k) a.leave (x.1, a.hold x.2) hle
      have l1 := runs_rel hs true a.k a.leave (x := (x.1, a.hold x.2)) b2 (by simp [hL.1, ho])
      have eL : a.out (i + a.k) x.1 x.2 = (runs (i + a.k) a.leave (x.1, a.hold x.2)).1 := by unfold Kept.out; rw [same ho]
      rw [← eL] at l1 hL
      have q1 := vars_same l1 hp fun q hq => known q (List.mem_append_right _ (List.mem_append_left _ hq))
      have q2 := mem_same l1 hp fun q hq => known q (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_left _ hq)))
      have q3 := stays_true hs hpre b2 ho a.k fun q hq => known q (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_left _ hq))))
      have q4 := apart_same fun q hq => known q (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ hq))))
      refine ⟨hlen, hL.1.trans ho, ⟨q3.1, q3.2, ?_⟩, ?_⟩
      · rw [b2.tmp ho, val_op, r0.tmp hg, val_const] at q4
        rw [q4]
        show (a.hold t a.mark 0 + 1).toNat = _
        rw [BitVec.toNat_add, hh.2.2]
        have h1 : 1 < 2 ^ Γ.tmp a.mark := by omega
        have : (1 : BitVec (Γ.tmp a.mark)).toNat = 1 := by simp [BitVec.toNat_ofNat, Nat.mod_eq_of_lt h1]
        rw [this, Nat.mod_eq_of_lt (by omega)]
      · have o1 := hL.1.trans (ho.trans hpg.symm)
        have o3 := l1.len.trans hp.len.symm
        exact same_all o1 q2 o3 q1
    | ret v =>
      simp only []
      have hbr := b1.ret.mpr ⟨v, ho⟩
      obtain ⟨t', hp⟩ := turns_rel hs body a.k 0 p0
      rw [Nat.add_zero] at hp
      have hne : (symRuns false 0 a.block (a.before h)).ret ≠ .const 0 := by intro h; rw [h] at hbr; simp at hbr
      have known := fun q hq => judged_all hb ⟨_, q⟩ (List.mem_append_right _ (List.mem_map.mpr ⟨q, hq, rfl⟩)) f (both_true k1 (is_true hbr))
      simp only [if_neg hne] at known
      have q1 := known _ (List.mem_cons_self ..)
      have q2 := known _ (List.mem_cons_of_mem _ (List.mem_cons_self ..))
      obtain ⟨v', hv'⟩ := hp.ret.mp (not_is q1)
      have : v' = v := by rw [← hp.value v' hv', ← b1.value v ho]; exact no_differ q2
      subst this
      exact ⟨ho.trans hv'.symm, mem_same b1 hp fun q hq => known q (List.mem_append_right _ hq), b1.len.trans hp.len.symm, fun h => by simp [ho] at h⟩
    | stop l =>
      simp only []
      have := spare_runs i a.block (σ, a.hold t) hsp hg there (m := l) (by rw [hx]; exact ho)
      rw [hx] at this
      unfold Kept.out
      rw [this.1, same hg]
      refine reads_runs i a.leave σ _ _ hle fun y hy => ?_
      have hy := this.2 y hy
      funext l'
      have h1 := congrFun hy l'
      simp only [Kept.hold] at h1 ⊢
      split <;> simp_all

end Blocks
