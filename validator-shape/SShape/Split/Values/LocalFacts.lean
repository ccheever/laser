import SShape.Split.Values.SiteFacts
import SShape.Split.Values.Coordinates

-- @ref LLP 0002.003#34-producers — retain static reserved-state and source-coordinate facts for the actual local interpreter.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal

theorem source_found (index : Nat) (bound : index < 4419) :
    STune.tunedImage.intentions[index]? = some (Certificate.source index) := by
  simpa only [Certificate.source,STune.Certificate.target] using STune.Lookup.target index bound

theorem source_reserved (index : Nat) (bound : index < 4419) : ReservedInstruction (Certificate.source index) :=
  STune.tuned_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.mem_of_getElem? (source_found index bound))

theorem relocated_reserved (index : Nat) (bound : index < 4419) : ReservedInstruction (Checker.relocated index) := by
  have checked := STune.tuned_fast_placement.2.2.2.2.2.2.2.2.2.2.1 _ (List.mem_of_getElem? (source_found index bound))
  apply Encode.reserved_sound
  have same : Encode.reserved (Checker.relocated index) = Encode.reserved (Certificate.source index) := by
    unfold Checker.relocated
    cases Certificate.source index <;> try rfl
    case adr page register offset => cases page <;> rfl
  rw [same]
  exact checked

theorem pair_source_index (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) : sourceIndex source = index := by
  have base : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
  exact sourceIndex_of_pc source index bound (by rw [base]; exact pair.sourcePC)

theorem source_instruction (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (instruction : Instr)
    (located : ∃ index, index < STune.tunedImage.intentions.length ∧ STune.tunedImage.intentions[index]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index)) : instruction = Certificate.source index := by
  obtain ⟨actual,inside,lookup,pc⟩ := located
  have actualBound : actual < 4419 := by rw [←STune.DecodeFacts.instruction_count]; exact inside
  have same : actual = index := (sourceIndex_of_pc source actual actualBound pc).symm.trans
    (pair_source_index run index source target pair bound)
  subst actual
  exact (Option.some.inj (lookup.symm.trans (source_found index bound)))

end SShape.Split.Values
