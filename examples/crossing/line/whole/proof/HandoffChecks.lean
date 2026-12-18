-- @ref LLP 0049.019.006#cross-the-slot
import Lines
namespace Line.Edit.Joint
open ArmBlock Laser.Portable Visit
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000

def current (q : Fin 4294967296) :=
  nextInput (batch .exact) 10000 (exactFit.records 48) (Visit.pack 48 1176) q

def stale (q : Fin 4294967296) := { current q with n := 47, used32 := by decide }
def reversed := { current 300 with n := 1176, used32 := by decide }

-- Give the caller the wrong view AND the matching register argument.
-- Args alone cannot reject it. The publication still must agree.
theorem wrong : (stale 300).spec = (current 300).spec ∧
    (stale 1176).spec = 47 ∧ (current 1176).spec = 48 ∧
    ¬Called (stale 300) 10000 (call (stale 300)) ∧
    ¬Called (stale 1176) 10000 (call (stale 1176)) ∧
    ¬Called reversed 10000 (call reversed) := by
  refine ⟨?_,?_,?_,fun bad => ?_,fun bad => ?_,fun bad => ?_⟩
  · decide +kernel
  · decide +kernel
  · decide +kernel
  · exact (by decide +kernel : (stale 300).env.read 10004 ≠ some 47) bad.2.1
  · exact (by decide +kernel : (stale 1176).env.read 10004 ≠ some 47) bad.2.1
  · exact (by decide +kernel : reversed.env.read 10004 ≠ some 1176) bad.2.1

-- Keep both published words and substitute the old, poisoned line.
def prior := { current 300 with env := { (current 300).env with read :=
  (Wide.publish (start (input .exact) 10000) (Visit.pack 48 1176)).read } }

theorem staleLine : prior.env.read 10004 = some prior.n ∧ ¬Search.Ready prior := by
  refine ⟨by decide +kernel,fun valid => ?_⟩
  have h := valid.init 0 (by decide +kernel)
  exact (by decide +kernel : prior.env.read 8192 ≠ some 1) h

theorem slots : ¬Layout (batch .exact) 10008 ∧ ¬Layout (batch .retry) 8392 := by
  -- The second overlaps only spare capacity beyond the committed prefix.
  exact ⟨fun h => (by unfold separate; decide : ¬separate 10008 4 10008 8) h.output,
    fun h => (by unfold separate; decide : ¬separate 8192 (4*52) 8392 8) h.line⟩
#print axioms wrong
#print axioms staleLine
#print axioms slots
end Line.Edit.Joint
