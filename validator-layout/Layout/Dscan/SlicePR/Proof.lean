import Layout.Dscan.SlicePR.Access

/-! [observed] PR exports the exact frozen read slice, with no extra hypotheses.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — the final Line image retains bounded pool and fixed-byte read policy.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem proof : IndirectSlice false := by
  intro c checked e p run typing k small state instruction reached decoded direct store
  have monitor := (prefix_joint_guard p run k small state instruction reached decoded).1
  obtain ⟨index,inside,pc,word⟩ := prefix_word p run checked k small state instruction reached decoded
  have facts := Static.facts index inside instruction word
  have invariant := (prefix_invariants p run typing checked k (by omega) state reached).2
  cases instruction <;> try (solve | simp [AccessAt,site])
  case addSub width sub flags rd rn operand =>
    cases pool : (Layout.AddressUse.tag (typing.env k) rn == .pool) <;>
      simp [AccessAt,site,pool]
  case branch link offset => cases link <;> trivial
  case literal vector rt off =>
    have shape := facts.shape
    contradiction
  case memory load size rt rn mode =>
    cases load with
    | false => contradiction
    | true =>
      have ordinary : rt.toNat ≠ 30 := by
        intro link
        have frame : directFrame (.memory true .x rt rn mode) = true :=
          (of_decide_eq_true facts.shape) link
        cases mode <;> by_cases base : rn = 6 <;> simp_all [directFrame]
      rcases invariant with ⟨no,notPool⟩ | ⟨only,position,pointer,bounded⟩
      · exact access_no_pools p (typing.env k) state size rt rn mode ordinary no notPool monitor
      · rcases position with first | middle | last
        · have indexEq := index_unique p.a.imageBase index 2338 (by omega) (by decide) (pc.symm.trans first)
          subst index
          have actual := Option.some.inj (word.symm.trans Static.threshold_words.2.2.2.1)
          rw [actual]
          exact access_pool p (typing.env k) state only pointer bounded
        · have indexEq := index_unique p.a.imageBase index 2339 (by omega) (by decide) (pc.symm.trans middle)
          subst index
          have actual := Option.some.inj (word.symm.trans Static.threshold_words.2.2.2.2.1)
          contradiction
        · have indexEq := index_unique p.a.imageBase index 2340 (by omega) (by decide) (pc.symm.trans last)
          subst index
          have actual := Option.some.inj (word.symm.trans Static.threshold_words.2.2.2.2.2)
          contradiction

#print axioms proof
end Layout.Dscan.SlicePR
