import SClean.Split.Safety.Provenance
import SClean.ThresholdContinuation
import SClean.PoolLoadSafety
import SClean.PoolRead
import SClean.PoolGeometry

/-!
[inferred] Pool relocation consumes a semantic source extent or a real guard
bound. The symbolic address-shape Boolean contributes only the shared offset.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — require bounded initialized pool reads at their relocated addresses.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Expressions Interpretation
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem relocated_pool_read (a : EntryInput) (target : FragmentV1Machine.State)
    (environment : Environment) (sourcePool targetPool : Addr) (left right : Term)
    (bases : PoolValues.Bases environment sourcePool targetPool)
    (shape : Symbolic.poolAddress left right = true)
    (sourceInside : sourcePool.toNat ≤ (left.eval environment).toNat ∧
      (left.eval environment).toNat < sourcePool.toNat+309)
    (regions : target.entry.regions = entryRegions lexerS3 a)
    (pools : poolRegions lexerS3 a = [⟨"$threshold",.constant,targetPool,309,1,false⟩])
    (nowrap : targetPool.toNat+309 ≤ 2^64)
    (initialized : ∀ byte, byte < 309 → target.initialized (targetPool+BitVec.ofNat 64 byte) = true) :
    FragmentV1Machine.AccessAllowed target ⟨true,right.eval environment,1⟩ := by
  obtain ⟨offset,sourceAddress,targetAddress⟩ :=
    PoolValues.address environment sourcePool targetPool left right bases shape
  rw [sourceAddress] at sourceInside
  rw [targetAddress]
  exact PoolLoadSafety.byte a target targetPool offset regions pools nowrap initialized
    (PoolRead.offset_bound sourcePool offset sourceInside)

theorem target_pool_read (run : Run) (target : FragmentV1Machine.State) (offset : Addr)
    (entry : target.entry = run.target.entry)
    (initialized : ∀ byte, byte < 309 →
      target.initialized (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 byte) = true)
    (bound : offset.toNat < 309) :
    FragmentV1Machine.AccessAllowed target
      ⟨true,run.a.imageBase+BitVec.ofNat 64 24108+offset,1⟩ := by
  have initial := Boundary.initial run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space
  have regions : target.entry.regions = entryRegions lexerS3 run.a := by
    rw [entry]
    exact initial.targetRegions
  exact PoolLoadSafety.byte run.a target _ offset regions (PoolGeometry.clean_pools _ _ run.entry)
    initial.targetPoolNoWrap initialized bound

theorem guarded_offset (source : Arm64.State)
    (fallthrough : (Arm64.exec (.compareBranch .x64 false 0 36)
      (Lower.execList (ThresholdGuard.code 9 309) source)).pc =
      (Lower.execList (ThresholdGuard.code 9 309) source).pc+4) :
    ((Lower.execList ThresholdContinuation.addressCode
      (Arm64.exec (.compareBranch .x64 false 0 36)
        (Lower.execList (ThresholdGuard.code 9 309) source))).x 9).toNat < 309 :=
  ThresholdContinuation.bound source fallthrough

end SClean.Split.Safety
