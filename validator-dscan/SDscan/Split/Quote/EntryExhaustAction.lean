import SDscan.Split.Quote.EntryExhaustPath
import SDscan.Split.Quote.EntryFacts
import SDscan.Split.Quote.ExhaustAction
import SDscan.Split.Quote.SourceExhaust

/-! [inferred] An exhausted scalar entry is paired with the no-load vector
guard and the same checked refusal/recovery continuation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — cover the exhausted-entry branch of the frozen substitution.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem entry_exhaust_action (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s)
    (boundary : ContextBoundary run 3669 s t) (facts : QuoteEntryFacts run s)
    (done : s.machine.x 9 ≤ s.machine.x 11) : Nonempty (ScanOutcome run s t) := by
  have sourceInput : s.entry.input = run.a := by rw [future.entry run s]; rfl
  have targetInput : t.entry.input = run.a := by rw [boundary.targetEntry,run.entry.canonical]; rfl
  have sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by rw [sourceInput]; exact boundary.sourcePC
  have targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
    rw [targetInput,←boundary.registers.pc,boundary.sourcePC]
  have cursor := boundary.registers.registers.1 11 (Or.inl (by decide))
  have limit := boundary.registers.registers.1 9 (Or.inl (by decide))
  have targetDone : t.machine.x 9 ≤ t.machine.x 11 := by rw [←cursor,←limit]; exact done
  have path := entry_exhaust_path t boundary.runtime targetPC
  have pc := entry_exhaust_pc t targetPC targetDone
  have related : ExhaustInput run s.machine t.machine := by
    refine ⟨boundary.memory,boundary.registers.stack,?_,?_,future.frame run s,facts.openQuote⟩
    · intro r absent
      have eight : r.val ≠ 8 := by simp_all
      exact boundary.registers.registers.1 r (Or.inl eight)
    · intro r high
      exact boundary.registers.registers.2 r (Or.inl high)
  have located := source_exhaust_tail_located s sourcePC done facts.openQuote
    (by simpa only [sourceInput] using facts.savedReturn)
  apply scan_exhaust_action run s t future related boundary.targetEntry boundary.runtime boundary.ghosts
    scalarGuard entryExhaust (by simpa only [scalarGuard] using scalar_guard_scratch) (by decide +kernel)
    _ path (by simpa only [targetInput] using pc) facts.savedReturn
  simpa only [List.append_assoc] using located

#print axioms entry_exhaust_action
end SDscan.Split.Quote
