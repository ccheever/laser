import SClean.Split.Memory.Invariant
import SClean.PoolBytes

/-!
[inferred] Every source prefix preserves the canonical pool because its
actual safe stores respect the readonly region. No projected safety is used.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain concrete source pool bytes at arbitrary prefixes.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pool_prefix (run : Run) (head tail : List Arm64.Instr)
    (split : run.instructions = head++tail) (byte : Nat) (bound : byte < 309) :
    (Word.execute head (ReferenceEntry.state run.a run.base run.target)).machine.mem
        (BitVec.ofNat 64 run.base+35940+BitVec.ofNat 64 byte) =
      run.target.machine.mem (run.a.imageBase+24108+BitVec.ofNat 64 byte) := by
  have safe := run.safe
  rw [split,Word.safe_append] at safe
  have contract := ReferenceContract.admitted run.a run.memory run.target
    run.contract run.machine run.entry run.space
  have compatible : Word.CompatibleRegions (ReferenceEntry.state run.a run.base run.target) :=
    contract.2.2.2.2.2.2.2.1
  let region := ReferenceContract.pool run.base
  have member : region ∈ entryRegions lexerS3 (ReferenceEntry.input run.a run.base) := by
    rw [ReferenceContract.split]
    simp [region]
  have nowrap := (contract.2.2.2.2.2.2.1 region member).1
  have inside := RegionMemory.region_range region region.base 309 nowrap
    (Nat.le_refl _) (Nat.le_refl _) byte bound
  have immutable := Word.execute_immutable head (ReferenceEntry.state run.a run.base run.target)
    compatible safe.1 region member rfl _ inside
  have actualContract := SPromote.ContractMemory.machine run.a run.memory run.target run.contract run.machine
  exact immutable.trans (PoolBytes.reference run.a run.base run.target.machine.mem _ run.target
    actualContract contract run.entry byte bound)

#print axioms pool_prefix
end SClean.Split.Memory.Source
