import STune.Split.Memory.Metadata

/-!
[inferred] A successful whole-block kernel check supplies every actual local
step of its symbolic prefix. The source trace supplies the dynamic cursor;
no target completion or target correctness premise is introduced here.
-- @ref LLP 0002.003#34-producers — extract finite replay facts without an executable-oracle assumption.
-/
namespace STune.Split.Memory.Checked
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem whole (block : Block) (checked : Metadata.check block = true) :
    ∃ final, Metadata.tracePrefix block (block.stop-block.start) = some final ∧
      ScalarReplay.output block (ScalarReplay.interpret final) = true := by
  simp only [Metadata.check,Bool.and_eq_true] at checked
  cases ran : Metadata.tracePrefix block (block.stop-block.start) with
  | none => simp only [ran,Bool.false_eq_true] at checked; exact False.elim checked.2
  | some final => exact ⟨final,rfl,by simpa only [ran] using checked.2⟩

theorem claims (block : Block) (checked : Metadata.check block = true) :
    ∀ claim ∈ block.claims, ScalarMeaning.Data claim.1 := by
  simp only [Metadata.check,Bool.and_eq_true] at checked
  intro claim member
  have bound : claim.1 < 30 ∧ claim.2 < 14 := of_decide_eq_true (List.all_eq_true.mp checked.1 claim member)
  exact Or.inl ⟨by omega,by omega⟩

theorem prefix_succ (block : Block) (count : Nat) :
    Metadata.tracePrefix block (count+1) =
      (Metadata.tracePrefix block count).bind (Metadata.step (block.start+count)) := by
  simp [Metadata.tracePrefix,List.range_succ,List.foldlM_append]

theorem prefix_exists (block : Block) (count : Nat) (final : ScalarReplay.Snapshot)
    (ran : Metadata.tracePrefix block count = some final) (offset : Nat) (bound : offset ≤ count) :
    ∃ before, Metadata.tracePrefix block offset = some before := by
  induction count generalizing final offset with
  | zero =>
    have equal : offset = 0 := by omega
    subst offset
    exact ⟨final,ran⟩
  | succ count ih =>
    by_cases earlier : offset ≤ count
    · have success := ran
      rw [prefix_succ] at success
      cases prior : Metadata.tracePrefix block count with
      | none => simp only [prior,Option.bind] at success; contradiction
      | some before => exact ih before prior offset earlier
    · have equal : offset = count+1 := by omega
      subst offset
      exact ⟨final,ran⟩

theorem next (block : Block) (offset : Nat) (bound : offset < block.stop-block.start)
    (before : ScalarReplay.Snapshot) (ran : Metadata.tracePrefix block offset = some before)
    (checked : Metadata.check block = true) :
    ∃ after, Metadata.step (block.start+offset) before = some after ∧
      Metadata.tracePrefix block (offset+1) = some after := by
  obtain ⟨final,whole,_⟩ := whole block checked
  obtain ⟨after,advanced⟩ := prefix_exists block _ final whole (offset+1) (by omega)
  have one := advanced
  rw [prefix_succ,ran] at one
  exact ⟨after,one,advanced⟩

theorem step (index : Nat) (before after : ScalarReplay.Snapshot)
    (checked : Metadata.step index before = some after) :
    ∃ result : ScalarReplay.Pair,
      Metadata.forms index = true ∧ Metadata.loadStable index (ScalarReplay.interpret before) = true ∧
      Metadata.guardForm (Certificate.source index) (ScalarReplay.interpret before).source = true ∧
      (Certificate.selected index).toList.all
        (fun word => Metadata.guardForm word (ScalarReplay.interpret before).target) = true ∧
      Symbolic.step index (ScalarReplay.interpret before) = some result ∧ after = ScalarReplay.snapshot result := by
  unfold Metadata.step at checked
  dsimp only at checked
  split at checked
  · rename_i accepted
    simp only [Bool.and_eq_true] at accepted
    cases symbolic : Symbolic.step index (ScalarReplay.interpret before) with
    | none => simp only [symbolic,Bind.bind,Option.bind] at checked; contradiction
    | some result =>
      simp only [symbolic,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      exact ⟨result,accepted.1.1.1,accepted.1.1.2,accepted.1.2,accepted.2,rfl,checked.symm⟩
  · contradiction

#print axioms next
#print axioms step
end STune.Split.Memory.Checked
