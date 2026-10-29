import SClean.Split.Memory.Invariant

/-!
[inferred] Source-only link provenance starts with the genuine caller's
uninitialized private frame. Entry equality is independent of cleanup.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain caller ghosts for the source-only prefix argument.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

theorem initial_ghosts (run : Run) :
    ∀ address, MachineMemory.Ordinary run.a address →
      (ReferenceEntry.state run.a run.base run.target).initialized address =
        run.target.initialized address := by
  intro address member
  exact (MachineMemory.ordinary_entry run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space address member).2

end SClean.Split.Memory.Source
