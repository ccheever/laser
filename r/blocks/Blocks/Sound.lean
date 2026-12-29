import Blocks.Run
/-! # A yes of the checker can be believed: claim 1. Proofs only. -/
namespace Blocks
open Std.Tactic.BVDecide
variable {Γ : Sig} {f : Nat → BVExpr.PackedBitVec} {i : Nat} {σ₀ σ : St Γ} {s : Sy Γ} {t : Tmp Γ}

/-! ## A whole turn, or a block -/

theorem steps_done (i : Nat) (b : List (Step Γ)) (σ : St Γ) (t : Tmp Γ) (h : σ.out ≠ .go) : steps i b σ t = σ := by
  cases b <;> simp [steps, h]

/-- After a stop or a return nothing counts any more. -/
theorem step_idle (h : Rel f i σ₀ s σ t) (hg : σ.out ≠ .go) (j : Nat) (st : Step Γ) : Rel f i σ₀ (st.sym false j s) σ t := by
  have h0 : val f s.go = 0#1 := (one_or _).resolve_right fun h' => hg (h.go.mp h')
  have z : ∀ x : BitVec 1, 0#1 &&& x = 0#1 := by decide
  have o : ∀ x : BitVec 1, x ||| 0#1 = x := by decide
  cases st with
  | tmp x n e => exact { h with tmp := fun h' => absurd h' hg }
  | load on m x n p off hw => exact { h with go := by simp [Step.sym, h0, z, hg], tmp := fun h' => absurd h' hg }
  | need on m c => exact { h with go := by simp [Step.sym, h0, z, hg] }
  | set on x e =>
    refine { h with var := fun y => ?_ }
    have := look_put f (lookVar s.var) σ.var x (.choose (.both s.go (on.sym j s 0)) (e.sym j s 0) (lookVar s.var x)) (σ.var x)
      (by simp [h0, z, h.var]) h.var y
    rw [put_same (β := fun x => BitVec (Γ.var x))] at this
    exact this
  | store on m p n off e =>
    refine { h with go := by simp [Step.sym, h0, z, hg], mem := fun q c => ?_ }
    show val f (lookMem ((Array.ofFn fun l : Fin n => (⟨p, j + off + l,
      .choose (.both (.both s.go (.either (.no (on.sym j s 0)) (fits p (j + off + n)))) (on.sym j s 0)) (e.sym j s l) (lookMem s.mem p (j + off + l))⟩ :
        (p : Nat) × Nat × V (Γ.mem p))).toList ++ s.mem) q c) = _
    rw [Array.toList_ofFn, look_store p s.mem n (j + off)
      (fun l => .choose (.both (.both s.go (.either (.no (on.sym j s 0)) (fits p (j + off + n)))) (on.sym j s 0)) (e.sym j s l) (lookMem s.mem p (j + off + l))) q c]
    by_cases hq : p = q
    · subst hq
      by_cases hr : j + off ≤ c ∧ c < j + off + n
      · have h3 : j + off + (c - (j + off)) = c := by omega
        simp [hr, h0, z, h3, h.mem]
      · simp [hr, h.mem]
    · simp [hq, h.mem]
  | ret on e =>
    exact { h with
      go := by simp [Step.sym, h0, z, hg]
      ret := by simp [Step.sym, h0, z, o, h.ret]
      value := fun v hv => by simp [Step.sym, h0, z, h.value v hv] }

theorem fold_idle (j : Nat) : ∀ (b : List (Step Γ)) {s : Sy Γ}, Rel f i σ₀ s σ t → σ.out ≠ .go → Rel f i σ₀ (b.foldl (Step.sym false j) s) σ t
  | [], _, h, _ => h
  | st :: b, _, h, hg => fold_idle j b (step_idle h hg j st) hg

theorem fold_rel (hs : Stands f i σ₀) (calm : Bool) (j : Nat) : ∀ (b : List (Step Γ)) {s : Sy Γ} {σ : St Γ} {t : Tmp Γ}, Rel f i σ₀ s σ t →
    (calm = true → (steps (i + j) b σ t).out = .go) → ∃ t', Rel f i σ₀ (b.foldl (Step.sym calm j) s) (steps (i + j) b σ t) t'
  | [], _, _, t, h, _ => ⟨t, h⟩
  | st :: b, s, σ, t, h, hc => by
    by_cases hg : σ.out = .go
    · have e : steps (i + j) (st :: b) σ t = steps (i + j) b (st.run (i + j) σ t).1 (st.run (i + j) σ t).2 := by simp [steps, hg]
      rw [e] at hc ⊢
      refine fold_rel hs calm j b (step_rel hs h hg calm j st fun h' => ?_) hc
      exact Classical.byContradiction fun hn => hn (steps_done _ b _ _ hn ▸ hc h')
    · rw [steps_done _ _ _ _ hg] at hc ⊢
      have : calm = false := by cases calm <;> simp_all
      subst this
      exact ⟨t, fold_idle j (st :: b) h hg⟩

/-- Nothing that a turn has worked out is there in the next one. -/
theorem Rel.fresh (h : Rel f i σ₀ s σ t) : Rel f i σ₀ { s with tmp := [] } σ fun _ _ => 0 := { h with tmp := fun _ _ _ => rfl }

theorem once_rel (hs : Stands f i σ₀) (h : Rel f i σ₀ s σ t) (calm : Bool) (j : Nat) (b : List (Step Γ))
    (hc : calm = true → (once (i + j) b σ).out = .go) : ∃ t', Rel f i σ₀ (symSteps calm j b s) (once (i + j) b σ) t' :=
  fold_rel hs calm j b h.fresh hc

theorem turns_done (body : List (Step Γ)) (n i : Nat) (σ : St Γ) (h : σ.out ≠ .go) : turns body n i σ = σ := by
  cases n <;> simp [turns, h]

/-- Many turns, whatever comes of them. -/
theorem turns_rel (hs : Stands f i σ₀) (body : List (Step Γ)) : ∀ (n j : Nat) {s : Sy Γ} {σ : St Γ} {t : Tmp Γ}, Rel f i σ₀ s σ t →
    ∃ t', Rel f i σ₀ (symTurns false body n j s).2 (turns body n (i + j) σ) t'
  | 0, _, _, _, t, h => ⟨t, h⟩
  | n + 1, j, s, σ, t, h => by
    by_cases hg : σ.out = .go
    · obtain ⟨t', h'⟩ := once_rel hs h false j body (by simp)
      have := turns_rel hs body n (j + 1) h'
      rw [← Nat.add_assoc] at this
      simpa [turns, hg, symTurns] using this
    · rw [turns_done _ _ _ _ hg]
      have h' := fold_idle j body h.fresh hg
      have := turns_rel hs body n (j + 1) (s := symSteps false j body s) h'
      rw [turns_done _ _ _ _ hg] at this
      simpa [symTurns] using this

/-- Many turns that all go to their end, because the checker has asked about each of them. -/
theorem turns_calm (hs : Stands f i σ₀) (body : List (Step Γ)) : ∀ (n j : Nat) {s : Sy Γ} {σ : St Γ} {t : Tmp Γ}, Rel f i σ₀ s σ t → σ.out = .go →
    (∀ a ∈ (symTurns true body n j s).1.zipIdx j, val f (symSteps false a.2 body a.1).go = 1#1) →
    (turns body n (i + j) σ).out = .go ∧ ∃ t', Rel f i σ₀ (symTurns true body n j s).2 (turns body n (i + j) σ) t'
  | 0, _, _, _, t, h, hg, _ => ⟨hg, t, h⟩
  | n + 1, j, s, σ, t, h, hg, hq => by
    simp only [symTurns, List.zipIdx_cons, List.mem_cons, forall_eq_or_imp] at hq
    obtain ⟨t', h'⟩ := once_rel hs h false j body (by simp)
    have hg' := h'.go.mp hq.1
    obtain ⟨t'', h''⟩ := once_rel hs h true j body fun _ => hg'
    have := turns_calm hs body n (j + 1) h'' hg' hq.2
    rw [← Nat.add_assoc] at this
    simpa [turns, hg, symTurns] using this

/-! ## The questions -/

theorem valQ_all (l : List Q) (h : ∀ q ∈ l, valQ f q = true) : valQ f (Q.all l) = true := by
  induction l with
  | nil => rfl
  | cons q l ih =>
    show (valQ f q && valQ f (Q.all l)) = true
    rw [h q (by simp), ih fun q' h' => h q' (by simp [h'])]; rfl

theorem fewer_true (hs : Stands f i σ₀) (p : Nat) : ∀ l, ∀ q ∈ fewer p l, valQ f q = true
  | [], q, h => by simp [fewer] at h
  | [_], q, h => by simp [fewer] at h
  | c :: d :: r, q, h => by
    rw [fewer, List.mem_cons] at h
    rcases h with rfl | h
    · split
      · next hcd =>
        show (!valQ f (Q.is (fits p d)) || valQ f (Q.is (fits p c))) = true
        have e : ∀ c, val f (fits p c) = BitVec.ofBool (decide (i + c ≤ σ₀.len p)) := fun c => val_atom f (hs.fit p c)
        rw [valQ_is, valQ_is, e, e]
        by_cases hd : i + d ≤ σ₀.len p
        · have hc : i + c ≤ σ₀.len p := by omega
          simp [hd, hc]
        · simp [hd]
      · rfl
    · exact fewer_true hs p (d :: r) q h

theorem room_true (hs : Stands f i σ₀) (k : Nat) (block body : List (Step Γ)) : valQ f (room k block body) = true := by
  refine valQ_all _ fun q hq => ?_
  obtain ⟨p, _, h⟩ := List.mem_flatMap.mp hq
  exact fewer_true hs p _ q h

theorem is_true {a : V 1} (h : val f a = 1#1) : valQ f (Q.is a) = true := by rw [valQ_is, h]; rfl
theorem not_is {a : V 1} (h : valQ f (.not (Q.is a)) = false) : val f a = 1#1 := by
  rw [valQ_not, valQ_is] at h; simpa using h
theorem no_differ {a b : V w} (h : valQ f (Q.differ a b) = false) : val f a = val f b := by
  rw [valQ_differ] at h; simpa using h
theorem both_true {a b : Q} (ha : valQ f a = true) (hb : valQ f b = true) : valQ f (Q.and a b) = true := by rw [valQ_and, ha, hb]; rfl

theorem fresh_holds {q : Q} {f : Nat → BVExpr.PackedBitVec} (h : valQ f q = true) : (fresh q).Holds f := by
  unfold fresh; split
  · exact learnQ_holds _ nothing h
  · exact nothing

theorem settle_ok : ∀ (qs : List Ask) (was : Option (Q × Known)), (∀ q k, was = some (q, k) → k = fresh q) →
    (settle was qs).map (·.1) = qs ∧ ∀ x ∈ settle was qs, x.2 = true → easy (fresh x.1.known) x.1.wrong = true
  | [], _, _ => by simp [settle]
  | a :: r, was, h => by
    have hk : learned was a.known = fresh a.known := by
      unfold learned
      split
      · next q k => split
                    · next e => rw [← e]; exact h q k rfl
                    · rfl
      · rfl
    have ih := settle_ok r (some (a.known, fresh a.known)) (by intro q k e; cases e; rfl)
    simp only [settle, hk, List.map_cons, ih.1, List.mem_cons, true_and]
    rintro x (rfl | hx)
    · intro h'; exact (Bool.and_eq_true_iff.mp h').2
    · exact ih.2 x hx

theorem judged_all {qs : List Ask} {certs : List String} (h : judgeAll qs certs = true) :
    ∀ a ∈ qs, ∀ f, valQ f a.known = true → valQ f a.wrong = false := by
  intro a ha f hk
  obtain ⟨h1, h2⟩ := settle_ok qs none (by intro q k e; cases e)
  simp only [judgeAll, List.all_map, Bool.and_eq_true, beq_iff_eq] at h
  have hl : (settle none qs).length = qs.length := by rw [← List.length_map (f := (·.1)), h1]
  obtain ⟨n, hn, rfl⟩ := List.getElem_of_mem ha
  have e : ((settle none qs)[n]'(hl ▸ hn)).1 = qs[n] := by
    have := List.getElem_map (·.1) (l := settle none qs) (i := n) (h := by simpa [hl] using hn)
    rw [← this]; congr 1
  have := List.all_eq_true.mp h.2 ((settle none qs)[n]'(hl ▸ hn), certs[n]'(h.1 ▸ hn)) (List.mem_iff_getElem.mpr ⟨n, by simp [hl, ← h.1, hn], by simp⟩)
  replace this : (((settle none qs)[n]'(hl ▸ hn)).2 || ((settle none qs)[n]'(hl ▸ hn)).1.judge (certs[n]'(h.1 ▸ hn))) = true := this
  rw [Bool.or_eq_true] at this
  rcases this with this | this
  · have := h2 _ (List.getElem_mem (hl ▸ hn)) this
    rw [e] at this
    exact easy_false (fresh_holds hk) this
  · rw [e] at this
    simp only [Ask.judge] at this
    split at this
    · exact never _ _ this f
    · have := never _ _ this f
      simpa [hk] using this

theorem judged {k : Nat} {block body : List (Step Γ)} {certs : List String} (h : verdict k block body certs = true) :
    ∀ a ∈ questions k block body, ∀ f, valQ f a.known = true → valQ f a.wrong = false := judged_all h

theorem look_var_new (l : List ((x : Nat) × V (Γ.var x))) (x : Nat) (h : x ∉ vars l) : lookVar l x = .var (varAtom x) := by
  induction l with
  | nil => rfl
  | cons a l ih =>
    simp only [vars, List.mem_eraseDups, List.map_cons, List.mem_cons, not_or] at h ih
    simp only [lookVar]; rw [dif_neg (Ne.symm h.1), ih h.2]

theorem look_mem_new (l : List ((p : Nat) × Nat × V (Γ.mem p))) (p c : Nat) (h : (p, c) ∉ cells l) : lookMem l p c = .var (memAtom p c) := by
  induction l with
  | nil => rfl
  | cons a l ih =>
    simp only [cells, List.mem_eraseDups, List.map_cons, List.mem_cons, not_or, Prod.mk.injEq] at h ih
    simp only [lookMem]
    by_cases hp : a.1 = p
    · have : a.2.1 ≠ c := fun hc => h.1 ⟨hp.symm, hc.symm⟩
      subst hp; simp only [dite_true, if_neg this]; exact ih h.2
    · rw [dif_neg hp]; exact ih h.2

theorem same_bytes {w : Nat} (a b : BitVec w) (h : ∀ n, n < (w + 7) / 8 → a.extractLsb' (8 * n) 8 = b.extractLsb' (8 * n) 8) : a = b := by
  apply BitVec.eq_of_getLsbD_eq
  intro n hn
  have := congrArg (·.getLsbD (n % 8)) (h (n / 8) (by omega))
  simp only [BitVec.getLsbD_extractLsb'] at this
  have h1 : n % 8 < 8 := by omega
  have h2 : 8 * (n / 8) + n % 8 = n := by omega
  simpa [h1, h2] using this

/-- **Claim 1.** -/
theorem claim1 : Claim1 @verdict := by
  intro Γ k block body certs hv i σ hg
  obtain ⟨f, hs, _⟩ := stands i σ fun _ _ => 0
  have ask := judged hv
  have hr := room_true hs k block body
  have h0 := start hs hg
  obtain ⟨t, hb⟩ := once_rel hs h0 false 0 block (by simp)
  rw [Nat.add_zero] at hb
  -- Memory is the same everywhere if it is at each fixed distance from `i`.
  have mems : ∀ {τ : St Γ}, (∀ p a, a < i → τ.mem p a = σ.mem p a) → ∀ {π : St Γ}, (∀ p a, a < i → π.mem p a = σ.mem p a) →
      (∀ p c, τ.mem p (i + c) = π.mem p (i + c)) → τ.mem = π.mem := by
    intro τ h1 π h2 h
    funext p a
    by_cases ha : a < i
    · rw [h1 p a ha, h2 p a ha]
    · have := h p (a - i); rwa [show i + (a - i) = a by omega] at this
  show match (once i block σ).out with | .stop _ => _ | _ => _
  cases ho : (once i block σ).out with
  | go =>
    have hbg := hb.go.mpr ho
    have known : ∀ a ∈ questions k block body, a.known = Q.and (room k block body) (Q.is (symSteps false 0 block ({} : Sy Γ)).go) → valQ f a.wrong = false := by
      intro a ha hk; exact ask a ha f (hk ▸ both_true hr (is_true hbg))
    obtain ⟨t', hbc⟩ := once_rel hs h0 true 0 block (by simp [ho])
    rw [Nat.add_zero] at hbc
    obtain ⟨hpg, t'', hp⟩ := turns_calm hs body k 0 h0 hg (by
      intro a ha
      have := known ⟨_, _⟩ (by
        simp only [questions, List.append_assoc]
        exact List.mem_append_left _ (List.mem_map.mpr ⟨a, ha, rfl⟩)) rfl
      exact not_is this)
    rw [Nat.add_zero] at hpg hp
    refine ⟨ho.trans hpg.symm, mems hb.low hp.low fun p c => ?_, hb.len.trans hp.len.symm, fun _ => ?_⟩
    · rw [← hbc.mem, ← hp.mem]
      by_cases hc : (p, c) ∈ cells ((symSteps true 0 block ({} : Sy Γ)).mem ++ (symTurns true body k 0 ({} : Sy Γ)).2.mem)
      · refine same_bytes _ _ fun n hn => ?_
        have := known ⟨_, _⟩ (by
          simp only [questions, List.append_assoc]
          refine List.mem_append_right _ (List.mem_append_right _ (List.mem_append_left _ (List.mem_flatMap.mpr ⟨(p, c), hc, ?_⟩)))
          exact List.mem_map.mpr ⟨_, List.mem_map.mpr ⟨n, List.mem_range.mpr hn, rfl⟩, rfl⟩) rfl
        exact (no_differ this).symm
      · simp only [cells, List.mem_eraseDups, List.map_append, List.mem_append, not_or] at hc
        rw [look_mem_new _ p c (by simpa [cells] using hc.1), look_mem_new _ p c (by simpa [cells] using hc.2)]
    · funext x
      rw [← hbc.var, ← hp.var]
      by_cases hc : x ∈ vars ((symSteps true 0 block ({} : Sy Γ)).var ++ (symTurns true body k 0 ({} : Sy Γ)).2.var)
      · have := known ⟨_, _⟩ (by
          simp only [questions, List.append_assoc]
          exact List.mem_append_right _ (List.mem_append_left _ (List.mem_map.mpr ⟨x, hc, rfl⟩))) rfl
        exact (no_differ this).symm
      · simp only [vars, List.mem_eraseDups, List.map_append, List.mem_append, not_or] at hc
        rw [look_var_new _ x (by simpa [vars] using hc.1), look_var_new _ x (by simpa [vars] using hc.2)]
  | ret v =>
    have hbr := hb.ret.mpr ⟨v, ho⟩
    obtain ⟨t', hp⟩ := turns_rel hs body k 0 h0
    rw [Nat.add_zero] at hp
    have hne : (symSteps false 0 block ({} : Sy Γ)).ret ≠ .const 0 := by intro h; rw [h] at hbr; simp at hbr
    have known : ∀ a ∈ questions k block body, a.known = Q.and (room k block body) (Q.is (symSteps false 0 block ({} : Sy Γ)).ret) → valQ f a.wrong = false := by
      intro a ha hk; exact ask a ha f (hk ▸ both_true hr (is_true hbr))
    have q1 := known ⟨_, _⟩ (by
      simp only [questions, List.append_assoc, if_neg hne]
      exact List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_left _ (List.mem_cons_self ..))))) rfl
    have q2 := known ⟨_, _⟩ (by
      simp only [questions, List.append_assoc, if_neg hne]
      exact List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_left _ (List.mem_cons_of_mem _ (List.mem_cons_self ..)))))) rfl
    obtain ⟨v', hv'⟩ := hp.ret.mp (not_is q1)
    have : v' = v := by rw [← hp.value v' hv', ← hb.value v ho, no_differ q2]
    subst this
    refine ⟨ho.trans hv'.symm, mems hb.low hp.low fun p c => ?_, hb.len.trans hp.len.symm, fun h => by simp [ho] at h⟩
    rw [← hb.mem, ← hp.mem]
    by_cases hc : (p, c) ∈ cells ((symSteps false 0 block ({} : Sy Γ)).mem ++ (symTurns false body k 0 ({} : Sy Γ)).2.mem)
    · have := known ⟨_, _⟩ (by
        simp only [questions, List.append_assoc, if_neg hne]
        exact List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _
          (List.mem_append_left _ (List.mem_map.mpr ⟨(p, c), hc, rfl⟩)))))) rfl
      exact (no_differ this).symm
    · simp only [cells, List.mem_eraseDups, List.map_append, List.mem_append, not_or] at hc
      rw [look_mem_new _ p c (by simpa [cells] using hc.1), look_mem_new _ p c (by simpa [cells] using hc.2)]
  | stop l =>
    have h1 : val f (symSteps false 0 block ({} : Sy Γ)).go ≠ 1#1 := by rw [Ne, hb.go, ho]; simp
    have h2 : val f (symSteps false 0 block ({} : Sy Γ)).ret ≠ 1#1 := by rw [Ne, hb.ret, ho]; simp
    have h3 : val f (.not (.or (symSteps false 0 block ({} : Sy Γ)).go (symSteps false 0 block ({} : Sy Γ)).ret) : V 1) = 1#1 := by
      rw [val_not, not_one, val_or, Ne, or_one]; exact fun h => h.elim h1 h2
    have known : ∀ a ∈ questions k block body, a.known = Q.and (room k block body)
        (Q.is (.not (.or (symSteps false 0 block ({} : Sy Γ)).go (symSteps false 0 block ({} : Sy Γ)).ret))) → valQ f a.wrong = false := by
      intro a ha hk; exact ask a ha f (hk ▸ both_true hr (is_true h3))
    refine ⟨hg.symm, mems hb.low (fun _ _ _ => rfl) fun p c => ?_, hb.len, fun _ => ?_⟩
    · show (once i block σ).mem p (i + c) = _
      rw [← hb.mem, ← h0.mem]
      by_cases hc : (p, c) ∈ cells (symSteps false 0 block ({} : Sy Γ)).mem
      · have := known ⟨_, _⟩ (by
          simp only [questions, List.append_assoc]
          exact List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _
            (List.mem_append_right _ (List.mem_map.mpr ⟨(p, c), hc, rfl⟩)))))) rfl
        exact no_differ this
      · rw [look_mem_new _ p c hc]; rfl
    · funext x
      show (once i block σ).var x = _
      rw [← hb.var, ← h0.var]
      by_cases hc : x ∈ vars (symSteps false 0 block ({} : Sy Γ)).var
      · have := known ⟨_, _⟩ (by
          simp only [questions, List.append_assoc]
          exact List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _ (List.mem_append_right _
            (List.mem_append_left _ (List.mem_map.mpr ⟨x, hc, rfl⟩)))))) rfl
        exact no_differ this
      · rw [look_var_new _ x hc]; rfl

end Blocks
