import SDscan.Split.Quote.CommonReadObstacle

/-! [observed] A safe non-frame-shaped store can still address a protected
private word. This state is not claimed reachable and this is not a refutation
of QuoteRow. A real prefix provenance proof remains necessary.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — distinguish syntactic load/store shape from actual address provenance.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def obstacleStoreAddress : Addr := SDscan.Split.Vacuity.input.frames+BitVec.ofNat 64 0x49f0
def obstacleStoreState : FragmentV1Machine.State :=
  {obstacleState with machine := {obstacleState.machine with x := fun q => if q.val = 1 then obstacleStoreAddress else obstacleState.machine.x q}}

theorem private_store_permitted : AccessAllowed obstacleStoreState ⟨false,obstacleStoreAddress,1⟩ := by
  refine ⟨?_,privateFrameRegion lexerS3 SDscan.Split.Vacuity.input,?_,?_,?_,?_,?_⟩
  · decide +kernel
  · change privateFrameRegion lexerS3 SDscan.Split.Vacuity.input ∈ entryRegions lexerS3 SDscan.Split.Vacuity.input
    exact privateFrameRegion_mem lexerS3 _
  · change SDscan.Split.Vacuity.input.frames.toNat+25904 ≤ 2^64
    decide +kernel
  · decide +kernel
  · decide +kernel
  · decide +kernel

theorem public_shaped_store_safe : Word.Safe [Dead.code 66] obstacleStoreState := by
  have actual : Dead.code 66 = .memory false .b 0 1 (.offset 0) := by decide +kernel
  rw [actual]
  refine ⟨?_,trivial⟩
  intro event member
  have same : event = ⟨false,obstacleStoreAddress,1⟩ := by
    simpa [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes,obstacleStoreState] using member
  subst event
  exact private_store_permitted

theorem public_shaped_store_not_framed :
    ¬ SPromote.Scope.Outside SDscan.Split.Vacuity.input.frames MemoryPremises.protectedHomes obstacleStoreAddress 1 := by
  intro outside
  have member : 0x49f0 ∈ MemoryPremises.protectedHomes := by decide +kernel
  have different := outside 0 (by decide) 0x49f0 member 0 (by decide)
  exact different (by simp [obstacleStoreAddress])

theorem safe_shape_need_not_protect_homes :
    frameStore (Dead.code 66) = false ∧ Word.Safe [Dead.code 66] obstacleStoreState ∧
      ¬ SPromote.Scope.Outside SDscan.Split.Vacuity.input.frames MemoryPremises.protectedHomes obstacleStoreAddress 1 :=
  ⟨by decide +kernel,public_shaped_store_safe,public_shaped_store_not_framed⟩

#print axioms safe_shape_need_not_protect_homes
end SDscan.Split.Quote
