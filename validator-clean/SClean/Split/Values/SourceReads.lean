import SClean.Split.Values.Source.Admitted
import SClean.Split.Values.PathUnique

/-!
[inferred] Determinism transfers the closed source read monitor to exactly
the arbitrary returning source path in Run. No row proof is imported.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge read provenance on the frozen shared source trace.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_reads (run : Run) :
    Source.ReadPath run.a.frames (BitVec.ofNat 64 run.base) 19984 run.instructions (ReferenceEntry.state run.a run.base run.target) := by
  have contract := ReferenceContract.admitted run.a run.memory run.target run.contract run.machine run.entry run.space
  have machine := ReferenceEntry.machine run.a run.base run.memory run.target run.machine
  have artifact := ReferenceEntry.artifact run.a run.base run.target run.space run.entry
  obtain ⟨instructions,located,reads,returned⟩ := Source.admitted (ReferenceEntry.input run.a run.base)
    (ReferenceEntry.state run.a run.base run.target).machine.mem (ReferenceEntry.state run.a run.base run.target) contract machine artifact
  have small : 4*SPromote.promotedImage.intentions.length < 2^64 := by
    rw [SPromote.DecodeFacts.instruction_count]
    decide
  have outside : ∀ index, index < SPromote.promotedImage.intentions.length →
      (ReferenceEntry.state run.a run.base run.target).entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠
        (ReferenceEntry.state run.a run.base run.target).entry.machine.x 30 := by
    intro index bound equal
    have pc := Word.codePC_index lexerS3 SPromote.promotedImage (ReferenceEntry.input run.a run.base) SPromote.promoted_placement
      artifact.aligned (ReferenceEntry.nowrap run.space) index bound
    change (ReferenceEntry.input run.a run.base).imageBase+BitVec.ofNat 64 (4*index) = run.target.machine.x 30 at equal
    rw [equal] at pc
    exact artifact.returnOutside pc.2.1
  have same := returning_paths_unique SPromote.promotedImage _ run.instructions instructions
    (ReferenceEntry.state run.a run.base run.target) small outside run.located located run.returned returned
  rw [same]
  exact reads

#print axioms source_reads
end SClean.Split.Values
