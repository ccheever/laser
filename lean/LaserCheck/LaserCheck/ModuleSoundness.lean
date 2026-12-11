-- Laser v2 Edge-2 End-to-End Module Big-Step Soundness (`checkModuleMask_bigstep_sound`, `LLP 0019.000 §1.1`).
-- Zero `sorry`, zero `native_decide`, zero `@[extern]`/`@[implemented_by]`, standard 3 Lean axioms!
--
-- @ref LLP 0019.000#11-step-50--oracle-indexed-big-step-soundness-over-checkir--co-evolved-checkerproducer — ModuleSoundness.lean

import LaserCheck.StmtSoundness

namespace LaserCheck

-- ---------------------------------------------------------------------------
-- 1. Module / Function Mask Structural Lemmas
-- ---------------------------------------------------------------------------

theorem checkFnMask_approved_subset (callees : List (FnIr × List Nat)) (fn : FnIr)
    (wOpt : Option FnWitness) :
    ∀ s ∈ (checkFnMask callees fn wOpt).approvedSites, s ∈ collectStmtsSites fn.body := by
  intro s hs
  unfold checkFnMask at hs
  by_cases hG : (!((collectCalleeIds fn.body).all (fun cid => (callees.map (fun (cf, _) => cf.id)).contains cid) &&
      !(callees.map (fun (cf, _) => cf.id)).contains fn.id &&
      listNoDup (fn.params.map Prod.fst))) = true
  · simp only [hG, ↓reduceIte] at hs; cases hs
  · simp only [hG] at hs
    cases wOpt with
    | none => cases hs
    | some w =>
        dsimp only at hs
        by_cases hC : (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).cutsOk = true
        · simp only [hC, ↓reduceIte] at hs
          exact checkStmts_sites_subset callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0 s hs
        · simp only [hC] at hs; cases hs

theorem checkModuleMaskAux_approved_subset (certified : List (FnIr × List Nat)) (w : ModWitness)
    (fns : List FnIr) :
    ∀ s ∈ ((checkModuleMaskAux certified w fns).map FnMask.approvedSites).flatten,
      s ∈ (fns.map (fun f => collectStmtsSites f.body)).flatten := by
  induction fns generalizing certified with
  | nil => intro _ h; cases h
  | cons fn rest ih =>
      intro s hs
      simp only [checkModuleMaskAux, List.map_cons, List.flatten_cons, List.mem_append] at hs ⊢
      rcases hs with h1 | h2
      · exact Or.inl (checkFnMask_approved_subset certified fn _ s h1)
      · exact Or.inr (ih _ s h2)

theorem listNoDup_find?_unique {fns : List FnIr} {fn : FnIr}
    (hND : listNoDup (fns.map FnIr.id) = true) (hMem : fn ∈ fns) :
    fns.find? (fun f => f.id == fn.id) = some fn := by
  induction fns with
  | nil => cases hMem
  | cons hd tl ih =>
      simp only [List.map_cons, listNoDup, Bool.and_eq_true, Bool.not_eq_true'] at hND
      rcases hND with ⟨hNotIn, hNDTl⟩
      simp only [List.mem_cons] at hMem
      rcases hMem with rfl | hInTl
      · simp [List.find?]
      · have hNe : (hd.id == fn.id) = false := by
          cases hEq : (hd.id == fn.id)
          · rfl
          · have hId : hd.id = fn.id := beq_iff_eq.mp hEq
            have hIn : hd.id ∈ tl.map FnIr.id := List.mem_map.mpr ⟨fn, hInTl, hId.symm⟩
            have hC : (tl.map FnIr.id).contains hd.id = true := List.contains_iff_mem.mpr hIn
            rw [hC] at hNotIn; exact absurd hNotIn (by decide)
        simp only [List.find?, hNe]
        exact ih hNDTl hInTl

theorem checkFnMask_cutpointsOk_sound
    {allFns : List FnIr} {callees : List (FnIr × List Nat)} {approvedModSites : List SiteId}
    {fn : FnIr} {wOpt : Option FnWitness}
    (hCallees : CalleeSound allFns approvedModSites callees)
    (hCalleeWf : ∀ cf ce, (cf, ce) ∈ callees →
      paramsNoDup cf.params = true ∧
      (∀ lv ml, (lv, ml) ∈ cf.lenParams → (lv, .u32) ∈ cf.params))
    (hNDSites : listNoDup (collectStmtsSites fn.body) = true)
    (hBoundFn : SitesBound (collectStmtsSites fn.body) approvedModSites (checkFnMask callees fn wOpt).approvedSites)
    (hCutOk : (checkFnMask callees fn wOpt).cutpointsOk = true) :
    ∀ (fuel : Nat) (o : Oracle) (ρ : Env),
      hypsHold ρ (fnEntryHyps fn) →
      match evalStmts allFns fuel o ρ fn.body with
      | .trap (some sid) _ => sid ∉ approvedModSites
      | .ret rv _ ρ' =>
          (fn.retTy.isSome = true → rv = none → (checkFnMask callees fn wOpt).certifiedEns = []) ∧
          (∀ ei ∈ (checkFnMask callees fn wOpt).certifiedEns,
            ensuresHolds fn ei rv ρ' ∧
            (∀ g, fn.ensures[ei]? = some g →
              ∀ p ∈ g.terms, p.2 = 0 ∨ fn.resultVar = some p.1 ∨ ρ' p.1 = ρ p.1))
      | .next _ _ => fn.retTy.isSome = true → (checkFnMask callees fn wOpt).certifiedEns = []
      | _ => True := by
  unfold checkFnMask at hBoundFn hCutOk ⊢
  by_cases hGuardBad : (!((collectCalleeIds fn.body).all (fun cid => (callees.map (fun (cf, _) => cf.id)).contains cid) &&
      !(callees.map (fun (cf, _) => cf.id)).contains fn.id &&
      listNoDup (fn.params.map Prod.fst))) = true
  · simp only [hGuardBad, ↓reduceIte] at hCutOk
    cases hCutOk
  · simp only [hGuardBad] at hBoundFn hCutOk ⊢
    have hAllAcy : (collectCalleeIds fn.body).all (fun cid => (callees.map (fun (cf, _) => cf.id)).contains cid) = true := by
      cases h1 : (collectCalleeIds fn.body).all (fun cid => (callees.map (fun (cf, _) => cf.id)).contains cid)
      · rw [h1] at hGuardBad; simp at hGuardBad
      · rfl
    have hAcy : ∀ cid ∈ collectCalleeIds fn.body, cid ∈ callees.map (fun (cf, _) => cf.id) := by
      intro cid hCid
      exact List.contains_iff_mem.mp (List.all_eq_true.mp hAllAcy cid hCid)
    cases wOpt with
    | none => cases hCutOk
    | some w =>
        dsimp only at hBoundFn hCutOk ⊢
        by_cases hResCuts : (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).cutsOk = true
        · simp only [hResCuts, ↓reduceIte] at hBoundFn hCutOk ⊢
          intro fuel o ρ hEntry
          have hSafe := checkStmts_eval_sound allFns callees approvedModSites fn w hCallees hCalleeWf
            fuel o ρ none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0
            hEntry hNDSites hAcy hResCuts hBoundFn
          cases hOut : evalStmts allFns fuel o ρ fn.body with
          | trap sOpt tk =>
              rw [hOut] at hSafe
              cases sOpt with
              | none => trivial
              | some sid => exact hSafe
          | brk _ _ | cont _ _ => trivial
          | next o' ρ' =>
              rw [hOut] at hSafe
              intro hRtSome
              have hUnrFalse : hypsUnreachable (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).postHyps = false := by
                cases hU : hypsUnreachable (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).postHyps
                · rfl
                · exact absurd (hypsUnreachable_false hSafe hU) id
              simp only [hRtSome, hUnrFalse, Bool.not_false, Bool.and_self, ↓reduceIte, Bool.false_eq_true]
          | ret rv o' ρ' =>
              rw [hOut] at hSafe
              rcases hSafe with ⟨hNoneNil, hEnsRes⟩
              by_cases hFallSkip : (fn.retTy.isSome && !hypsUnreachable (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).postHyps) = true
              · simp only [hFallSkip, ↓reduceIte]
                exact ⟨fun _ _ => rfl, fun _ h => by cases h⟩
              · have hFallF : (fn.retTy.isSome && !hypsUnreachable (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).postHyps) = false := by
                  cases h : (fn.retTy.isSome && !hypsUnreachable (checkStmts callees fn w none none none (fnEntryHyps fn) fn.body (List.range fn.ensures.length) 0).postHyps)
                  · rfl
                  · exact absurd h hFallSkip
                simp only [hFallF, Bool.false_eq_true, ↓reduceIte]
                constructor
                · intro hRtSome hRvNone
                  have hNil := hNoneNil hRtSome hRvNone
                  simp [hNil]
                · intro ei hEi
                  simp only [List.mem_filter] at hEi
                  rcases hEi with ⟨hEiIn, hEiFilt⟩
                  refine ⟨hEnsRes ei hEiIn, ?_⟩
                  intro g hG p hp
                  simp only [hG, List.all_eq_true, Bool.or_eq_true, beq_iff_eq, Bool.not_eq_true'] at hEiFilt
                  have hP := hEiFilt p hp
                  rcases hP with (hZ | hRv) | hNotW
                  · exact Or.inl hZ
                  · exact Or.inr (Or.inl hRv)
                  · right; right
                    have hNotInW : p.1 ∉ stmtsWrites fn.body := by
                      intro hm
                      have hC : (stmtsWrites fn.body).contains p.1 = true := List.contains_iff_mem.mpr hm
                      rw [hC] at hNotW; exact absurd hNotW (by decide)
                    have hPres := evalStmts_preserves_not_written allFns fuel o ρ fn.body p.1 hNotInW
                    rw [hOut] at hPres
                    exact hPres
        · simp only [hResCuts] at hCutOk
          cases hCutOk

-- ---------------------------------------------------------------------------
-- 2. Module-Level Induction Over `checkModuleMaskAux`
-- ---------------------------------------------------------------------------

theorem checkModuleMaskAux_sound
    (allFns : List FnIr) (w : ModWitness) (approvedModSites : List SiteId) :
    ∀ (fns : List FnIr) (certified : List (FnIr × List Nat)),
      CalleeSound allFns approvedModSites certified →
      (∀ cf ce, (cf, ce) ∈ certified →
        paramsNoDup cf.params = true ∧
        (∀ lv ml, (lv, ml) ∈ cf.lenParams → (lv, .u32) ∈ cf.params)) →
      listNoDup ((fns.map (fun f => collectStmtsSites f.body)).flatten) = true →
      (∀ f ∈ fns, allFns.find? (fun g => g.id == f.id) = some f) →
      (∀ f ∈ fns, paramsNoDup f.params = true ∧
        (∀ lv ml, (lv, ml) ∈ f.lenParams → (lv, .u32) ∈ f.params)) →
      SitesBound ((fns.map (fun f => collectStmtsSites f.body)).flatten)
        approvedModSites
        (((checkModuleMaskAux certified w fns).map FnMask.approvedSites).flatten) →
      ∀ (fn : FnIr) (fm : FnMask),
        (fn, fm) ∈ fns.zip (checkModuleMaskAux certified w fns) →
        fm.cutpointsOk = true →
        ∀ (fuel : Nat) (o : Oracle) (ρ : Env),
          hypsHold ρ (fnEntryHyps fn) →
          match evalStmts allFns fuel o ρ fn.body with
          | .trap (some sid) _ => sid ∉ approvedModSites
          | .ret rv _ ρ' =>
              (fn.retTy.isSome = true → rv = none → fm.certifiedEns = []) ∧
              (∀ ei ∈ fm.certifiedEns, ensuresHolds fn ei rv ρ')
          | .next _ _ => fn.retTy.isSome = true → fm.certifiedEns = []
          | _ => True := by
  intro fns
  induction fns with
  | nil =>
      intro _ _ _ _ _ _ _ _ _ hMem; cases hMem
  | cons fn rest ih =>
      intro certified hCertSound hCertWf hNDFns hFindAll hWfAll hBoundAll
      simp only [List.map_cons, List.flatten_cons] at hNDFns hBoundAll
      have ⟨hNDFn, hNDRest, hDisjFnRest⟩ := listNoDup_append hNDFns
      let wOpt := w.fnWitnesses.find? (fun fw => fw.fnId == fn.id)
      let fm := checkFnMask certified fn wOpt
      let certified' := if fm.cutpointsOk then certified ++ [(fn, fm.certifiedEns)] else certified
      have hBoundFn : SitesBound (collectStmtsSites fn.body) approvedModSites fm.approvedSites := by
        intro s hs hInMod
        have hInAll : s ∈ fm.approvedSites ++ ((checkModuleMaskAux certified' w rest).map FnMask.approvedSites).flatten :=
          hBoundAll s (List.mem_append_left _ hs) hInMod
        rcases List.mem_append.mp hInAll with h1 | h2
        · exact h1
        · exact absurd (checkModuleMaskAux_approved_subset certified' w rest s h2) (hDisjFnRest s hs)
      have hBoundRest : SitesBound ((rest.map (fun f => collectStmtsSites f.body)).flatten)
          approvedModSites (((checkModuleMaskAux certified' w rest).map FnMask.approvedSites).flatten) := by
        intro s hs hInMod
        have hInAll : s ∈ fm.approvedSites ++ ((checkModuleMaskAux certified' w rest).map FnMask.approvedSites).flatten :=
          hBoundAll s (List.mem_append_right _ hs) hInMod
        rcases List.mem_append.mp hInAll with h1 | h2
        · exact absurd hs (hDisjFnRest s (checkFnMask_approved_subset certified fn wOpt s h1))
        · exact h2
      have hCertSound' : CalleeSound allFns approvedModSites certified' := by
        dsimp only [certified']
        by_cases hOk : fm.cutpointsOk = true
        · simp only [hOk, ↓reduceIte]
          intro cf ce hMem
          rcases List.mem_append.mp hMem with hOld | hNew
          · exact hCertSound cf ce hOld
          · simp only [List.mem_singleton, Prod.mk.injEq] at hNew
            rcases hNew with ⟨hEq1, hEq2⟩
            subst hEq1; subst hEq2
            exact ⟨hFindAll cf (List.mem_cons_self ..),
              checkFnMask_cutpointsOk_sound hCertSound hCertWf hNDFn hBoundFn hOk⟩
        · simp only [hOk]; exact hCertSound
      have hCertWf' : ∀ cf ce, (cf, ce) ∈ certified' →
          paramsNoDup cf.params = true ∧
          (∀ lv ml, (lv, ml) ∈ cf.lenParams → (lv, .u32) ∈ cf.params) := by
        dsimp only [certified']
        by_cases hOk : fm.cutpointsOk = true
        · simp only [hOk, ↓reduceIte]
          intro cf ce hMem
          rcases List.mem_append.mp hMem with hOld | hNew
          · exact hCertWf cf ce hOld
          · simp only [List.mem_singleton, Prod.mk.injEq] at hNew
            rcases hNew with ⟨hEq1, hEq2⟩
            subst hEq1; subst hEq2
            exact hWfAll cf (List.mem_cons_self ..)
        · simp only [hOk]; exact hCertWf
      intro targetFn targetFm hZipMem hTargetOk
      simp only [checkModuleMaskAux, List.zip_cons_cons, List.mem_cons] at hZipMem
      rcases hZipMem with hHead | hTail
      · rcases Prod.mk.inj hHead with ⟨rfl, rfl⟩
        intro fuel o ρ hEntry
        have hRes := checkFnMask_cutpointsOk_sound (allFns := allFns) hCertSound hCertWf hNDFn hBoundFn hTargetOk
          fuel o ρ hEntry
        cases hOut : evalStmts allFns fuel o ρ targetFn.body with
        | trap sOpt tk =>
            rw [hOut] at hRes; cases sOpt with
            | none => trivial
            | some sid => exact hRes
        | next _ _ => rw [hOut] at hRes; exact hRes
        | ret rv _ ρ' =>
            rw [hOut] at hRes
            exact ⟨hRes.1, fun ei hEi => (hRes.2 ei hEi).1⟩
        | brk _ _ | cont _ _ => trivial
      · exact ih certified' hCertSound' hCertWf' hNDRest
          (fun f hf => hFindAll f (List.mem_cons_of_mem _ hf))
          (fun f hf => hWfAll f (List.mem_cons_of_mem _ hf))
          hBoundRest targetFn targetFm hTail hTargetOk

-- ---------------------------------------------------------------------------
-- 3. Top-Level End-to-End Big-Step Soundness Theorems (`LLP 0019.000 §1.1`)
-- ---------------------------------------------------------------------------

/-- **End-to-End Big-Step Soundness of `checkModuleMask` (`LLP 0019.000 §1.1`)**:
    For ANY module `mod`, witness `w`, function `fn` in `mod` whose mask `fm` has
    `fm.cutpointsOk = true`, ANY oracle `o : Oracle` (covering every arbitrary runtime
    value returned by opaque slice/memory loads, floats, opaque branches, or havocked
    variables), ANY finite fuel bound `fuel : Nat`, and ANY entry environment `ρ` satisfying
    `fn`'s parameter types, `lenParams`, and declared `requires:` (`hypsHold ρ (fnEntryHyps fn)`):
    1. Evaluating `fn.body` under `evalStmts mod.functions fuel o ρ fn.body` can NEVER trap
       at ANY `SiteId` approved anywhere in `allApprovedSites (checkModuleMask mod w)`
       (including inside arbitrary transitively called certified callees!).
    2. If `fn.body` returns `(rv, ρ')`, every postcondition index `ei ∈ fm.certifiedEns`
       genuinely holds on `(rv, ρ')`.
    3. Zero `sorry`, zero `native_decide`, zero custom axioms (`[propext, Classical.choice, Quot.sound]`). -/
theorem checkModuleMask_bigstep_sound
    (mod : ModIr) (w : ModWitness)
    (fn : FnIr) (fm : FnMask)
    (hPair : (fn, fm) ∈ mod.functions.zip (checkModuleMask mod w).fnMasks)
    (hCutOk : fm.cutpointsOk = true)
    (fuel : Nat) (o : Oracle) (ρ : Env)
    (hEntry : hypsHold ρ (fnEntryHyps fn)) :
    match evalStmts mod.functions fuel o ρ fn.body with
    | .trap (some sid) _ => sid ∉ allApprovedSites (checkModuleMask mod w)
    | .ret rv _ ρ' =>
        (fn.retTy.isSome = true → rv = none → fm.certifiedEns = []) ∧
        (∀ ei ∈ fm.certifiedEns, ensuresHolds fn ei rv ρ')
    | .next _ _ => fn.retTy.isSome = true → fm.certifiedEns = []
    | _ => True := by
  unfold allApprovedSites
  unfold checkModuleMask at hPair ⊢
  by_cases hWf : modWellFormed mod = true
  · have hNotWf : (!modWellFormed mod) = false := by simp [hWf]
    simp only [hNotWf, Bool.false_eq_true, ↓reduceIte] at hPair ⊢
    unfold modWellFormed at hWf
    simp only [Bool.and_eq_true] at hWf
    rcases hWf with ⟨⟨hNDSites, hNDIds⟩, hAllFnsWf⟩
    have hFindAll : ∀ f ∈ mod.functions, mod.functions.find? (fun g => g.id == f.id) = some f :=
      fun f hf => listNoDup_find?_unique hNDIds hf
    have hWfAll : ∀ f ∈ mod.functions, paramsNoDup f.params = true ∧
        (∀ lv ml, (lv, ml) ∈ f.lenParams → (lv, .u32) ∈ f.params) := by
      intro f hf
      have hF := List.all_eq_true.mp hAllFnsWf f hf
      simp only [Bool.and_eq_true] at hF
      refine ⟨hF.1, fun lv ml hLp => ?_⟩
      have hC := List.all_eq_true.mp hF.2 (lv, ml) hLp
      have hElem : List.elem (lv, ScalarTy.u32) f.params = true := by
        simpa only [List.contains] using hC
      clear hF hLp hC hAllFnsWf hNDSites hNDIds hFindAll hPair hCutOk hEntry
      generalize f.params = ps at hElem ⊢
      induction ps with
      | nil => simp [List.elem] at hElem
      | cons hd tl ihp =>
          rcases hd with ⟨vx, tx⟩
          simp only [List.elem] at hElem
          cases hEq : ((lv, ScalarTy.u32) == (vx, tx)) with
          | true =>
              simp only [BEq.beq, Bool.and_eq_true] at hEq
              have hv : lv = vx := Nat.eq_of_beq_eq_true hEq.1
              have ht : ScalarTy.u32 = tx := by
                cases tx <;> first | rfl | exact absurd hEq.2 (by decide)
              subst hv; subst ht; exact List.mem_cons_self ..
          | false =>
              rw [hEq] at hElem
              exact List.mem_cons_of_mem _ (ihp hElem)
    have hBoundAll : SitesBound ((mod.functions.map (fun f => collectStmtsSites f.body)).flatten)
        (((checkModuleMaskAux [] w mod.functions).map FnMask.approvedSites).flatten)
        (((checkModuleMaskAux [] w mod.functions).map FnMask.approvedSites).flatten) :=
      fun _ _ hm => hm
    exact checkModuleMaskAux_sound mod.functions w
      (((checkModuleMaskAux [] w mod.functions).map FnMask.approvedSites).flatten)
      mod.functions []
      (fun _ _ h => by cases h)
      (fun _ _ h => by cases h)
      hNDSites hFindAll hWfAll hBoundAll
      fn fm hPair hCutOk fuel o ρ hEntry
  · have hNotWf : (!modWellFormed mod) = true := by
      cases h : modWellFormed mod
      · rfl
      · exact absurd h hWf
    simp only [hNotWf, ↓reduceIte] at hPair
    have hInMap : fm ∈ mod.functions.map (fun fn =>
        ({ fnId := fn.id, cutpointsOk := false, approvedSites := [], certifiedEns := [] } : FnMask)) :=
      (List.of_mem_zip hPair).2
    rcases List.mem_map.mp hInMap with ⟨_, _, hFmEq⟩
    rw [← hFmEq] at hCutOk
    cases hCutOk

/-- Fail-closed companion theorem: if `modWellFormed mod = false`, `checkModuleMask` approves
    ZERO sites across the entire module (`allApprovedSites = []`). -/
theorem checkModuleMask_fail_closed (mod : ModIr) (w : ModWitness)
    (hBad : modWellFormed mod = false) :
    allApprovedSites (checkModuleMask mod w) = [] := by
  simp only [allApprovedSites, checkModuleMask, hBad, Bool.not_false, ↓reduceIte]
  induction mod.functions with
  | nil => rfl
  | cons _ tl _ => simp

end LaserCheck
