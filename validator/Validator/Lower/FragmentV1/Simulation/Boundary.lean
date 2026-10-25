import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.PhysicalIngress
import Validator.Lower.FragmentV1.Exit

/-!
[inferred] Lane A also owns source entry and root egress. Public ingress starts
at a raw ABI state with uninitialized private storage; egress discharges the
actual observed return and every completion monitor on the same encoded run.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — no public caller supplies StateRel.
-/
namespace Validator.Lower.FragmentV1.Simulation
open Showcase.FragmentV1

theorem entry_stateRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (FragmentV1Machine.lift p a raw))
    (ha : FragmentV1Machine.ArtifactEntryFor p image.toArtifact a (FragmentV1Machine.lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    ∃ fuel body, Word.Prefix image a fuel (FragmentV1Machine.lift p a raw) body ∧
      StateRel p image a ir body := by
  sorry

theorem terminal_completion (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image) :
    TerminalCorrect p image := by
  sorry

end Validator.Lower.FragmentV1.Simulation
