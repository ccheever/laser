import S4Shape.V2.RootJoint.CallsCounterexample

-- @ref LLP 0002.003#118-s4-the-route — witness nonempty contractual inputs when checking the local root-call interface obstruction.
namespace S4Shape.V2.RootJoint.CallsInput
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def input : EntryInput :=
  ⟨0,256,512,4096,262144,0,1,[⟨"$threshold",524288⟩],1048576,0⟩

def memory (addr : Addr) : Byte :=
  if addr.toNat < 64 then 10
  else Simple.thresholdPool.bytes[addr.toNat-524288]?.getD 0

theorem contract : InputContract lexerS3 input memory := by
  refine ⟨by decide,by decide,by decide,by decide,rfl,?_,?_,?_,by decide,?_⟩
  · intro i bound
    have small : i < 2^64 := by omega
    change memory (0 + BitVec.ofNat 64 (0+i)) = 10
    unfold memory
    simp only [BitVec.ofNat_eq_ofNat,BitVec.zero_add,Nat.zero_add,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small]
    exact ite_eq_left bound
  · have all : (entryRegions lexerS3 input).all (fun r =>
        decide (r.base.toNat + r.bytes ≤ 2^64 ∧ r.alignment > 0 ∧ r.base.toNat % r.alignment = 0)) = true := by
      decide +kernel
    intro r member
    change r.base.toNat + r.bytes ≤ 2^64 ∧ r.alignment > 0 ∧ r.base.toNat % r.alignment = 0
    exact of_decide_eq_true (List.all_eq_true.mp all r member)
  · have all : (entryRegions lexerS3 input).all (fun r =>
        (entryRegions lexerS3 input).all (fun s => decide (r = s ∨ r.Compatible s))) = true := by
      decide +kernel
    intro r member s other different
    have alternatives : r = s ∨ r.Compatible s :=
      of_decide_eq_true (List.all_eq_true.mp (List.all_eq_true.mp all r member) s other)
    exact alternatives.resolve_left different
  · decide +kernel

end S4Shape.V2.RootJoint.CallsInput

namespace S4Shape.V2.RootJoint.Legacy

theorem no_trimCalls : ¬ Physical.TrimCalls := no_trimCalls_of_input CallsInput.contract

theorem no_subrows : ¬ Subrows := no_subrows_of_input CallsInput.contract

#print axioms CallsInput.contract
#print axioms no_trimCalls
#print axioms no_subrows
end S4Shape.V2.RootJoint.Legacy
