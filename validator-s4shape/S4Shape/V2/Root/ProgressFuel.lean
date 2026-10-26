import S4Shape.V2.Root.Progress

/-!
[inferred] Completed runs are fuel-independent, including access safety.
This lets the legacy three rows quantify over any returned variant witness
while the replay constructs just one protected witness.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — identify actual finite executions without equating step counts.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem completed_results_eq (p : Program) (c : Config) (n k : Nat)
    (r s : Result) (first : run p n c = r) (second : run p k c = s)
    (completeR : r.outcome ≠ .exhausted) (completeS : s.outcome ≠ .exhausted) : r = s := by
  by_cases bound : n ≤ k
  · have eq := fuel_monotone p n k c bound (first ▸ completeR)
    exact first.symm.trans (eq.symm.trans second)
  · have eq := fuel_monotone p k n c (by omega) (second ▸ completeS)
    exact first.symm.trans (eq.trans second)

theorem access_safe_mono (p : Program) (a : EntryInput) (n k : Nat) (c : Config)
    (bound : k ≤ n) (safe : AccessSafe p a n c) : AccessSafe p a k c := by
  induction n generalizing k c with
  | zero =>
    have : k = 0 := by omega
    subst k
    trivial
  | succ n ih =>
    cases k with
    | zero => trivial
    | succ k =>
      cases first : step p c with
      | next d =>
        simp only [AccessSafe,first] at safe ⊢
        exact ⟨safe.1,ih k d (by omega) safe.2⟩
      | halt outcome d => simpa only [AccessSafe,first] using safe

theorem access_safe_completed_add (p : Program) (a : EntryInput) (n k : Nat) (c : Config)
    (safe : AccessSafe p a n c) (complete : (run p n c).outcome ≠ .exhausted) :
    AccessSafe p a (n+k) c := by
  induction n generalizing c with
  | zero => exact False.elim (complete rfl)
  | succ n ih =>
    cases first : step p c with
    | next d =>
      simp only [AccessSafe,first] at safe
      simp only [run,first] at complete
      simp only [Nat.succ_add,AccessSafe,first]
      exact ⟨safe.1,ih d safe.2 complete⟩
    | halt outcome d => simpa only [Nat.succ_add,AccessSafe,first] using safe

theorem access_safe_of_completed (p : Program) (a : EntryInput) (n k : Nat) (c : Config)
    (safe : AccessSafe p a n c) (complete : (run p n c).outcome ≠ .exhausted) :
    AccessSafe p a k c := by
  by_cases bound : k ≤ n
  · exact access_safe_mono p a n k c bound safe
  · obtain ⟨extra,rfl⟩ := Nat.exists_eq_add_of_le (show n ≤ k by omega)
    exact access_safe_completed_add p a n extra c safe complete

#print axioms completed_results_eq
#print axioms access_safe_of_completed
end S4Shape.V2.RootProgress
