import Blocks.Ahead
/-! # Many turns at once do what the plain loop does, for every loop that `takes` lets through. Proofs only. -/
namespace Ahead
set_option linter.deprecated false
set_option linter.unusedSimpArgs false
variable {F : Ops} {len : Nat → Nat} {body : List Step}

/-! ## A flag stays up -/

theorem step_flag (i : Nat) (σ : St) (q : Aside) (t : Nat → Nat) (s : Step) (h : (s.aside F i σ q t).1.flag = false) : q.flag = false := by
  cases s <;> simp only [Step.aside, Bool.or_eq_false_iff] at h <;> first | exact h | exact h.1

theorem steps_flag (i : Nat) (σ : St) : ∀ (b : List Step) (q : Aside) (t : Nat → Nat), (asideSteps F i σ b q t).flag = false → q.flag = false
  | [], _, _, h => h
  | s :: b, q, t, h => step_flag i σ q t s (steps_flag i σ b _ _ h)

theorem turns_flag (σ : St) : ∀ (n i : Nat) (q : Aside), (asideTurns F σ body n i q).flag = false → q.flag = false
  | 0, _, _, h => h
  | n + 1, i, q, h => steps_flag i σ body q _ (turns_flag σ n (i + 1) _ h)

/-! ## Sums: no part ever wraps, and none gets smaller -/

theorem most_right (i : Nat) (var tmp : Nat → Nat) : ∀ (e : Ex) (m : Nat), e.most = some m → e.eval F i var tmp ≤ m
  | .lit v, m, h => by simp only [Ex.most, Option.some.injEq] at h; simp [Ex.eval, h]
  | .low w a, m, h => by
    have hw : a.eval F i var tmp % 2 ^ w ≤ 2 ^ w - 1 := Nat.le_sub_one_of_lt (Nat.mod_lt _ (Nat.two_pow_pos w))
    simp only [Ex.most, Option.some.injEq] at h
    simp only [Ex.eval]
    split at h
    · next n hn => subst h; exact Nat.le_min.mpr ⟨Nat.le_trans (Nat.mod_le _ _) (most_right i var tmp a n hn), hw⟩
    · subst h; exact hw
  | .pick c a b, m, h => by
    simp only [Ex.most] at h
    split at h
    · next x y hx hy =>
      simp only [Option.some.injEq] at h; subst h
      have h1 := most_right i var tmp a x hx
      have h2 := most_right i var tmp b y hy
      simp only [Ex.eval]; split <;> omega
    · simp at h
  | .var _, _, h | .tmp _, _, h | .turn, _, h | .op .., _, h => by simp [Ex.most] at h

/-- All adding in these steps is of a kind that is known to be small, and with `v x` bits. -/
def Known (v : Nat → Nat) (b : List Step) : Prop := ∀ x w v' e, Step.add x w v' e ∈ b → e.most.isSome ∧ v' = v x

theorem step_part {v : Nat → Nat} (i : Nat) (σ : St) (q : Aside) (t : Nat → Nat) (s : Step) (b : List Step) (hk : Known v (s :: b)) (x : Nat)
    (h : q.part x + much x (s :: b) < 2 ^ v x) :
    q.part x ≤ (s.aside F i σ q t).1.part x ∧ (s.aside F i σ q t).1.part x + much x b ≤ q.part x + much x (s :: b) := by
  cases s with
  | add y w v' e =>
    obtain ⟨hm, rfl⟩ := hk y w v' e (by simp)
    obtain ⟨m, hm⟩ := Option.isSome_iff_exists.mp hm
    have := most_right (F := F) i q.var t e m hm
    simp only [much, hm, Option.getD_some] at h ⊢
    simp only [Step.aside, put]
    by_cases hy : y = x
    · subst hy
      simp only [ite_true] at h ⊢
      rw [Nat.mod_eq_of_lt (by omega)]
      omega
    · have hy' : ¬ x = y := fun h => hy h.symm
      simp only [hy, hy', ite_false]; omega
  | _ => simp only [Step.aside, much]; omega

theorem steps_part {v : Nat → Nat} (i : Nat) (σ : St) (x : Nat) : ∀ (b : List Step) (q : Aside) (t : Nat → Nat), Known v b → q.part x + much x b < 2 ^ v x →
    q.part x ≤ (asideSteps F i σ b q t).part x ∧ (asideSteps F i σ b q t).part x ≤ q.part x + much x b
  | [], q, t, _, _ => by simp [asideSteps, much]
  | s :: b, q, t, hk, h => by
    have h1 := step_part (F := F) i σ q t s b hk x h
    have h2 := steps_part i σ x b (s.aside F i σ q t).1 (s.aside F i σ q t).2 (fun x w v e he => hk x w v e (by simp [he])) (by omega)
    simp only [asideSteps]; omega

theorem turns_part {v : Nat → Nat} (σ : St) (x : Nat) (hk : Known v body) : ∀ (n i : Nat) (q : Aside), q.part x + n * much x body < 2 ^ v x →
    q.part x ≤ (asideTurns F σ body n i q).part x
  | 0, _, _, _ => Nat.le_refl _
  | n + 1, i, q, h => by
    rw [Nat.add_mul, Nat.one_mul] at h
    have h1 := steps_part (F := F) i σ x body q (fun _ => 0) hk (by omega)
    have h2 := turns_part σ x hk n (i + 1) (asideSteps F i σ body q fun _ => 0) (by omega)
    simp only [asideTurns]; omega

/-! ## One step, and one turn -/

/-- Expressions see only the variables that they read. -/
theorem eval_sees (i : Nat) (t : Nat → Nat) {a b : Nat → Nat} : ∀ (e : Ex), (∀ x, e.reads x = true → a x = b x) → e.eval F i a t = e.eval F i b t
  | .lit _, _ | .tmp _, _ | .turn, _ => rfl
  | .var x, h => h x (by simp [Ex.reads])
  | .low w a, h => by simp only [Ex.eval]; rw [eval_sees i t a fun x hx => h x (by simpa [Ex.reads] using hx)]
  | .pick c a b, h => by
    simp only [Ex.eval]
    rw [eval_sees i t c fun x hx => h x (by simp [Ex.reads, hx]), eval_sees i t a fun x hx => h x (by simp [Ex.reads, hx]), eval_sees i t b fun x hx => h x (by simp [Ex.reads, hx])]
  | .op _ _ a b, h => by
    simp only [Ex.eval]
    rw [eval_sees i t a fun x hx => h x (by simp [Ex.reads, hx]), eval_sees i t b fun x hx => h x (by simp [Ex.reads, hx])]

/-- Where steps may write. -/
def writes (body : List Step) (p : Nat) (o : Int) : Prop := ∃ e, Step.store p o e ∈ body

/-- `ρ` is where the plain loop is in turn `i`, and `q` the same in the block that began with `σ`. `sum` says which variables are sums, and `seen` which pieces
this turn has written to. -/
structure Like (body : List Step) (sum : Nat → Bool) (σ : St) (i : Nat) (seen : List Nat) (ρ : St) (q : Aside) : Prop where
  gone : ρ.gone = false
  var : ∀ x, ρ.var x = if sum x then σ.var x + q.part x else q.var x
  mem : ρ.mem = q.mem
  old : ∀ (p a : Nat), (∀ o : Int, writes body p o → (i : Int) + o + (if p ∈ seen then 1 else 0) ≤ a) → q.mem p a = σ.mem p a

/-- What is asked of a step: all that it looks at is there, it reads no sum, and only adds to one. -/
def Fine (sum : Nat → Bool) (w v : Nat → Nat) (s : Step) : Prop :=
  (∀ x, sum x = true → s.touches x = false) ∧ ∀ x w' v' e, s = Step.add x w' v' e → sum x = true ∧ w' = w x ∧ v' = v x ∧ e.most.isSome

theorem step_like {sum : Nat → Bool} {w v : Nat → Nat} {σ ρ : St} {q : Aside} {i : Nat} {seen : List Nat} {t : Nat → Nat} {s : Step} {b : List Step} {look : Bool}
    (h : Like body sum σ i seen ρ q) (hin : ∀ s' ∈ s :: b, s' ∈ body) (hf : Fine sum w v s) (ho : ordered body (s :: b) seen = true)
    (hr : ∀ p off, s.place = some (p, off) → there len p i off = true) (hq : (s.aside F i σ q t).1.flag = false)
    (hn : ∀ x, sum x = true → (s.aside F i σ q t).1.part x + σ.var x < 2 ^ w x) (hp : ∀ x, sum x = true → q.part x + much x (s :: b) < 2 ^ v x) :
    ∃ seen', ordered body b seen' = true ∧ Like body sum σ i seen' (s.run F len look i ρ t).1 (s.aside F i σ q t).1 ∧ (s.run F len look i ρ t).2 = (s.aside F i σ q t).2 := by
  have ev : ∀ e : Ex, (∀ x, sum x = true → e.reads x = false) → e.eval F i ρ.var t = e.eval F i q.var t := fun e he => by
    refine eval_sees i t e fun x hx => ?_
    rw [h.var, if_neg]; intro hs; rw [he x hs] at hx; simp at hx
  cases s with
  | tmp x e =>
    refine ⟨seen, by simpa [ordered] using ho, ?_, ?_⟩
    · exact h
    · simp only [Step.run, Step.aside]; rw [ev e fun x hx => by simpa [Step.touches] using hf.1 x hx]
  | load x p off =>
    simp only [ordered, Bool.and_eq_true, Bool.not_eq_true', List.contains_eq_mem, decide_eq_false_iff_not] at ho
    have there' := hr p off rfl
    have hi : 0 ≤ (i : Int) + off := by simp only [there, Bool.decide_and, Bool.and_eq_true, decide_eq_true_eq] at there'; exact there'.1
    have run : (Step.load x p off).run F len look i ρ t = (ρ, put t x (ρ.mem p (i + off).toNat)) := by simp [Step.run, there']
    refine ⟨seen, ho.2, by rw [run]; exact h, ?_⟩
    rw [run]
    simp only [Step.aside, h.mem]
    rw [h.old p _ fun o ⟨e, he⟩ => ?_]
    have := List.all_eq_true.mp ho.1.2 _ he
    simp only [ne_eq, not_true_eq_false, false_or, decide_eq_true_eq] at this
    simp only [ho.1.1, ite_false]; omega
  | stop w' c =>
    refine ⟨seen, by simpa [ordered] using ho, ?_⟩
    simp only [Step.aside, Bool.or_eq_false_iff, bne_eq_false_iff_eq] at hq ⊢
    have run : (Step.stop w' c).run F len look i ρ t = (ρ, t) := by
      simp only [Step.run]; rw [ev c fun x hx => by simpa [Step.touches] using hf.1 x hx, if_pos hq.2]
    rw [run]
    exact ⟨{ gone := h.gone, var := h.var, mem := h.mem, old := h.old }, rfl⟩
  | set x e =>
    refine ⟨seen, by simpa [ordered] using ho, ?_, rfl⟩
    have hx : sum x = false := by
      cases hs : sum x
      · rfl
      · have := hf.1 x hs; simp [Step.touches] at this
    refine { gone := h.gone, var := fun y => ?_, mem := h.mem, old := h.old }
    simp only [Step.run, Step.aside, put]
    rw [ev e fun y hy => by have := hf.1 y hy; simp only [Step.touches, Bool.or_eq_false_iff] at this; exact this.2]
    by_cases hy : y = x
    · subst hy; simp [hx]
    · simp only [hy, ite_false]; exact h.var y
  | add x w' v' e =>
    obtain ⟨hs, rfl, rfl, hm⟩ := hf.2 x w' v' e rfl
    obtain ⟨m, hm⟩ := Option.isSome_iff_exists.mp hm
    have e' := ev e fun y hy => by simpa [Step.touches] using hf.1 y hy
    have le := most_right (F := F) i q.var t e m hm
    have small := hp x hs
    simp only [much, ite_true, hm, Option.getD_some] at small
    have fits := hn x hs
    simp only [Step.aside, put, ite_true, Nat.mod_eq_of_lt (by omega : q.part x + e.eval F i q.var t < 2 ^ v x)] at fits ⊢
    have hv : ρ.var x = σ.var x + q.part x := by rw [h.var, if_pos hs]
    have run : (Step.add x (w x) (v x) e).run F len look i ρ t = ({ ρ with var := put ρ.var x (ρ.var x + e.eval F i ρ.var t) }, t) := by
      simp only [Step.run]; rw [e', if_pos (by omega)]
    rw [run]
    refine ⟨seen, by simpa [ordered] using ho, ⟨h.gone, fun y => ?_, h.mem, h.old⟩, rfl⟩
    simp only [put, e']
    by_cases hy : y = x
    · subst hy; simp only [ite_true, hs, hv]; omega
    · simp only [hy, ite_false]; exact h.var y
  | store p off e =>
    simp only [ordered, Bool.and_eq_true, Bool.not_eq_true', List.contains_eq_mem, decide_eq_false_iff_not] at ho
    have there' := hr p off rfl
    have hi : 0 ≤ (i : Int) + off := by simp only [there, Bool.decide_and, Bool.and_eq_true, decide_eq_true_eq] at there'; exact there'.1
    have e' := ev e fun y hy => by simpa [Step.touches] using hf.1 y hy
    have run : (Step.store p off e).run F len look i ρ t = ({ ρ with mem := put ρ.mem p (put (ρ.mem p) (i + off).toNat (e.eval F i ρ.var t)) }, t) := by simp [Step.run, there']
    rw [run]
    refine ⟨p :: seen, ho.2, ⟨h.gone, h.var, by simp only [Step.aside, h.mem, e'], fun r a ha => ?_⟩, rfl⟩
    simp only [Step.aside, put]
    by_cases hrp : r = p
    · subst hrp
      have := ha off ⟨e, hin _ (by simp)⟩
      simp only [List.mem_cons, true_or, ite_true] at this
      have hne : ¬ a = ((i : Int) + off).toNat := by omega
      rw [if_pos rfl, put, if_neg hne]
      exact h.old r a fun o ho' => by have := ha o ho'; simp only [List.mem_cons, true_or, ite_true, ho.1, ite_false] at this ⊢; omega
    · simp only [hrp, ite_false]
      exact h.old r a fun o ho' => by have := ha o ho'; simpa [hrp] using this

theorem steps_like {sum : Nat → Bool} {w v : Nat → Nat} {σ : St} {i : Nat} {look : Bool} (hk : Known v body) : ∀ (b : List Step) {ρ : St} {q : Aside} {seen : List Nat} (t : Nat → Nat),
    Like body sum σ i seen ρ q → (∀ s ∈ b, s ∈ body) → (∀ s ∈ b, Fine sum w v s) → ordered body b seen = true →
    (∀ s ∈ b, ∀ p off, s.place = some (p, off) → there len p i off = true) → (asideSteps F i σ b q t).flag = false →
    (∀ x, sum x = true → (asideSteps F i σ b q t).part x + σ.var x < 2 ^ w x) → (∀ x, sum x = true → q.part x + much x b < 2 ^ v x) →
    ∃ seen', Like body sum σ i seen' (steps F len look i b ρ t) (asideSteps F i σ b q t)
  | [], _, _, seen, _, h, _, _, _, _, _, _, _ => ⟨seen, h⟩
  | s :: b, ρ, q, seen, t, h, hin, hf, ho, hr, hq, hn, hp => by
    have hk' : Known v (s :: b) := fun x w v e he => hk x w v e (hin _ he)
    have hk'' : Known v b := fun x w v e he => hk x w v e (hin _ (by simp [he]))
    have grow := fun x hx => step_part (F := F) i σ q t s b hk' x (hp x hx)
    have rest := fun x (hx : sum x = true) => steps_part (F := F) i σ x b (s.aside F i σ q t).1 (s.aside F i σ q t).2 hk'' (by have := grow x hx; have := hp x hx; omega)
    obtain ⟨seen', ho', h', ht⟩ := step_like (F := F) (len := len) (look := look) h hin (hf s (by simp)) ho (hr s (by simp)) (steps_flag i σ b _ _ hq)
      (fun x hx => by have := rest x hx; have := hn x hx; simp only [asideSteps] at this; omega) hp
    simp only [steps, h.gone, Bool.false_eq_true, ite_false, asideSteps]
    rw [ht]
    exact steps_like hk b _ h' (fun s hs => hin s (by simp [hs])) (fun s hs => hf s (by simp [hs])) ho' (fun s hs => hr s (by simp [hs])) hq hn
      fun x hx => by have := grow x hx; have := hp x hx; omega

theorem turns_like {sum : Nat → Bool} {w v : Nat → Nat} {σ : St} {look : Bool} (hk : Known v body) (hf : ∀ s ∈ body, Fine sum w v s) (ho : ordered body body [] = true) :
    ∀ (n i : Nat) {ρ : St} {q : Aside} {seen : List Nat}, Like body sum σ i seen ρ q → (∀ s ∈ body, ∀ p off, s.place = some (p, off) → ∀ j, j < n → there len p (i + j) off = true) →
    (seen = [] ∨ n = 0) → (asideTurns F σ body n i q).flag = false → (∀ x, sum x = true → (asideTurns F σ body n i q).part x + σ.var x < 2 ^ w x) →
    (∀ x, sum x = true → q.part x + n * much x body < 2 ^ v x) →
    ∃ seen', Like body sum σ (i + n) seen' (turns F len look body n i ρ) (asideTurns F σ body n i q)
  | 0, _, _, _, seen, h, _, _, _, _, _ => ⟨seen, h⟩
  | n + 1, i, ρ, q, seen, h, hr, hs, hq, hn, hp => by
    have hs : seen = [] := hs.resolve_right (by omega)
    subst hs
    have hp' := fun x hx => by have := hp x hx; rwa [Nat.add_mul, Nat.one_mul] at this
    have grow := fun x hx => steps_part (F := F) i σ x body q (fun _ => 0) hk (by have := hp' x hx; omega)
    have rest := fun x hx => turns_part (F := F) σ x hk n (i + 1) (asideSteps F i σ body q fun _ => 0) (by have := hp' x hx; have := grow x hx; omega)
    obtain ⟨seen', h'⟩ := steps_like (F := F) (len := len) (look := look) hk body (fun _ => 0) h (fun _ h => h) hf ho (fun s hs p off hp => hr s hs p off hp 0 (by omega)) (turns_flag σ n (i + 1) _ hq)
      (fun x hx => by have := rest x hx; have := hn x hx; simp only [asideTurns] at this; omega) (fun x hx => by have := hp' x hx; omega)
    have h'' : Like body sum σ (i + 1) [] (steps F len look i body ρ fun _ => 0) (asideSteps F i σ body q fun _ => 0) :=
      { h' with old := fun p a ha => h'.old p a fun o ho => by have := ha o ho; simp only [List.not_mem_nil, ite_false] at this; split <;> omega }
    have := turns_like (look := look) hk hf ho n (i + 1) h'' (fun s hs p off hp j hj => by have := hr s hs p off hp (j + 1) (by omega); rwa [show i + 1 + j = i + (j + 1) by omega])
      (.inl rfl) hq hn (fun x hx => by have := hp' x hx; have := grow x hx; omega)
    simp only [turns, h.gone, Bool.false_eq_true, ite_false, asideTurns]
    rwa [show i + (n + 1) = i + 1 + n by omega]

/-! ## A block -/

theorem mem_sums {x w v : Nat} : (x, w, v) ∈ body.filterMap Step.sum ↔ ∃ e, Step.add x w v e ∈ body := by
  simp only [List.mem_filterMap]
  constructor
  · rintro ⟨s, hs, h⟩
    cases s <;> simp only [Step.sum, Option.some.injEq, reduceCtorEq, Prod.mk.injEq] at h
    obtain ⟨rfl, rfl, rfl⟩ := h; exact ⟨_, hs⟩
  · rintro ⟨e, he⟩; exact ⟨_, he, rfl⟩

theorem block_right {k : Nat} {σ τ : St} {i : Nat} {look : Bool} (ho : ordered body body [] = true) (hs : summed body k = true) (hg : σ.gone = false)
    (hr : ∀ s ∈ body, ∀ p off, s.place = some (p, off) → ∀ j, j < k → there len p (i + j) off = true) (h : block F k body i σ = some τ) :
    τ.gone = false ∧ turns F len look body k i σ = τ := by
  -- For each sum, how many bits it has and how many its part. Every step that adds to it says the same.
  let width (x : Nat) : Nat × Nat := ((body.filterMap Step.sum).find? (·.1 = x)).elim (0, 0) (·.2)
  let sum (x : Nat) : Bool := (body.filterMap Step.sum).any (·.1 = x)
  have all := fun s hs' => List.all_eq_true.mp hs s hs'
  have same : ∀ {x w v e}, Step.add x w v e ∈ body → width x = (w, v) ∧ e.most.isSome ∧ (∀ s ∈ body, s.touches x = false) ∧ k * much x body < 2 ^ v := by
    intro x w v e he
    have h1 := all _ he
    simp only [Bool.and_eq_true, List.all_eq_true, decide_eq_true_eq, Bool.not_eq_true'] at h1
    refine ⟨?_, h1.1.1, fun s hs => (h1.1.2 s hs).1, h1.2⟩
    have some' : ((body.filterMap Step.sum).find? (·.1 = x)).isSome := by
      rw [List.find?_isSome]; exact ⟨(x, w, v), mem_sums.mpr ⟨e, he⟩, by simp⟩
    obtain ⟨⟨y, w', v'⟩, hy⟩ := Option.isSome_iff_exists.mp some'
    have hx := List.find?_some hy
    simp only [decide_eq_true_eq] at hx; subst hx
    obtain ⟨e', he'⟩ := mem_sums.mp (List.mem_of_find?_eq_some hy)
    have := (h1.1.2 _ he').2
    simp only [Step.sum, ne_eq, not_true_eq_false, false_or, decide_eq_true_eq] at this
    simp only [width, hy, Option.elim_some, this.1, this.2]
  have sums : ∀ x, sum x = true → ∃ w v e, Step.add x w v e ∈ body := by
    intro x hx
    simp only [sum, List.any_eq_true, decide_eq_true_eq] at hx
    obtain ⟨⟨y, w, v⟩, hy, rfl⟩ := hx
    exact ⟨w, v, mem_sums.mp hy⟩
  have known : Known (fun x => (width x).2) body := fun x w v e he => by have := same he; exact ⟨this.2.1, by simp [this.1]⟩
  have fine : ∀ s ∈ body, Fine sum (fun x => (width x).1) (fun x => (width x).2) s := by
    intro s hs'
    refine ⟨fun x hx => ?_, fun x w v e he => ?_⟩
    · obtain ⟨w, v, e, he⟩ := sums x hx; exact (same he).2.2.1 s hs'
    · subst he
      have := same hs'
      refine ⟨?_, by simp [this.1], by simp [this.1], this.2.1⟩
      simp only [sum, List.any_eq_true, decide_eq_true_eq]
      exact ⟨(x, w, v), mem_sums.mpr ⟨e, hs'⟩, rfl⟩
  simp only [block] at h
  split at h
  · simp at h
  · next hn =>
    simp only [Bool.or_eq_true, not_or, Bool.not_eq_true, List.any_eq_false, decide_eq_true_eq, Nat.not_le] at hn
    simp only [Option.some.injEq] at h
    obtain ⟨seen, got⟩ := turns_like (F := F) (len := len) (look := look) (σ := σ) (sum := sum) (w := fun x => (width x).1) (v := fun x => (width x).2) known fine ho k i (ρ := σ)
      (q := ⟨σ.var, fun _ => 0, σ.mem, false⟩) (seen := []) ⟨hg, by simp, rfl, fun _ _ _ => rfl⟩ hr (.inl rfl) hn.1
      (fun x hx => by
        obtain ⟨w, v, e, he⟩ := sums x hx
        have := hn.2 (x, w, v) (mem_sums.mpr ⟨e, he⟩)
        simp only [(same he).1]; simp only at this; omega)
      (fun x hx => by
        obtain ⟨w, v, e, he⟩ := sums x hx
        have := (same he).2.2.2
        simp only [(same he).1]; omega)
    have hv := funext got.var
    have hm := got.mem
    have hg' := got.gone
    have : turns F len look body k i σ = τ := by
      subst h
      generalize turns F len look body k i σ = ρ at hv hm hg'
      cases ρ
      simp only at hv hm hg'
      subst hv hm hg'
      simp [hg, sum]
    exact ⟨this ▸ hg', this⟩

/-! ## The loop -/

theorem turns_done (look : Bool) (n i : Nat) (σ : St) (h : σ.gone = true) : turns F len look body n i σ = σ := by cases n <;> simp [turns, h]

theorem turns_add (look : Bool) (a : Nat) : ∀ (i b : Nat) (σ : St), turns F len look body (a + b) i σ = turns F len look body b (i + a) (turns F len look body a i σ) := by
  induction a with
  | zero => intro i b σ; simp [turns]
  | succ a ih =>
    intro i b σ
    cases h : σ.gone
    · rw [Nat.add_right_comm]; simp only [turns, h, Bool.false_eq_true, ite_false]; rw [ih]; congr 1; omega
    · rw [turns_done _ _ _ _ h, turns_done _ _ _ _ h, turns_done _ _ _ _ h]

/-- What a part of `ahead` has to do: it does some turns of the loop, and never leaves it. -/
def Goes (F : Ops) (len : Nat → Nat) (body : List Step) (last i : Nat) (σ : St) (i' : Nat) (τ : St) : Prop :=
  i ≤ i' ∧ (i' ≤ last ∨ i' = i) ∧ τ.gone = false ∧ turns F len true body (i' - i) i σ = τ

theorem Goes.refl (hg : σ.gone = false) : Goes F len body last i σ i σ := ⟨Nat.le_refl _, .inr rfl, hg, by simp [turns]⟩

theorem Goes.trans (h : Goes F len body last i σ j τ) (h' : Goes F len body last j τ k π) : Goes F len body last i σ k π := by
  obtain ⟨h1, h2, _, h4⟩ := h
  obtain ⟨g1, g2, g3, g4⟩ := h'
  refine ⟨by omega, by omega, g3, ?_⟩
  rw [show k - i = (j - i) + (k - j) by omega, turns_add, h4, show i + (j - i) = j by omega, g4]

/-- All that is looked at is there in every turn before `last`. -/
def Roomy (len : Nat → Nat) (body : List Step) (last i : Nat) : Prop := ∀ s ∈ body, ∀ p off, s.place = some (p, off) → ∀ j, i ≤ j → j < last → there len p j off = true

theorem rounds_right {k last : Nat} (hk : 0 < k) (ho : ordered body body [] = true) (hs : summed body k = true) : ∀ (m i : Nat) (σ : St), σ.gone = false → Roomy len body last i →
    Goes F len body last i σ (rounds F k body m (last - i) i σ).2.1 (rounds F k body m (last - i) i σ).2.2
  | 0, _, _, hg, _ => Goes.refl hg
  | m + 1, i, σ, hg, hr => by
    simp only [rounds]
    split
    · exact Goes.refl hg
    · next hn =>
      split
      · next τ hb =>
        obtain ⟨hg', ht⟩ := block_right (F := F) (len := len) (look := true) ho hs hg (fun s hs p off hp j hj => hr s hs p off hp (i + j) (by omega) (by omega)) hb
        have := rounds_right hk ho hs m (i + k) τ hg' fun s hs p off hp j hj => hr s hs p off hp j (by omega)
        rw [show last - i - k = last - (i + k) by omega]
        exact Goes.trans ⟨by omega, .inl (by omega), hg', by rw [show i + k - i = k by omega]; exact ht⟩ this
      · exact Goes.refl hg

theorem sizes_right {last : Nat} (ho : ordered body body [] = true) : ∀ (ks : List (Nat × Bool)) (i : Nat) (σ : St), (∀ k ∈ ks, 0 < k.1 ∧ summed body k.1 = true) → σ.gone = false →
    Roomy len body last i → Goes F len body last i σ (sizes F body last ks i σ).1 (sizes F body last ks i σ).2
  | [], _, _, _, hg, _ => Goes.refl hg
  | (k, once) :: ks, i, σ, hk, hg, hr => by
    have one := rounds_right (F := F) (len := len) (last := last) (hk (k, once) (by simp)).1 ho (hk (k, once) (by simp)).2 (if once then 1 else last - i) i σ hg hr
    rw [sizes]
    generalize rounds F k body (if once = true then 1 else last - i) (last - i) i σ = got at one ⊢
    obtain ⟨up, i', σ'⟩ := got
    simp only
    split
    · exact one
    · exact one.trans (sizes_right ho ks i' σ' (fun k h => hk k (by simp [h])) one.2.2.1 fun s hs p off hp j hj => hr s hs p off hp j (Nat.le_trans one.1 hj))

theorem place_there {s : Step} {i : Nat} (h : s.place = some (p, off)) (ht : there len p i off = true) (look : Bool) (σ : St) (t : Nat → Nat) :
    s.run F len look i σ t = s.run F len true i σ t := by
  cases s <;> simp only [Step.place, Option.some.injEq, reduceCtorEq, Prod.mk.injEq] at h
  all_goals obtain ⟨rfl, rfl⟩ := h; simp [Step.run, ht]

theorem calm_step {s : Step} {i : Nat} (hc : calm [s] = true) (hr : ∀ p off, s.place = some (p, off) → there len p i off = true) (σ : St) (t : Nat → Nat) (hg : σ.gone = false) :
    s.run F len false i σ t = s.run F len true i σ t ∧ (s.run F len true i σ t).1.gone = false := by
  cases s with
  | stop | add => simp [calm] at hc
  | load x p off => have := hr p off rfl; simp [Step.run, this, hg]
  | store p off e => have := hr p off rfl; simp [Step.run, this, hg]
  | _ => simp [Step.run, hg]

theorem calm_steps {i : Nat} : ∀ (b : List Step) (σ : St) (t : Nat → Nat), calm b = true → (∀ s ∈ b, ∀ p off, s.place = some (p, off) → there len p i off = true) → σ.gone = false →
    steps F len false i b σ t = steps F len true i b σ t ∧ (steps F len true i b σ t).gone = false
  | [], _, _, _, _, hg => ⟨rfl, hg⟩
  | s :: b, σ, t, hc, hr, hg => by
    have hc' : calm [s] = true ∧ calm b = true := by simpa [calm] using hc
    have one := calm_step (F := F) (len := len) hc'.1 (hr s (by simp)) σ t hg
    have rest := calm_steps b (s.run F len true i σ t).1 (s.run F len true i σ t).2 hc'.2 (fun s hs => hr s (by simp [hs])) one.2
    simp only [steps, hg, Bool.false_eq_true, ite_false, one.1]
    exact rest

theorem calm_turns {last : Nat} (hc : calm body = true) : ∀ (n i : Nat) (σ : St), Roomy len body last i → i + n ≤ last → σ.gone = false →
    turns F len false body n i σ = turns F len true body n i σ ∧ (turns F len true body n i σ).gone = false
  | 0, _, _, _, _, hg => ⟨rfl, hg⟩
  | n + 1, i, σ, hr, hn, hg => by
    have one := calm_steps (F := F) (len := len) body σ (fun _ => 0) hc (fun s hs p off hp => hr s hs p off hp i (Nat.le_refl _) (by omega)) hg
    have rest := calm_turns hc n (i + 1) _ (fun s hs p off hp j hj => hr s hs p off hp j (by omega)) (by omega) one.2
    simp only [turns, hg, Bool.false_eq_true, ite_false, one.1]
    exact rest

theorem room_right (i : Nat) : ∀ (b : List Step) (e : Int),
    (room len b i e ≤ e ∨ room len b i e ≤ i) ∧ ∀ s ∈ b, ∀ p off, s.place = some (p, off) → ∀ j : Nat, i ≤ j → (j : Int) < room len b i e → there len p j off = true
  | [], e => ⟨.inl (Int.le_refl _), by simp⟩
  | s :: b, e => by
    -- One step only ever makes it less, or leaves no turn at all.
    let e' : Int := match s.place with | some (p, off) => if (i : Int) + off < 0 then i else min e (len p - off) | none => e
    have ih := room_right i b e'
    have eq : room len (s :: b) i e = room len b i e' := rfl
    rw [eq]
    constructor
    · rcases ih.1 with h | h
      · have : e' ≤ e ∨ e' ≤ i := by
          simp only [e']; split
          · split
            · exact .inr (Int.le_refl _)
            · exact .inl (Int.min_le_left _ _)
          · exact .inl (Int.le_refl _)
        omega
      · exact .inr h
    · intro s' hs' p off hp j hj hl
      rcases List.mem_cons.mp hs' with rfl | hs'
      · have : e' = if (i : Int) + off < 0 then (i : Int) else min e (len p - off) := by simp only [e', hp]
        simp only [there, Bool.decide_and, Bool.and_eq_true, decide_eq_true_eq]
        split at this
        · rcases ih.1 with h | h <;> omega
        · have := Int.min_le_right e (len p - off)
          rcases ih.1 with h | h <;> omega
      · exact ih.2 s' hs' p off hp j hj hl

/-- **The claim holds.** -/
theorem right : Claim := by
  intro F len body ks last i σ ht hl hg
  simp only [takes, Bool.and_eq_true, List.all_eq_true, decide_eq_true_eq] at ht
  obtain ⟨le, all⟩ := room_right (len := len) i body last
  have roomy : Roomy len body (room len body i last).toNat i := fun s hs p off hp j hj hjl => all s hs p off hp j hj (by omega)
  have some' : ∀ {i' τ}, Goes F len body (room len body i last).toNat i σ i' τ →
      i ≤ i' ∧ i' ≤ last ∧ τ.gone = false ∧ turns F len true body (last - i') i' τ = turns F len true body (last - i) i σ := by
    rintro i' τ ⟨h1, h2, h3, h4⟩
    refine ⟨h1, by omega, h3, ?_⟩
    rw [show last - i = (i' - i) + (last - i') by omega, turns_add, h4, show i + (i' - i) = i' by omega]
  simp only [ahead]
  split
  · next hc =>
    have := calm_turns (F := F) (len := len) (last := (room len body i last).toNat) hc ((room len body i last).toNat - i) i σ
    by_cases h : i ≤ (room len body i last).toNat
    · have := this roomy (by omega) hg
      refine some' ⟨by omega, by omega, this.1 ▸ this.2, ?_⟩
      rw [this.1]; congr 1; omega
    · refine some' ⟨by omega, by omega, ?_, ?_⟩ <;> simp [show (room len body i last).toNat - i = 0 by omega, show max i (room len body i last).toNat - i = 0 by omega, turns, hg]
  · exact some' (sizes_right ht.1 ks i σ ht.2 hg roomy)

end Ahead
