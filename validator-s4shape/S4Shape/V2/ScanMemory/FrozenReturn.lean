import S4Shape.V2.ScanMemory.Frozen
import S4Shape.V2.ScanMemory.ReturnBarrier

-- @ref LLP 0002.003#118-s4-the-route — use the proved S3 execution at the exact endpoint quantified by the memory row.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def FrozenReturnMatches : Prop :=
  AtEntries LaserFragment.fn_934 shapeScan ScanPre
    (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_934 shapeScan af av c d,
      ∃ frozen : FrozenRun af c, runs.frozenExit = frozen.exit)

theorem frozen_return_matches : FrozenReturnMatches := by
  intro af av c d pre entries same contract pools runs
  obtain ⟨frozen⟩ := frozen_run pre
  exact ⟨frozen,ControlOrder.returned_segment_unique runs.frozenRun frozen.segment⟩

#print axioms frozen_return_matches
end S4Shape.V2.ScanMemory
