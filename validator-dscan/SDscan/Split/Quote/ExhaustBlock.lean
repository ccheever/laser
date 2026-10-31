import SDscan.Split.Quote.LoopState
import SDscan.Split.Quote.ExhaustAction
import SDscan.Split.Quote.SourceExhaust

/-! [inferred] An exhausted block consumes the exact remaining scalar bytes,
then the real guard, refusal and caller recovery. The vector prefix may
overshoot; the shared exhaustion action proves why that cursor is dead.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — instantiate the complete exhaustion action at the logical end.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

theorem scan_exhaust_block (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (k : Nat) (endCursor : (s.machine.x 11).toNat+k = (s.machine.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true)
    (right : List Arm64.Instr) (path : TargetPath right t) (scratch : right.all scratchCheck = true)
    (pc : (Word.execute right t).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3719)) :
    Nonempty (ScanOutcome run s t) := by
  have sourceInput : s.entry.input = run.a := by rw [scan.future.entry run s]; rfl
  have candidate := source_exhaust_located s k scan.sourcePC endCursor ordinary scan.relation.openQuote
    (by simpa only [sourceInput] using scan.saved)
  have sourceScratch : (ordinaryRun k++scalarGuard).all scratchCheck = true := by
    rw [List.all_append,ordinaryRun_scratch]
    simpa only [scalarGuard,Bool.true_and] using scalar_guard_scratch
  apply scan_exhaust_action run s t scan.future (scan.relation.exhaustInput run _ _)
    scan.targetEntry scan.runtime scan.ghosts (ordinaryRun k++scalarGuard) right sourceScratch scratch
    _ path pc scan.saved
  simpa only [List.append_assoc] using candidate

#print axioms scan_exhaust_block
end SDscan.Split.Quote
