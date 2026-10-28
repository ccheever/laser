import SClean.Split.Safety.PoolPath
import SClean.Split.Safety.PoolGuard

/-!
[inferred] Connect the actual threshold history to the numerical source pool
address. The guard bound and the address meaning are separate proved facts.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret the real pool address before transporting its read.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def poolAddressPrefix : List Arm64.Instr := [Recipe.move 0 9] ++ Recipe.compactConstant 1 1

theorem pool_address_code : ThresholdContinuation.addressCode =
    poolAddressPrefix ++ [Recipe.mul 0 0 1,.adr false (Recipe.reg 1) 15964,Recipe.add 0 1 0] := by
  decide +kernel

theorem pool_address_prefix_linear : Recipe.linear poolAddressPrefix = true := by decide +kernel
theorem pool_address_prefix_length : poolAddressPrefix.length = 2 := by decide +kernel
theorem pool_address_linear : Recipe.linear ThresholdContinuation.addressCode = true := by decide +kernel
theorem pool_address_length : ThresholdContinuation.addressCode.length = 5 := rfl

theorem pool_address_value (source : Arm64.State) :
    (Lower.execList ThresholdContinuation.addressCode source).x 0 = source.pc+15976+source.x 9 := by
  let middle := Lower.execList poolAddressPrefix source
  have lhs : middle.x 0 = source.x 9 := by
    change (Lower.execList (Recipe.compactConstant 1 1) (Arm64.exec (Recipe.move 0 9) source)).x 0 = _
    rw [Recipe.compactConstant_other _ 1 0 1 (by decide),Recipe.move_correct,Recipe.write_reg_same]
  have rhs : middle.x 1 = 1 :=
    Recipe.compactConstant_value (Arm64.exec (Recipe.move 0 9) source) 1 1
  have pc : middle.pc = source.pc+8 := by
    have value := Recipe.linear_pc poolAddressPrefix source pool_address_prefix_linear
    rw [pool_address_prefix_length] at value
    exact value
  have result : Lower.execList ThresholdContinuation.addressCode source =
      Arm64.exec (Recipe.add 0 1 0)
        (Arm64.exec (.adr false (Recipe.reg 1) 15964) (Arm64.exec (Recipe.mul 0 0 1) middle)) := by
    rw [pool_address_code,Lower.execList_append]
    rfl
  rw [result,Recipe.add_correct,Recipe.write_reg_same,Recipe.mul_correct]
  have adr (state : Arm64.State) : Arm64.exec (.adr false (Recipe.reg 1) 15964) state =
      {state.writeX (Recipe.reg 1) (state.pc+15964) with pc := state.pc+4} := rfl
  rw [adr]
  simp only [Recipe.read_reg_pc,Recipe.write_reg_same,
    Recipe.write_reg_other _ 1 0 _ (by decide),Recipe.write_reg_same,lhs,rhs,pc,BitVec.mul_one]
  bv_omega

theorem pool_address_meaning (source : Arm64.State) :
    (Lower.execList ThresholdContinuation.addressCode source).x 0 =
      (Lower.execList ThresholdContinuation.addressCode source).pc+15956+
        (Lower.execList ThresholdContinuation.addressCode source).x 9 := by
  rw [pool_address_value,Recipe.linear_pc _ source pool_address_linear,pool_address_length,
    RegisterPath.lower _ 9 source ThresholdContinuation.address_keeps]
  bv_omega

theorem guarded_source_address (source : Arm64.State) (history : GuardHistory 4996 source) :
    source.x 0 = source.pc+15956+source.x 9 := by
  obtain ⟨before,_,equal⟩ := history.2 ⟨by decide,by decide⟩
  rw [equal,guard_address_complete]
  exact pool_address_meaning (guardResult before)

end SClean.Split.Safety
