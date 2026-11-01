import Layout.Dscan.SliceG.Assemble
import Layout.Dscan.SliceG.Blocks
import Layout.Dscan.SliceG.PartitionChecks
import Layout.Dscan.SliceG.Suffix
import Layout.Dscan.Assembly

/-! [observed] Literal v2 checker acceptance. Refinement remains conditional
on the exact frozen Slices bundle; this module proves no sibling slice.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the kernel checker proof is distinct from the conditional semantic theorem.
-/
namespace Layout.Dscan.SliceG
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem entry_leader : map.isLeader (4*map.oldEntry) = true := by decide +kernel

theorem entry_relocated : map.relocate (4*map.oldEntry) = some (4*map.newEntry) := by
  decide +kernel

theorem pool_alignment :
    (candidate.artifact.poolOffsets.zip lexerS3.constants).all (fun pair =>
      0 < pair.2.alignment && pair.1.offset % pair.2.alignment == 0) = true := by
  decide +kernel

theorem structural_checked : structural oldWords words map = true := by
  apply structural_of_parts oldWords words map
  · decide +kernel
  · decide +kernel
  · rw [old_word_count]; decide +kernel
  · rw [word_count]; decide +kernel
  · rw [old_word_count]; decide +kernel
  · rw [word_count]; decide +kernel
  · exact partitions_checked
  · exact entry_leader
  · exact entry_relocated
  · exact suffix_eq
  · exact blocks_checked

theorem proof : InstanceStatement words map :=
  check_of_parts candidate rfl rfl structural_checked pool_alignment

theorem candidate_checked : check candidate = true := proof

theorem lexer_layout_refines (slices : Slices) :
    Refines lexerS3 (Candidate.image ⟨words,map⟩).toArtifact :=
  lexer_layout_refines_of_instance slices words map proof

#check (proof : InstanceStatement words map)
#check (lexer_layout_refines : Slices → Refines lexerS3 (Candidate.image ⟨words,map⟩).toArtifact)
#print axioms proof
#print axioms candidate_checked
#print axioms lexer_layout_refines
end Layout.Dscan.SliceG
