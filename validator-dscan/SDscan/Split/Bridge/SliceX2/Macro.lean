import SDscan.Split.Bridge.Slices
import SDscan.Split.Bridge.SliceX2.Traversal
import SDscan.Split.Quote.EntryPair

/-! [inferred] The frozen X2 slice: setup, repeated probes, hit, exhaustion,
refusal and recovery all carry footprints on the exact ScanOutcome path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the complete contextual continuation.
-/
namespace SDscan.Split.Bridge.SliceX2
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan.Split.Quote
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem macro_policy (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (future : Future run s)
    (boundary : ContextBoundary run 3669 s t) (facts : QuoteEntryFacts run s) :
    ∃ outcome : ScanOutcome run s t,
      PolicyPath (Footprint run.a slots) outcome.targetCode t := by
  by_cases inside : s.machine.x 11 < s.machine.x 9
  · obtain ⟨prepared⟩ := prepare_scan run s t future boundary facts inside
    let u := Word.execute entryReady t
    have sourceInput : s.entry.input = run.a := by rw [future.entry run s]; rfl
    have sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by rw [sourceInput]; exact boundary.sourcePC
    have targetEntry : u.entry = run.target.entry := (Word.execute_entry entryReady t).trans boundary.targetEntry
    let scan : ScanState run s u := ⟨future,prepared.relation,targetEntry,prepared.path.runtime _ _ boundary.runtime,
      prepared.ghosts,sourcePC,prepared.pc,inside,facts.savedReturn⟩
    obtain ⟨outcome,holds⟩ := loop run slots s u scan
    have last : TargetPath outcome.targetCode (Word.execute entryReady t) := outcome.path
    have targetFinal : Word.execute (entryReady++outcome.targetCode) t = Word.execute outcome.targetCode u :=
      Word.execute_append entryReady outcome.targetCode t
    refine ⟨⟨outcome.sourceCode,entryReady++outcome.targetCode,outcome.join,outcome.cases,outcome.progress,
      outcome.located,prepared.path.append _ _ t last,?_⟩,?_⟩
    · rw [targetFinal]
      exact outcome.boundary
    · rw [policyPath_append]
      have six := boundary.registers.registers.1 6 (Or.inl (by decide))
      exact ⟨entry_ready_policy run slots t (six.symm.trans (future.frame run s)),holds⟩
  · have done : s.machine.x 9 ≤ s.machine.x 11 := by
      simp only [BitVec.lt_def,BitVec.le_def] at inside ⊢
      omega
    exact entry_exhaust run slots s t future boundary facts done


/-- [inferred] The local argument actually works for arbitrary slot lists:
all stores in these macro paths are direct frame stores. -/
theorem proof : X2Slice := by
  intro run slots _good s t future boundary facts _sourcePolicy
  exact macro_policy run slots s t future boundary facts

end SDscan.Split.Bridge.SliceX2
