import S6.ScanLine.Prefix

/-!
[inferred] One well-founded loop rule serves whitespace, all token arms and
the nested scans. The state parameter may contain both machines and every
memory/permission component; there is no branch-specific history datatype.
-- @ref LLP 0002.003.001#8-the-s6-pilot — reuse generic checked loop composition.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

inductive Iteration (view : σ → Scope) (layouts : List Layout) (p : Surface.Program)
    (body : List Surface.Stmt) (measure : σ → Nat) (valid : σ → Prop) (s : σ) : Prop where
  | next (t : σ) (mode : Surface.Flow) (good : valid t)
      (bodyPath : BodyPath layouts p body (view s) mode (view t))
      (back : mode = .normal ∨ mode = .continueLoop) (decreased : measure t < measure s) :
      Iteration view layouts p body measure valid s
  | break_ (t : σ) (good : valid t)
      (bodyPath : BodyPath layouts p body (view s) .breakLoop (view t)) :
      Iteration view layouts p body measure valid s
  | return_ (result : Val) (final : Scope)
      (bodyPath : BodyPath layouts p body (view s) (.returned result) final) :
      Iteration view layouts p body measure valid s

theorem previous_valid (measure : Nat) (previous : Option Int)
    (smaller : ∀ old, previous = some old → (measure : Int) < old) :
    (decide ((measure : Int) < 0) || previous.any (fun old => (measure : Int) >= old)) = false := by
  cases previous with
  | none => simp
  | some old =>
    have lt := smaller old rfl
    simp [show ¬(measure : Int) < 0 by omega,show ¬(measure : Int) ≥ old by omega]

/-- The body callback supplies a single actual source segment per iteration.
No fuel or terminating-source premise is needed: the shared rank discharges
recursion. Returns bypass exit annotations; breaks check them, as Pilot does. -/
theorem loop_total (view : σ → Scope) (valid : σ → Prop) (measure : σ → Nat)
    (test : σ → Bool)
    (tests : ∀ s, valid s → ExprPath layouts p condition (view s) (.bool (test s)) (view s))
    (invariants : ∀ s, valid s → ClausesHold layouts p inv (view s))
    (ranks : ∀ s, valid s → ExprPath layouts p rank (view s) (Val.nat .size (measure s)) (view s))
    (bounded : ∀ s, valid s → measure s < 2^64)
    (bodies : ∀ s, valid s → test s = true → Iteration view layouts p body measure valid s) :
    ∀ s, valid s → ∀ previous,
      (∀ old, previous = some old → (measure s : Int) < old) →
      ∃ flow final, LoopTestPath layouts p condition inv rank body [] previous (view s) flow final := by
  suffices ∀ n s, measure s = n → valid s → ∀ previous,
      (∀ old, previous = some old → (measure s : Int) < old) →
      ∃ flow final, LoopTestPath layouts p condition inv rank body [] previous (view s) flow final by
    intro s good previous smaller
    exact this (measure s) s rfl good previous smaller
  intro n
  induction n using Nat.strongRecOn with
  | ind n ih =>
    intro s equal good previous smaller
    by_cases positive : test s = true
    · have ttest : ExprPath layouts p condition (view s) (.bool true) (view s) := by
        simpa only [positive] using tests s good
      have value := ranks s good
      have integer := size_asInt (measure s) (bounded s good)
      have checkedRank := previous_valid (measure s) previous smaller
      cases bodies s good positive with
      | next t mode tgood run back decreased =>
        obtain ⟨flow,final,tail⟩ := ih (measure t) (by omega) t rfl tgood (some (measure s)) (by
          intro old eq
          cases eq
          exact_mod_cast decreased)
        exact ⟨flow,final,LoopTestPath.next ttest value integer checkedRank run back (invariants t tgood) tail⟩
      | break_ t tgood run =>
        exact ⟨.normal,view t,LoopTestPath.break_ ttest value integer checkedRank run (invariants t tgood) BodyPath.nil⟩
      | return_ result final run =>
        exact ⟨.returned result,final,LoopTestPath.return_ ttest value integer checkedRank run⟩
    · have negative : test s = false := Bool.eq_false_iff.mpr positive
      have ttest : ExprPath layouts p condition (view s) (.bool false) (view s) := by
        simpa only [negative] using tests s good
      exact ⟨.normal,view s,LoopTestPath.stop ttest BodyPath.nil⟩

#print axioms loop_total
end S6.ScanLine
