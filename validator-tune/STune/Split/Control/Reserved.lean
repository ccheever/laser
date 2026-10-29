import STune.Lookup
import STune.Placement
import SClean.ReservedRows

/-!
[inferred] Reserved-register preservation is inherited from the exact placed
images, independently of the symbolic recipe calculation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain the actual frame base and stack through projection.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] proposal bundle SClean.bundle

theorem source_reserved (index : Nat) (bound : index < 6027) : ReservedInstruction (source index) :=
  SClean.ReservedRows.target index bound

theorem target_reserved (index : Nat) (bound : index < 4419) : ReservedInstruction (target index) := by
  have inside : index < tunedImage.intentions.length := by rw [DecodeFacts.instruction_count]; exact bound
  have actual := Lookup.instruction index bound
  rw [List.getElem?_eq_getElem inside,Option.getD_some] at actual
  rw [actual]
  exact tuned_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.getElem_mem inside)

theorem selected_reserved (index : Nat) (bound : index < 6027) (instruction : Validator.Arm64.Instr)
    (found : selected index = some instruction) : ReservedInstruction instruction := by
  unfold selected at found
  split at found
  · rename_i kept
    cases found
    exact target_reserved _ (Sound.target_bound index bound kept)
  · contradiction

end STune.Split.Control
