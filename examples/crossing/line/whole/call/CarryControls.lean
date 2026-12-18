-- @ref LLP 0049.019.007#carry-words-in-preserved-registers
import Checked
import Probe
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable

-- These controls deliberately depend on the carry fixture. The
-- positive transport proof never mentions the two scratch numbers.
theorem bank :
    writer.frame.scalar 16 = false ∧ writer.frame.scalar 17 = false ∧
    connects caller.ops writer mainEntry ∧ (lead caller.ops).length = 4 ∧
    caller.bytes = 48 ∧ reservation = 16 := by
  unfold connects
  decide +kernel

theorem swapped :
    let ops := (caller.ops.set 5 (.move 1 16)).set 6 (.move 3 17)
    Probe.diagnose .packed ops 16 = some .capacityW1 ∧ ¬ Supplies .packed ops 16 := by
  exact ⟨by decide +kernel,Probe.refused (by decide +kernel)⟩

theorem shortFrame :
    Probe.diagnose .packed caller.ops 0 = some (.stoppedAt (some 0)) ∧
    ¬ Supplies .packed caller.ops 0 :=
  ⟨by decide +kernel,Probe.refused (by decide +kernel)⟩

#print axioms bank
#print axioms swapped
#print axioms shortFrame
end Line.Edit.Joint
