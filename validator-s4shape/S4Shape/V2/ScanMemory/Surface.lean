import S4Shape.V2.Program

-- @ref LLP 0002.003#118-s4-the-route — certify the scan's memory surface through cleanup, without normalizing the optimized function.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

/-- No direct byte stores, and every call belongs to an explicit whitelist. -/
def Surface (calls : List Name) : Stmt → Prop
  | .store .. | .storeLane .. => False
  | .call _ name _ _ => name ∈ calls
  | .seq a b => Surface calls a ∧ Surface calls b
  | .ite p _ y n => Surface calls p ∧ Surface calls y ∧ Surface calls n
  | .while p _ _ b => Surface calls p ∧ Surface calls b
  | _ => True

instance surfaceDecidable (calls : List Name) : (s : Stmt) → Decidable (Surface calls s)
  | .store .. | .storeLane .. => isFalse id
  | .call _ name _ _ => inferInstanceAs (Decidable (name ∈ calls))
  | .seq a b =>
    letI := surfaceDecidable calls a
    letI := surfaceDecidable calls b
    inferInstanceAs (Decidable (Surface calls a ∧ Surface calls b))
  | .ite p _ y n =>
    letI := surfaceDecidable calls p
    letI := surfaceDecidable calls y
    letI := surfaceDecidable calls n
    inferInstanceAs (Decidable (Surface calls p ∧ Surface calls y ∧ Surface calls n))
  | .while p _ _ b =>
    letI := surfaceDecidable calls p
    letI := surfaceDecidable calls b
    inferInstanceAs (Decidable (Surface calls p ∧ Surface calls b))
  | .skip | .assign _ _ | .guard _ _ _ | .fact _ | .invariant _
  | .checkAccess _ _ _ _ _ | .load _ _ _ _ _ | .loadLane _ _ _ _
  | .ret _ | .breakLoop | .continueLoop => isTrue trivial

variable {calls : List Name}

theorem map_surface (ex : Expr → Expr) (s : Stmt) (h : Surface calls s) :
    Surface calls (Rewrite.mapStmt id id ex s) := by
  induction s <;> simp_all [Surface,Rewrite.mapStmt]

theorem prune_surface (live : List Name) (s : Stmt) (h : Surface calls s) :
    Surface calls (Rewrite.prune live s) := by
  induction s <;> simp_all [Surface,Rewrite.prune]
  split <;> trivial

theorem gate_surface (path : Expr) (s : Stmt) (h : Surface calls s) :
    Surface calls (Rewrite.gateChecks path s) := by
  induction s generalizing path <;>
    simp_all [Surface,Rewrite.gateChecks,block,List.foldr]

theorem pure_prep_surface (s : Stmt) (env : Rewrite.Env)
    (run : Rewrite.purePrep locals s env = some (checks,out)) : Surface calls checks := by
  induction s generalizing env checks out with
  | seq a b iha ihb =>
    cases ha : Rewrite.purePrep locals a env with
    | none => simp [Rewrite.purePrep,ha] at run
    | some pair =>
      rcases pair with ⟨left,env₁⟩
      cases hb : Rewrite.purePrep locals b env₁ with
      | none => simp [Rewrite.purePrep,ha,hb] at run
      | some pair =>
        rcases pair with ⟨right,env₂⟩
        simp only [Rewrite.purePrep,ha,hb,Bind.bind,Option.bind,Pure.pure] at run
        cases run
        exact ⟨iha env ha,ihb env₁ hb⟩
  | ite p c y n ihp ihy ihn =>
    cases hp : Rewrite.purePrep locals p env with
    | none => simp [Rewrite.purePrep,hp] at run
    | some pair =>
      rcases pair with ⟨prep,env₁⟩
      cases hy : Rewrite.purePrep locals y env₁ with
      | none => simp [Rewrite.purePrep,hp,hy] at run
      | some pair =>
        rcases pair with ⟨yes,envY⟩
        cases hn : Rewrite.purePrep locals n env₁ with
        | none => simp [Rewrite.purePrep,hp,hy,hn] at run
        | some pair =>
          rcases pair with ⟨no,envN⟩
          simp only [Rewrite.purePrep,hp,hy,hn,Bind.bind,Option.bind,Pure.pure] at run
          cases run
          exact ⟨ihp env hp,ihy env₁ hy,ihn env₁ hn⟩
  | assign name expr =>
    simp only [Rewrite.purePrep] at run
    split at run
    · contradiction
    · cases run; trivial
  | skip | guard _ _ _ | fact _ | invariant _ =>
    all_goals cases run; trivial
  | _ => simp [Rewrite.purePrep] at run

theorem collapse_surface (s : Stmt) (h : Surface calls s) :
    Surface calls (Rewrite.collapse locals s) := by
  induction s with
  | seq a b iha ihb => exact ⟨iha h.1,ihb h.2⟩
  | ite p c y n ihp ihy ihn =>
    have branches := And.intro (ihy h.2.1) (ihn h.2.2)
    cases hp : Rewrite.purePrep locals p [] with
    | none => simpa only [Rewrite.collapse,hp,Surface] using And.intro (ihp h.1) branches
    | some pair =>
      rcases pair with ⟨checks,env⟩
      have gated := gate_surface (calls := calls) (.lit (.bool true)) checks (pure_prep_surface p [] hp)
      simp only [Rewrite.collapse,hp]
      split
      · exact ⟨ihp h.1,branches⟩
      · exact ⟨gated,branches⟩
  | «while» p c ann b ihp ihb =>
    cases hp : Rewrite.purePrep locals p [] with
    | none => simpa only [Rewrite.collapse,hp,Surface] using And.intro (ihp h.1) (ihb h.2)
    | some pair =>
      rcases pair with ⟨checks,env⟩
      have gated := gate_surface (calls := calls) (.lit (.bool true)) checks (pure_prep_surface p [] hp)
      simp only [Rewrite.collapse,hp]
      split
      · exact ⟨ihp h.1,ihb h.2⟩
      · exact ⟨gated,ihb h.2⟩
  | _ => exact h

theorem forward_surface (taken : List Name) (s : Stmt) (env : Rewrite.Env)
    (h : Surface calls s) : Surface calls (Rewrite.forwardIR taken s env).1 := by
  induction s generalizing env with
  | seq a b iha ihb =>
    cases ha : Rewrite.forwardIR taken a env with
    | mk left env₁ =>
      cases hb : Rewrite.forwardIR taken b env₁ with
      | mk right env₂ =>
        simpa only [Rewrite.forwardIR,ha,hb,Surface] using
          And.intro (by simpa only [ha] using iha env h.1)
            (by simpa only [hb] using ihb env₁ h.2)
  | ite p c y n ihp ihy ihn =>
    cases hp : Rewrite.forwardIR taken p env with
    | mk prep env₁ =>
      cases hy : Rewrite.forwardIR taken y env₁ with
      | mk yes envY =>
        cases hn : Rewrite.forwardIR taken n env₁ with
        | mk no envN =>
          simpa only [Rewrite.forwardIR,hp,hy,hn,Surface] using
            And.intro (by simpa only [hp] using ihp env h.1)
              (And.intro (by simpa only [hy] using ihy env₁ h.2.1)
                (by simpa only [hn] using ihn env₁ h.2.2))
  | «while» p c ann b ihp ihb =>
    cases hp : Rewrite.forwardIR taken p [] with
    | mk prep env₁ =>
      cases hb : Rewrite.forwardIR taken b env₁ with
      | mk body env₂ =>
        simpa only [Rewrite.forwardIR,hp,hb,Surface] using
          And.intro (by simpa only [hp] using ihp [] h.1)
            (by simpa only [hb] using ihb env₁ h.2)
  | assign _ _ | load _ _ _ _ _ | call _ _ _ _ =>
    all_goals simp only [Rewrite.forwardIR,Surface] at h ⊢
    all_goals exact h
  | _ => exact map_surface _ _ h

private theorem fold_prune_surface (xs : List Nat) (params : List Name) (s : Stmt)
    (h : Surface calls s) :
    Surface calls (xs.foldl (fun s _ => Rewrite.prune (Rewrite.reads s ++ params) s) s) := by
  induction xs generalizing s with
  | nil => exact h
  | cons _ xs ih => exact ih _ (prune_surface _ _ h)

theorem compact_surface (fn : Function) (h : Surface calls fn.body) :
    Surface calls (Rewrite.compact fn).body := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  exact fold_prune_surface _ _ _ h

theorem scan_locals_surface (fn : Function) (h : Surface calls fn.body) :
    Surface calls (Rewrite.scanLocals fn).body := by
  unfold Rewrite.scanLocals
  dsimp only [Id.run,Pure.pure]
  apply compact_surface
  apply forward_surface
  apply compact_surface
  apply collapse_surface
  apply forward_surface
  apply prune_surface
  exact map_surface _ _ h

def scanCallees : List Name :=
  ["at","vendor_end","ident_end","number_overflows","template_end","punct","emit"]

theorem frozen_surface : Surface scanCallees LaserFragment.fn_934.body := by decide +kernel

/-- Both cleanup passes retain the no-store/callee whitelist certificate. -/
theorem scan_surface : Surface scanCallees shapeScan.body :=
  scan_locals_surface _ (scan_locals_surface _ frozen_surface)

#print axioms scan_surface
end S4Shape.V2.ScanMemory
