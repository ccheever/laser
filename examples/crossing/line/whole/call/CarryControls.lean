-- @ref LLP 0049.019.007#carry-words-in-preserved-registers
import Checked
import Probe
import CallRoute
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

-- @ref LLP 0049.017.010.004#one-occurrence
-- Transfer the requested setup and common operations to the actual
-- line application. Keep this exact route out of the portable result.
theorem transfer (c : Case) (q : Fin 4294967296) (mark : Nat) (s : State)
    (lr : ReturnLink s) (entry : readyFor c s) (pos : W (s.r 7) = q.val) :
    Link.requested 0 writer [.push 16,.frame,.move 17 3,.move 16 7] = true ∧
    movesAgree = true ∧
    ∃ t, Run caller linkedEntries 16384 (area c) (sourceCpu c s 16384 mark reservation) t ∧
      t.mem = delivered c q mark ∧ t.mem 10008 = some (view c q).spec := by
  obtain ⟨t,path,mem,_,_,out,_⟩ := checked c q mark s lr entry pos
  exact ⟨by decide +kernel,mirrored.1,t,path,mem,out⟩

#print axioms transfer
#print axioms bank
#print axioms swapped
#print axioms shortFrame
end Line.Edit.Joint
