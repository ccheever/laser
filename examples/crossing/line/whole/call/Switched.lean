-- @ref LLP 0050.001.008#what-would-count-as-evidence
import Cascade
import CarryValues
import ReplaceCall
open ArmBlock ArmBlock.Link Laser.Portable Cascade
namespace Switched

-- No loop cut is needed for this schedule. All states, including
-- dirty incoming flags and arbitrary high bits, must succeed.
theorem behavior : Values.Certifies mainEntry.words peer1.words := by
  refine ⟨⟨fun _ _ => false,fun _ _ _ _ => False⟩,?_,?_⟩
  · intro _ _ _ _ h
    contradiction
  intro s
  refine ⟨12,?_⟩
  value_path

theorem computes : Computes peer1 := by
  intro cells b p live aligned room pointer clear
  obtain ⟨_,old,zero,_⟩ := reuse cells b p live aligned room pointer clear
  obtain ⟨v,new,status,kept⟩ := old.replace behavior (by decide +kernel)
  exact ⟨v,new,status.trans zero,kept⟩

#print axioms computes
end Switched
