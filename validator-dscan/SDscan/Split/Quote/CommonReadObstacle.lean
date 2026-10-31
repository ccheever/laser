import SDscan.Split.Quote.MemoryPremises.Theorem
import SDscan.Split.Vacuity

/-! [observed] Canonical read permission alone does not establish common
bytes: immutable image bytes are readable. This is not a QuoteRow refutation
and makes no claim that the pictured event is a reachable lexer data read.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — identify why data safety cannot replace source read provenance.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def obstacleAddress : Addr := SDscan.Split.Vacuity.input.imageBase+BitVec.ofNat 64 (4*3669)
def obstacleState : FragmentV1Machine.State := SDscan.Split.Vacuity.target 2

theorem image_read_permitted : AccessAllowed obstacleState ⟨true,obstacleAddress,1⟩ := by
  refine ⟨?_,SPromote.ShiftedRegions.image SDscan.Split.Vacuity.input,?_,?_,?_,?_,?_⟩
  · decide +kernel
  · change SPromote.ShiftedRegions.image SDscan.Split.Vacuity.input ∈ entryRegions lexerS3 SDscan.Split.Vacuity.input
    exact SPromote.ShiftedRegions.image_mem lexerS3 _
  · change 1048576+24420 ≤ (2 : Nat)^64
    decide +kernel
  · decide +kernel
  · decide +kernel
  · intro byte small
    have zero : byte = 0 := by change byte < 1 at small; omega
    subst byte
    decide +kernel

theorem image_read_not_common : ¬commonByte SDscan.Split.Vacuity.input obstacleAddress := by
  intro common
  rcases common with outside | ⟨i,bound,equal⟩
  · apply outside
    change 1048576 ≤ 1063252 ∧ 1063252 < 1048576+4*(before 2).words.length
    rw [show (before 2).words.length = 6105 from word_count 2]
    decide +kernel
  · change 1063252#64 = 1072684#64+BitVec.ofNat 64 i at equal
    have numeric := congrArg BitVec.toNat equal
    have cast : (BitVec.ofNat 64 i).toNat = i := by
      rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
    simp only [BitVec.toNat_add] at numeric
    rw [cast] at numeric
    change 1063252 = (1072684+i)%2^64 at numeric
    omega

theorem permitted_read_need_not_be_common :
    AccessAllowed obstacleState ⟨true,obstacleAddress,1⟩ ∧ ¬commonByte SDscan.Split.Vacuity.input obstacleAddress :=
  ⟨image_read_permitted,image_read_not_common⟩

#print axioms permitted_read_need_not_be_common
end SDscan.Split.Quote
