import SDscan.Split.Quote.Loop
import SDscan.Split.Quote.EntryPair
import SDscan.Split.Quote.EntryExhaustAction

/-! [inferred] The whole physical quote substitution has a nonempty scalar
prefix and one actual target path, conditional only on the named source
entry facts. All internal loops, hits and exhaustion routes are included.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble the complete local substitution at 3669.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem macro_of_entry (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s)
    (boundary : ContextBoundary run 3669 s t) (facts : QuoteEntryFacts run s) :
    Nonempty (ScanOutcome run s t) := by
  by_cases inside : s.machine.x 11 < s.machine.x 9
  · obtain ⟨prepared⟩ := prepare_scan run s t future boundary facts inside
    let u := Word.execute entryReady t
    have sourceInput : s.entry.input = run.a := by rw [future.entry run s]; rfl
    have sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by rw [sourceInput]; exact boundary.sourcePC
    have targetEntry : u.entry = run.target.entry := (Word.execute_entry entryReady t).trans boundary.targetEntry
    let scan : ScanState run s u := ⟨future,prepared.relation,targetEntry,prepared.path.runtime _ _ boundary.runtime,
      prepared.ghosts,sourcePC,prepared.pc,inside,facts.savedReturn⟩
    obtain ⟨outcome⟩ := scan_loop run s u scan
    have last : TargetPath outcome.targetCode (Word.execute entryReady t) := outcome.path
    have targetFinal : Word.execute (entryReady++outcome.targetCode) t = Word.execute outcome.targetCode u :=
      Word.execute_append entryReady outcome.targetCode t
    refine ⟨⟨outcome.sourceCode,entryReady++outcome.targetCode,outcome.join,outcome.cases,outcome.progress,
      outcome.located,prepared.path.append _ _ t last,?_⟩⟩
    rw [targetFinal]
    exact outcome.boundary
  · have done : s.machine.x 9 ≤ s.machine.x 11 := by
      simp only [BitVec.lt_def,BitVec.le_def] at inside ⊢
      omega
    exact entry_exhaust_action run s t future boundary facts done

#print axioms macro_of_entry
end SDscan.Split.Quote
