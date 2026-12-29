import Blocks.Loops
/-! # The compiler's own block is right for every body that it takes: claim 4. Then all together: claim 5. Proofs only. -/
namespace Blocks
variable {Γ : Sig} {body : List (Step Γ)}

/-- Expressions see only the variables and the lengths. -/
theorem eval_sees {a b : St Γ} (hv : a.var = b.var) (hl : a.len = b.len) (i : Nat) (t : Tmp Γ) {w : Nat} (e : Ex Γ w) : e.eval i a t = e.eval i b t := by
  induction e with
  | lit v => rfl
  | var x => funext l; simp [Ex.eval, hv]
  | tmp x => rfl
  | turn => rfl
  | len p => funext l; simp [Ex.eval, hl]
  | bin o a b iha ihb => funext l; simp [Ex.eval, iha, ihb]
  | eq a b iha ihb => funext l; simp [Ex.eval, iha, ihb]
  | lt a b iha ihb => funext l; simp [Ex.eval, iha, ihb]
  | pick c a b ihc iha ihb => funext l; simp [Ex.eval, ihc, iha, ihb]
  | cut k v a ih => funext l; simp [Ex.eval, ih]
  | join a ih => funext l; simp [Ex.eval, ih]
  | half v a ih => funext l; simp [Ex.eval, ih]
  | cat a b iha ihb => funext l; simp [Ex.eval, iha, ihb]
  | mix n m a b iha ihb => funext l; simp [Ex.eval, iha, ihb]
  | any n a ih => funext l; simp [Ex.eval, ih]
  | sum n a ih => funext l; simp [Ex.eval, ih]
  | first n v a ih => funext l; simp [Ex.eval, ih]

theorem no_flag {a b : BitVec 1} (h : a ||| b = 0#1) : a = 0#1 ∧ b = 0#1 := by revert a b; decide

/-- A flag stays up. -/
theorem step_flag (i : Nat) (σ : St Γ) (q : Aside Γ) (t : Tmp Γ) (s : Step Γ) (h : (s.aside i σ q t).1.flag = 0#1) : q.flag = 0#1 := by
  cases s <;> simp only [Step.aside] at h <;> first | exact h | exact (no_flag h).1

theorem steps_flag (i : Nat) (σ : St Γ) : ∀ (b : List (Step Γ)) (q : Aside Γ) (t : Tmp Γ), (asideSteps i σ b q t).flag = 0#1 → q.flag = 0#1
  | [], _, _, h => h
  | s :: b, q, t, h => step_flag i σ q t s (steps_flag i σ b _ _ h)

theorem turns_flag (σ : St Γ) : ∀ (n i : Nat) (q : Aside Γ), (asideTurns σ body n i q).flag = 0#1 → q.flag = 0#1
  | 0, _, _, h => h
  | n + 1, i, q, h => steps_flag i σ body q _ (turns_flag σ n (i + 1) _ h)

/-- `ρ` is where the plain loop is in turn `i`, and `q` the same in the block that began with `σ`. Behind `new` nothing has been written. -/
structure Like (σ : St Γ) (i : Nat) (new : Nat → Nat) (ρ : St Γ) (q : Aside Γ) : Prop where
  out : ρ.out = .go
  var : ρ.var = q.var
  mem : ρ.mem = q.mem
  len : ρ.len = σ.len
  old : ∀ p a, i + new p ≤ a → q.mem p a = σ.mem p a

theorem step_like {σ ρ : St Γ} {q : Aside Γ} {i i₀ k : Nat} {new new' : Nat → Nat} (h : Like σ i new ρ q) (s : Step Γ) (t : Tmp Γ)
    (hf : s.follows new = some new') (hw : s.within k i₀ σ.len = true) (hi : i < i₀ + k) (hq : (s.aside i σ q t).1.flag = 0#1) :
    Like σ i new' (s.run i ρ t).1 (s.aside i σ q t).1 ∧ (s.run i ρ t).2 = (s.aside i σ q t).2 := by
  have ev : ∀ {w : Nat} (e : Ex Γ w), e.eval i { σ with var := q.var } t = e.eval i ρ t := fun e =>
    eval_sees (a := { σ with var := q.var }) h.var.symm h.len.symm i t e
  cases s with
  | tmp x n e =>
    simp only [Step.follows, Option.some.injEq] at hf; subst hf
    simp only [Step.run, Step.aside, ev]; exact ⟨h, trivial⟩
  | load on m x n p off hw' =>
    simp only [Step.follows] at hf
    split at hf
    · next hn =>
      simp only [Option.some.injEq] at hf; subst hf
      simp only [Step.within, decide_eq_true_eq] at hw
      have hl : i + off + n ≤ ρ.len p := by rw [h.len]; omega
      have e : ∀ j, q.mem p (i + off + j) = σ.mem p (i + off + j) := fun j => h.old _ _ (by omega)
      simp only [Step.run, Step.aside, upTo_get, ev, hl, ite_true, h.mem, e]
      split
      · exact ⟨h, rfl⟩
      · exact ⟨h, by simp only [ite_self]⟩
    · simp at hf
  | need on m c =>
    simp only [Step.follows, Option.some.injEq] at hf; subst hf
    simp only [Step.aside, ev] at hq ⊢
    have hq' := (no_flag hq).2
    have : ¬ (on.eval i ρ t 0 = 1#1 ∧ c.eval i ρ t 0 ≠ 1#1) := by
      revert hq'; generalize on.eval i ρ t 0 = a; generalize c.eval i ρ t 0 = b; revert a b; decide
    simp only [Step.run, if_neg this]
    exact ⟨{ h with }, trivial⟩
  | set on x e =>
    simp only [Step.follows, Option.some.injEq] at hf; subst hf
    simp only [Step.run, Step.aside, ev]
    split
    · exact ⟨{ h with var := by simp only [h.var] }, rfl⟩
    · exact ⟨{ h with var := by rw [put_same (β := fun x => BitVec (Γ.var x))]; exact h.var }, rfl⟩
  | store on m p n off e =>
    simp only [Step.follows] at hf
    split at hf
    · next hn =>
      simp only [Option.some.injEq] at hf; subst hf
      simp only [Step.within, decide_eq_true_eq] at hw
      have hl : i + off + n ≤ ρ.len p := by rw [h.len]; omega
      have old : ∀ (v : Nat → BitVec (Γ.mem p)) (r a : Nat), i + put (β := fun _ => Nat) new p (off + n) r ≤ a →
          put q.mem p (fun a => if i + off ≤ a ∧ a < i + off + n then v a else q.mem p a) r a = σ.mem r a := by
        intro v r a ha
        by_cases hr : p = r
        · subst hr
          simp only [put, dite_true] at ha ⊢
          rw [if_neg (by omega)]; exact h.old _ _ (by omega)
        · simp only [put, dif_neg hr] at ha ⊢
          exact h.old _ _ ha
      simp only [Step.run, Step.aside, ev, hl, ite_true]
      split
      · exact ⟨{ h with mem := by simp only [h.mem], old := old _ }, rfl⟩
      · refine ⟨{ h with mem := ?_, old := old _ }, rfl⟩
        rw [h.mem]; funext r a
        by_cases hr : p = r
        · subst hr
          simp only [put, dite_true]
          split
          · exact h.old _ _ (by omega)
          · rfl
        · simp only [put, dif_neg hr]
    · simp at hf
  | ret on e =>
    simp only [Step.follows, Option.some.injEq] at hf; subst hf
    simp only [Step.aside, ev] at hq ⊢
    have hq' := (no_flag hq).2
    simp only [Step.run, hq']
    exact ⟨{ h with }, rfl⟩

theorem steps_like {σ : St Γ} {i i₀ k : Nat} (hi : i < i₀ + k) : ∀ (b : List (Step Γ)) {ρ : St Γ} {q : Aside Γ} {new new' : Nat → Nat} (t : Tmp Γ),
    Like σ i new ρ q → follow b new = some new' → (∀ s ∈ b, s.within k i₀ σ.len = true) → (asideSteps i σ b q t).flag = 0#1 →
    Like σ i new' (steps i b ρ t) (asideSteps i σ b q t)
  | [], _, _, _, _, _, h, hf, _, _ => by simp only [follow, Option.some.injEq] at hf; subst hf; exact h
  | s :: b, ρ, q, new, new', t, h, hf, hw, hq => by
    simp only [follow, Option.bind_eq_some_iff] at hf
    obtain ⟨d, h1, h2⟩ := hf
    have := step_like h s t h1 (hw s (by simp)) hi (steps_flag i σ b _ _ hq)
    simp only [steps, h.out, ite_true, asideSteps] at hq ⊢
    rw [this.2]
    exact steps_like hi b _ this.1 h2 (fun s hs => hw s (by simp [hs])) hq

def Step.into (p : Nat) : Step Γ → Bool
  | .store _ _ q _ _ _ => q = p
  | _ => false

theorem follow_else (p : Nat) : ∀ (b : List (Step Γ)) {new new' : Nat → Nat}, (∀ s ∈ b, s.into p = false) → follow b new = some new' → new' p = new p
  | [], _, _, _, h => by simp only [follow, Option.some.injEq] at h; rw [h]
  | s :: b, new, new', hs, h => by
    simp only [follow, Option.bind_eq_some_iff] at h
    obtain ⟨d, h1, h2⟩ := h
    rw [follow_else p b (fun s h => hs s (by simp [h])) h2]
    have := hs s (by simp)
    cases s <;> simp only [Step.follows] at h1
    case store on m r n off e =>
      split at h1
      · simp only [Option.some.injEq] at h1; subst h1
        have hr : ¬ r = p := by simpa [Step.into] using this
        simp [put, hr]
      · simp at h1
    case load =>
      split at h1
      · simp only [Option.some.injEq] at h1; rw [h1]
      · simp at h1
    all_goals simp only [Option.some.injEq] at h1; rw [h1]

theorem takes_new (h : takes body = true) : ∃ new, follow body (fun p => firstStore p body) = some new ∧ ∀ p, new p ≤ firstStore p body + 1 := by
  unfold takes at h
  split at h
  · simp at h
  · next new hn =>
    refine ⟨new, hn, fun p => ?_⟩
    by_cases hp : ∃ s ∈ body, s.into p = true
    · obtain ⟨s, hs, hi⟩ := hp
      have := List.all_eq_true.mp h s hs
      cases s <;> simp only [Step.into, decide_eq_true_eq, Bool.false_eq_true] at hi
      subst hi; simpa using this
    · have : ∀ s ∈ body, s.into p = false := fun s hs => by
        cases h' : s.into p
        · rfl
        · exact absurd ⟨s, hs, h'⟩ hp
      rw [follow_else p body this hn]; exact Nat.le_succ _

theorem turns_like {σ : St Γ} {i₀ k : Nat} (ht : takes body = true) (hw : ∀ s ∈ body, s.within k i₀ σ.len = true) :
    ∀ (n i : Nat) {ρ : St Γ} {q : Aside Γ}, i + n ≤ i₀ + k → Like σ i (fun p => firstStore p body) ρ q → (asideTurns σ body n i q).flag = 0#1 →
      Like σ (i + n) (fun p => firstStore p body) (turns body n i ρ) (asideTurns σ body n i q)
  | 0, _, _, _, _, h, _ => h
  | n + 1, i, ρ, q, hi, h, hq => by
    obtain ⟨new, h1, h2⟩ := takes_new ht
    have one := steps_like (by omega : i < i₀ + k) body (fun _ _ => 0) h h1 hw (turns_flag σ n (i + 1) _ hq)
    have := turns_like ht hw n (i + 1) (by omega) { one with old := fun p a ha => one.old p a (by have := h2 p; omega) } hq
    rw [turns_go h.out, show i + (n + 1) = i + 1 + n by omega]
    exact this

theorem claim4 : Claim4 := by
  intro Γ k body ht i σ hg
  have up : ∀ l, Same { { σ with out := .stop l } with out := Out.go } σ := fun l => ⟨hg.symm, rfl, rfl, fun _ => rfl⟩
  unfold many
  by_cases hw : body.all (Step.within k i σ.len) = true
  · by_cases hq : (asideTurns σ body k i ⟨σ.var, σ.mem, 0#1⟩).flag = 0#1
    · simp only [hw, hq, ite_true, hg]
      have := turns_like ht (List.all_eq_true.mp hw) k i (Nat.le_refl _) (ρ := σ) ⟨hg, rfl, rfl, rfl, fun _ _ _ => rfl⟩ hq
      exact ⟨this.out.symm, this.mem.symm, this.len.symm, fun _ => this.var.symm⟩
    · simp only [hw, hq, ite_true, ite_false]; exact up 0
  · simp only [hw, ite_false]; exact up 0

/-! ## All together -/

theorem claim5 : Claim5 @Loop.ok := by
  intro Γ l certs h n lo σ
  simp only [Loop.ok, Bool.and_eq_true, beq_iff_eq] at h
  obtain ⟨⟨hl, hp⟩, he⟩ := h
  have ok : ∀ p ∈ l.parts, BlockOK p.1 (l.block p) l.body := by
    intro p hm
    obtain ⟨n, hn, rfl⟩ := List.getElem_of_mem hm
    have := List.all_eq_true.mp hp (l.parts[n], certs[n]'(hl ▸ hn)) (List.mem_iff_getElem.mpr ⟨n, by simp [← hl, hn], by simp⟩)
    revert this
    generalize l.parts[n] = p
    obtain ⟨k, _ | b⟩ := p
    · exact fun h => claim4 k l.body h
    · exact fun h => claim1 k b l.body _ h
  have ends : Right lo l.body (l.end' lo) := by
    unfold Loop.end'
    split
    · next p h1 h2 =>
      exact claim3 lo p.1 _ l.body _ (ok p (List.mem_of_getLast? h2)) (by simpa [h1] using he) (plain lo)
    · exact plain lo
  have all : ∀ ps : List (Nat × Option (List (Step Γ))), (∀ p ∈ ps, p ∈ l.parts) →
      Right lo l.body (ps.foldr (fun p rest => blocks p.1 (l.block p) rest) (l.end' lo)) := by
    intro ps hs
    induction ps with
    | nil => exact ends
    | cons p ps ih => exact claim2 lo p.1 _ l.body _ (ok p (hs p (by simp))) (ih fun q hq => hs q (by simp [hq]))
  have := all l.parts (fun _ h => h) (n - min l.first n) (lo + min l.first n) (turns l.body (min l.first n) lo σ) (by omega) ⟨σ, by simp⟩
  rw [← turns_add, show min l.first n + (n - min l.first n) = n by omega] at this
  exact this

end Blocks
