import SPromote.Boundary

/-!
[inferred] The source machine's completed ABI frame transfers through the
promotion return relation and equal physical caller state.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain all externally required ABI registers and vectors.
-/
namespace SPromote.AbiTransport
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxHeartbeats 0

theorem frame (sourceInitial targetInitial : Arm64.State) (source target : FragmentV1Machine.State)
    (privateBase code host : Addr) (returned : Boundary.Returned privateBase code host source target)
    (registers : sourceInitial.x = targetInitial.x) (stack : sourceInitial.sp = targetInitial.sp)
    (vectors : sourceInitial.v = targetInitial.v) (abi : ABIFrame sourceInitial source.machine) :
    ABIFrame targetInitial target.machine := by
  refine ⟨returned.stack.symm.trans (abi.1.trans stack),?_,?_,?_,?_⟩
  · exact (returned.hostRegisters 30 (by decide) (by decide)).symm.trans (abi.2.1.trans (congrFun registers 30))
  · exact returned.reserved.symm.trans (abi.2.2.1.trans (congrFun registers 18))
  · intro register lower upper
    exact (returned.hostRegisters register lower (by omega)).symm.trans
      ((abi.2.2.2.1 register lower upper).trans (congrFun registers register))
  · intro register lower upper
    exact (congrFun returned.vectors register).symm.trans
      ((abi.2.2.2.2 register lower upper).trans (congrFun vectors register))

#print axioms frame
end SPromote.AbiTransport
