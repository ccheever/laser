-- Laser v2 Edge-2 Mechanized Farkas + Chvátal-Gomory Integer Division Checker & Soundness Proof.
-- Pure Lean 4.36.0 core: 0 `sorry`, 0 custom axioms, fully kernel-reducible (`by decide` ready!).
--
-- @ref LLP 0018.000#13-step-42--narrow-mechanized-lean-4-vertical-slice--provenance-producer-leanlasercheck — FarkasCG soundness

import LaserCheck.Syntax

namespace LaserCheck

abbrev Env := VarId → Int

/-- Evaluate the linear left-hand side `∑ (c_i * ρ(v_i))`. -/
def evalTerms (ρ : Env) : List (VarId × Int) → Int
  | [] => 0
  | (v, c) :: rest => c * ρ v + evalTerms ρ rest

def LinIneq.holds (ρ : Env) (ineq : LinIneq) : Prop :=
  evalTerms ρ ineq.terms ≤ ineq.rhs

/-- Lookup coefficient for variable `v` in an association list (summing any duplicates). -/
def coeffOf (v : VarId) : List (VarId × Int) → Int
  | [] => 0
  | (u, c) :: rest => (if u == v then c else 0) + coeffOf v rest

/-- Add `k * c` to variable `v` in a canonical coefficient list. -/
def addTerm (v : VarId) (delta : Int) : List (VarId × Int) → List (VarId × Int)
  | [] => if delta == 0 then [] else [(v, delta)]
  | (u, c) :: rest =>
      if u == v then
        let nc := c + delta
        if nc == 0 then rest else (u, nc) :: rest
      else
        (u, c) :: addTerm v delta rest

def addScaledTerms (m : Int) : List (VarId × Int) → List (VarId × Int) → List (VarId × Int)
  | [], acc => acc
  | (v, c) :: rest, acc => addScaledTerms m rest (addTerm v (m * c) acc)

/-- Accumulate `∑ (m_i * h_i)` over `hyps`. Returns `none` if any index is out of bounds or mult = 0. -/
def combineHyps (hyps : List LinIneq) : List (Nat × Nat) → List (VarId × Int) → Int → Option (List (VarId × Int) × Int)
  | [], acc, rhs => some (acc, rhs)
  | (idx, m) :: rest, acc, rhs =>
      if m == 0 then none
      else match hyps[idx]? with
        | none => none
        | some h =>
            let mi : Int := Int.ofNat m
            combineHyps hyps rest (addScaledTerms mi h.terms acc) (rhs + mi * h.rhs)

/-- Check that every variable occurring in `a` or `b` satisfies `coeffOf v a == div * coeffOf v b`. -/
def checkScaledEq (div : Int) (a b : List (VarId × Int)) : Bool :=
  a.all (fun (v, _) => coeffOf v a == div * coeffOf v b) &&
  b.all (fun (v, _) => coeffOf v a == div * coeffOf v b)

/-- Executable Chvátal-Gomory + Farkas single-step checker (`div ≥ 1`). -/
def checkFarkasCG (hyps : List LinIneq) (goal : LinIneq) (mults : List (Nat × Nat)) (div : Nat) : Bool :=
  if div == 0 then false
  else
    match combineHyps hyps mults [] 0 with
    | none => false
    | some (acc, rhsSum) =>
        let d : Int := Int.ofNat div
        checkScaledEq d acc goal.terms && decide (Int.ediv rhsSum d ≤ goal.rhs)

/-- Compositional, structural-recursive certificate checker (`FarkasCG`, `Have` chained CG cuts,
    `Contradiction`, and `trivial` `0 ≤ c` when `c ≥ 0`). -/
def checkCert (hyps : List LinIneq) (goal : LinIneq) : ProofCert → Bool
  | .farkasCG mults div => checkFarkasCG hyps goal mults div
  | .haveCut lem pf rest =>
      checkCert hyps lem pf && checkCert (hyps ++ [lem]) goal rest
  | .contradiction pf =>
      checkCert hyps { terms := [], rhs := -1 } pf
  | .trivial =>
      goal.terms.all (fun (_, c) => c == 0) && decide (0 ≤ goal.rhs)

-- =========================================================================
-- Machine-Checked Soundness Theorems (0 `sorry`, standard Lean axioms only)
-- =========================================================================

theorem evalTerms_addTerm (ρ : Env) (v : VarId) (delta : Int) (ts : List (VarId × Int)) :
    evalTerms ρ (addTerm v delta ts) = evalTerms ρ ts + delta * ρ v := by
  induction ts with
  | nil =>
      simp only [addTerm, evalTerms]
      split
      · rename_i h
        have hd : delta = 0 := beq_iff_eq.mp h
        subst hd
        simp [evalTerms]
      · simp [evalTerms]
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [addTerm, evalTerms]
      split
      · rename_i heq
        have huv : u = v := beq_iff_eq.mp heq
        subst huv
        split
        · rename_i hzero
          have hcz : c + delta = 0 := beq_iff_eq.mp hzero
          have h1 : (c + delta) * ρ u = 0 := by rw [hcz]; simp
          have h2 : c * ρ u + delta * ρ u = 0 := by
            rw [← Int.add_mul]; exact h1
          omega
        · simp only [evalTerms]
          have hdist : (c + delta) * ρ u = c * ρ u + delta * ρ u := Int.add_mul c delta (ρ u)
          omega
      · simp only [evalTerms, ih]
        omega

theorem evalTerms_addScaledTerms (ρ : Env) (m : Int) (ts acc : List (VarId × Int)) :
    evalTerms ρ (addScaledTerms m ts acc) = evalTerms ρ acc + m * evalTerms ρ ts := by
  induction ts generalizing acc with
  | nil =>
      simp [addScaledTerms, evalTerms]
  | cons hd tl ih =>
      rcases hd with ⟨v, c⟩
      simp only [addScaledTerms, evalTerms]
      rw [ih, evalTerms_addTerm]
      have hmul : m * (c * ρ v + evalTerms ρ tl) = m * c * ρ v + m * evalTerms ρ tl := by
        rw [Int.mul_add, Int.mul_assoc]
      omega

private theorem all_holds_getElem? (ρ : Env) (hyps : List LinIneq)
    (hAll : ∀ h ∈ hyps, h.holds ρ) (idx : Nat) (h : LinIneq) (hget : hyps[idx]? = some h) :
    h.holds ρ := by
  exact hAll h (List.mem_of_getElem? hget)

theorem combineHyps_sound (ρ : Env) (hyps : List LinIneq) (hAll : ∀ h ∈ hyps, h.holds ρ)
    (mults : List (Nat × Nat)) (acc : List (VarId × Int)) (rhs : Int)
    (hBase : evalTerms ρ acc ≤ rhs)
    (resTerms : List (VarId × Int)) (resRhs : Int)
    (hComb : combineHyps hyps mults acc rhs = some (resTerms, resRhs)) :
    evalTerms ρ resTerms ≤ resRhs := by
  induction mults generalizing acc rhs with
  | nil =>
      simp only [combineHyps, Option.some.injEq, Prod.mk.injEq] at hComb
      rcases hComb with ⟨rfl, rfl⟩
      exact hBase
  | cons hd tl ih =>
      rcases hd with ⟨idx, m⟩
      simp only [combineHyps] at hComb
      split at hComb
      · contradiction
      · cases hget : hyps[idx]? with
        | none =>
            rw [hget] at hComb
            contradiction
        | some h =>
            rw [hget] at hComb
            have hh : evalTerms ρ h.terms ≤ h.rhs := all_holds_getElem? ρ hyps hAll idx h hget
            have hmNonneg : (0 : Int) ≤ Int.ofNat m := Int.natCast_nonneg m
            have hscaled : Int.ofNat m * evalTerms ρ h.terms ≤ Int.ofNat m * h.rhs :=
              Int.mul_le_mul_of_nonneg_left hh hmNonneg
            have hNext : evalTerms ρ (addScaledTerms (Int.ofNat m) h.terms acc) ≤ rhs + Int.ofNat m * h.rhs := by
              rw [evalTerms_addScaledTerms]
              omega
            exact ih _ _ hNext hComb

/-- Key algebraic identity: if `∀ v, coeffOf v a = d * coeffOf v b`, then `evalTerms ρ a = d * evalTerms ρ b`. -/
private def eraseVar (v : VarId) : List (VarId × Int) → List (VarId × Int)
  | [] => []
  | (u, c) :: rest => if u == v then eraseVar v rest else (u, c) :: eraseVar v rest

private theorem eraseVar_length_le (v : VarId) (ts : List (VarId × Int)) :
    (eraseVar v ts).length ≤ ts.length := by
  induction ts with
  | nil => simp [eraseVar]
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [eraseVar]
      split
      · exact Nat.le_succ_of_le ih
      · exact Nat.succ_le_succ ih

private theorem eraseVar_length_lt (v : VarId) (c : Int) (tl : List (VarId × Int)) :
    (eraseVar v ((v, c) :: tl)).length < ((v, c) :: tl).length := by
  simp only [eraseVar, beq_self_eq_true, ↓reduceIte, List.length_cons]
  exact Nat.lt_succ_of_le (eraseVar_length_le v tl)

private theorem coeffOf_eraseVar_same (v : VarId) (ts : List (VarId × Int)) :
    coeffOf v (eraseVar v ts) = 0 := by
  induction ts with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [eraseVar]
      split
      · exact ih
      · rename_i hne
        have hfalse : (u == v) = false := by
          cases h : (u == v)
          · rfl
          · exact absurd h hne
        simp only [coeffOf, hfalse, ih]
        simp

private theorem coeffOf_eraseVar_other (v w : VarId) (hne : w ≠ v) (ts : List (VarId × Int)) :
    coeffOf w (eraseVar v ts) = coeffOf w ts := by
  induction ts with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [eraseVar]
      split
      · rename_i huv
        have hEq : u = v := beq_iff_eq.mp huv
        subst hEq
        have hwu : (u == w) = false := beq_false_of_ne (Ne.symm hne)
        simp only [coeffOf, hwu, ih]
        simp
      · simp only [coeffOf, ih]

private theorem evalTerms_split (ρ : Env) (v : VarId) (ts : List (VarId × Int)) :
    evalTerms ρ ts = coeffOf v ts * ρ v + evalTerms ρ (eraseVar v ts) := by
  induction ts with
  | nil => simp [evalTerms, coeffOf, eraseVar]
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      simp only [evalTerms, coeffOf, eraseVar]
      split
      · rename_i huv
        have hEq : u = v := beq_iff_eq.mp huv
        subst hEq
        rw [ih]
        have hdist : (c + coeffOf u tl) * ρ u = c * ρ u + coeffOf u tl * ρ u :=
          Int.add_mul c (coeffOf u tl) (ρ u)
        omega
      · simp only [evalTerms, ih, Int.zero_add]
        omega

private theorem evalTerms_zero_of_all_coeff_zero (ρ : Env) (ts : List (VarId × Int))
    (hZero : ∀ v, coeffOf v ts = 0) :
    evalTerms ρ ts = 0 := by
  match ts with
  | [] => rfl
  | (v, c) :: tl =>
      have hlen : (eraseVar v ((v, c) :: tl)).length < ((v, c) :: tl).length :=
        eraseVar_length_lt v c tl
      have hsub : ∀ w, coeffOf w (eraseVar v ((v, c) :: tl)) = 0 := by
        intro w
        by_cases hw : w = v
        · subst hw; exact coeffOf_eraseVar_same w _
        · rw [coeffOf_eraseVar_other v w hw]; exact hZero w
      have ih := evalTerms_zero_of_all_coeff_zero ρ (eraseVar v ((v, c) :: tl)) hsub
      rw [evalTerms_split ρ v ((v, c) :: tl), hZero v, ih]
      omega
termination_by ts.length

private theorem evalTerms_scaled_eq_aux (ρ : Env) (d : Int) (a b : List (VarId × Int))
    (hEq : ∀ v, coeffOf v a = d * coeffOf v b) :
    evalTerms ρ a = d * evalTerms ρ b := by
  match a with
  | [] =>
      have hB : ∀ v, coeffOf v b = 0 ∨ d = 0 := by
        intro v
        have h := hEq v
        simp only [coeffOf] at h
        have h0 : d * coeffOf v b = 0 := h.symm
        rcases Int.mul_eq_zero.mp h0 with hd | hb
        · exact Or.inr hd
        · exact Or.inl hb
      by_cases hd : d = 0
      · subst hd; simp [evalTerms]
      · have hB0 : ∀ v, coeffOf v b = 0 := fun v => (hB v).resolve_right hd
        rw [evalTerms_zero_of_all_coeff_zero ρ b hB0]
        simp [evalTerms]
  | (v, c) :: tl =>
      have hlen : (eraseVar v ((v, c) :: tl)).length < ((v, c) :: tl).length :=
        eraseVar_length_lt v c tl
      have hsub : ∀ w, coeffOf w (eraseVar v ((v, c) :: tl)) = d * coeffOf w (eraseVar v b) := by
        intro w
        by_cases hw : w = v
        · subst hw
          rw [coeffOf_eraseVar_same, coeffOf_eraseVar_same]
          simp
        · rw [coeffOf_eraseVar_other v w hw, coeffOf_eraseVar_other v w hw]
          exact hEq w
      have ih := evalTerms_scaled_eq_aux ρ d (eraseVar v ((v, c) :: tl)) (eraseVar v b) hsub
      rw [evalTerms_split ρ v ((v, c) :: tl), evalTerms_split ρ v b, hEq v, ih]
      rw [Int.mul_add, Int.mul_assoc]
termination_by a.length

private theorem coeffOf_eq_zero_of_not_mem (v : VarId) (ts : List (VarId × Int))
    (hNot : ∀ p ∈ ts, p.1 ≠ v) : coeffOf v ts = 0 := by
  induction ts with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨u, c⟩
      have hne : u ≠ v := hNot (u, c) (List.Mem.head tl)
      have hbeq : (u == v) = false := beq_false_of_ne hne
      simp only [coeffOf, hbeq]
      have htl : coeffOf v tl = 0 := ih (fun p hp => hNot p (List.Mem.tail _ hp))
      simp [htl]

theorem checkScaledEq_sound (d : Int) (a b : List (VarId × Int))
    (hOk : checkScaledEq d a b = true) (v : VarId) :
    coeffOf v a = d * coeffOf v b := by
  simp only [checkScaledEq, Bool.and_eq_true, List.all_eq_true] at hOk
  rcases hOk with ⟨ha, hb⟩
  by_cases hMemA : ∃ c, (v, c) ∈ a
  · rcases hMemA with ⟨c, hmem⟩
    exact beq_iff_eq.mp (ha (v, c) hmem)
  · by_cases hMemB : ∃ c, (v, c) ∈ b
    · rcases hMemB with ⟨c, hmem⟩
      exact beq_iff_eq.mp (hb (v, c) hmem)
    · have hA0 : coeffOf v a = 0 := coeffOf_eq_zero_of_not_mem v a (fun ⟨u, c⟩ hm heq => by
        subst heq; exact hMemA ⟨c, hm⟩)
      have hB0 : coeffOf v b = 0 := coeffOf_eq_zero_of_not_mem v b (fun ⟨u, c⟩ hm heq => by
        subst heq; exact hMemB ⟨c, hm⟩)
      rw [hA0, hB0]
      simp

/-- Chvátal-Gomory integer division lemma: if `d > 0` and `d * x ≤ r`, then `x ≤ Int.ediv r d`! -/
theorem cg_div_sound (d x r : Int) (hd : 0 < d) (hle : d * x ≤ r) :
    x ≤ Int.ediv r d := by
  have h1 : Int.ediv (d * x) d ≤ Int.ediv r d := Int.ediv_le_ediv hd hle
  have h2 : Int.ediv (d * x) d = x := Int.mul_ediv_cancel_left x (Int.ne_of_gt hd)
  omega

/-- Main Farkas + Chvátal-Gomory single-step soundness theorem! -/
theorem checkFarkasCG_sound (ρ : Env) (hyps : List LinIneq) (goal : LinIneq)
    (mults : List (Nat × Nat)) (div : Nat)
    (hAll : ∀ h ∈ hyps, h.holds ρ)
    (hOk : checkFarkasCG hyps goal mults div = true) :
    goal.holds ρ := by
  simp only [checkFarkasCG] at hOk
  split at hOk
  · contradiction
  · rename_i hDivNe
    have hDivPos : (0 : Int) < Int.ofNat div := by
      have hne : div ≠ 0 := fun h => hDivNe (by simp [h])
      have hNat : 0 < div := Nat.pos_of_ne_zero hne
      exact Int.natCast_pos.mpr hNat
    cases hComb : combineHyps hyps mults [] 0 with
    | none =>
        rw [hComb] at hOk
        contradiction
    | some pair =>
        rcases pair with ⟨acc, rhsSum⟩
        rw [hComb] at hOk
        simp only [Bool.and_eq_true, decide_eq_true_eq] at hOk
        rcases hOk with ⟨hEq, hDivRhs⟩
        have hSumLe : evalTerms ρ acc ≤ rhsSum :=
          combineHyps_sound ρ hyps hAll mults [] 0 (by simp [evalTerms]) acc rhsSum hComb
        have hEvalEq : evalTerms ρ acc = Int.ofNat div * evalTerms ρ goal.terms :=
          evalTerms_scaled_eq_aux ρ (Int.ofNat div) acc goal.terms (checkScaledEq_sound _ _ _ hEq)
        rw [hEvalEq] at hSumLe
        have hCg : evalTerms ρ goal.terms ≤ Int.ediv rhsSum (Int.ofNat div) :=
          cg_div_sound (Int.ofNat div) (evalTerms ρ goal.terms) rhsSum hDivPos hSumLe
        exact Int.le_trans hCg hDivRhs

private theorem evalTerms_zero_of_all_c_zero (ρ : Env) (ts : List (VarId × Int))
    (hAll : ts.all (fun p => p.2 == 0) = true) : evalTerms ρ ts = 0 := by
  induction ts with
  | nil => rfl
  | cons hd tl ih =>
      rcases hd with ⟨v, c⟩
      simp only [List.all_cons, Bool.and_eq_true, beq_iff_eq] at hAll
      rcases hAll with ⟨hc, htl⟩
      subst hc
      simp only [evalTerms, ih htl]
      omega

/-- Main Compositional `ProofCert` Soundness Theorem (`FarkasCG` + `Have` + `Contradiction` + `trivial`)! -/
theorem checkCert_sound (ρ : Env) (hyps : List LinIneq) (goal : LinIneq) (cert : ProofCert)
    (hAll : ∀ h ∈ hyps, h.holds ρ)
    (hOk : checkCert hyps goal cert = true) :
    goal.holds ρ := by
  induction cert generalizing hyps goal with
  | farkasCG mults div =>
      exact checkFarkasCG_sound ρ hyps goal mults div hAll hOk
  | haveCut lem pf rest ihPf ihRest =>
      simp only [checkCert, Bool.and_eq_true] at hOk
      rcases hOk with ⟨h1, h2⟩
      have hLem : lem.holds ρ := ihPf hyps lem hAll h1
      have hAll' : ∀ h ∈ hyps ++ [lem], h.holds ρ := by
        intro h hm
        rcases List.mem_append.mp hm with hIn | hSingle
        · exact hAll h hIn
        · simp only [List.mem_singleton] at hSingle
          subst hSingle
          exact hLem
      exact ihRest (hyps ++ [lem]) goal hAll' h2
  | contradiction pf ihPf =>
      have hBot : LinIneq.holds ρ { terms := [], rhs := -1 } :=
        ihPf hyps { terms := [], rhs := -1 } hAll hOk
      simp only [LinIneq.holds, evalTerms] at hBot
      omega
  | trivial =>
      simp only [checkCert, Bool.and_eq_true, decide_eq_true_eq] at hOk
      rcases hOk with ⟨hZero, hRhs⟩
      simp only [LinIneq.holds, evalTerms_zero_of_all_c_zero ρ goal.terms hZero]
      exact hRhs

/-- Unified two's-complement wrap promotion theorem (`LLP 0018.000 §1.3`, Fork 4):
    whenever `ty.minVal ≤ z ≤ ty.maxVal`, `wrapTy ty z = z` (exact for BOTH unsigned and signed!). -/
theorem wrapTy_in_range (ty : ScalarTy) (z : Int)
    (hLo : ty.minVal ≤ z) (hHi : z ≤ ty.maxVal) :
    wrapTy ty z = z := by
  cases ty <;>
    simp only [wrapTy, ScalarTy.minVal, ScalarTy.maxVal, ScalarTy.modulus, ScalarTy.isSigned,
      Bool.false_eq_true, ↓reduceIte] at *
  · omega
  · omega
  · have hmod : 0 ≤ z % 4294967296 ∧ z % 4294967296 < 4294967296 :=
      ⟨Int.emod_nonneg z (by decide), Int.emod_lt_of_pos z (by decide)⟩
    have hdiv : 4294967296 * (z / 4294967296) + z % 4294967296 = z := Int.mul_ediv_add_emod z 4294967296
    have hq : z / 4294967296 = 0 ∨ z / 4294967296 = -1 := by omega
    rcases hq with h0 | hm1 <;> omega
  · omega
  · have hmod : 0 ≤ z % 18446744073709551616 ∧ z % 18446744073709551616 < 18446744073709551616 :=
      ⟨Int.emod_nonneg z (by decide), Int.emod_lt_of_pos z (by decide)⟩
    have hdiv : 18446744073709551616 * (z / 18446744073709551616) + z % 18446744073709551616 = z :=
      Int.mul_ediv_add_emod z 18446744073709551616
    have hq : z / 18446744073709551616 = 0 ∨ z / 18446744073709551616 = -1 := by omega
    rcases hq with h0 | hm1 <;> omega

end LaserCheck
