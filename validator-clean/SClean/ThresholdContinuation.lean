import SClean.ThresholdGuard
import SClean.RegisterPath

/-!
[inferred] The real untaken pool guard bounds x9, and the intervening actual
source address instructions preserve x9 up to the byte load. Connecting this
local segment to every global checked-block transition remains necessary.
-- @ref LLP 0002.003#34-producers — carry the actual guarded pool index into the address-construction segment.
-/
namespace SClean.ThresholdContinuation
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def addressCode : List Arm64.Instr :=
  [Position.source 4991,Position.source 4992,Position.source 4993,Position.source 4994,Position.source 4995]

set_option maxHeartbeats 0 in
theorem guard_keeps : (ThresholdGuard.code 9 309).all (RegisterPath.keeps 9) = true := by decide +kernel

set_option maxHeartbeats 0 in
theorem address_keeps : addressCode.all (RegisterPath.keeps 9) = true := by decide +kernel

theorem bound (source : Arm64.State)
    (fallthrough : (Arm64.exec (.compareBranch .x64 false 0 36) (Lower.execList (ThresholdGuard.code 9 309) source)).pc =
      (Lower.execList (ThresholdGuard.code 9 309) source).pc+4) :
    ((Lower.execList addressCode (Arm64.exec (.compareBranch .x64 false 0 36)
      (Lower.execList (ThresholdGuard.code 9 309) source))).x 9).toNat < 309 := by
  let before := Lower.execList (ThresholdGuard.code 9 309) source
  have read := ThresholdGuard.compare_fallthrough before 0 36 (by decide +kernel) fallthrough
  have nonzero : before.x 0 ≠ 0 := by
    simpa [Arm64.State.read,Arm64.State.readX,Arm64.Width.bits] using read
  have guarded := ThresholdGuard.bound source 9 309 nonzero
  have kept := RegisterPath.lower (ThresholdGuard.code 9 309) 9 source guard_keeps
  have after := RegisterPath.lower addressCode 9 (Arm64.exec (.compareBranch .x64 false 0 36) before) address_keeps
  have branch : (Arm64.exec (.compareBranch .x64 false 0 36) before).x 9 = before.x 9 := rfl
  change ((Lower.execList addressCode (Arm64.exec (.compareBranch .x64 false 0 36) before)).x 9).toNat < 309
  rw [after,branch,kept]
  exact guarded

#print axioms bound
end SClean.ThresholdContinuation
