import Layout.Dscan.SliceA.Contract
import SClean.PoolBytes

/-! [inferred] Both canonical pools contain the same declared 309 bytes.
The suffix's padding never enlarges this domain.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind translated bytes and ghosts to actual entry regions.
-/
namespace Layout.Dscan.SliceA
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def thresholdRegion (base : Addr) : Region :=
  ⟨SClean.PoolBytes.threshold.name,.constant,base,309,
    SClean.PoolBytes.threshold.alignment,false⟩

theorem old_code {c : Candidate} (checked : check c = true) : c.map.oldCodeWords = 4423 := by
  simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
  exact checked.1.1.1

theorem old_found (a : EntryInput) (base : Nat) :
    (input a base).pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,(input a base).imageBase+24108⟩ := rfl

theorem new_found {c : Candidate} (checked : check c = true) (e : Entry c) :
    e.a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,e.a.imageBase+BitVec.ofNat 64 (newPoolOffset c)⟩ := by
  rw [e.artifact.pools]
  change (oldImage.toArtifact.poolOffsets.map (fun pool =>
    (⟨pool.name,e.a.imageBase+BitVec.ofNat 64
      (4*c.map.newCodeWords+(pool.offset-4*c.map.oldCodeWords))⟩ : PoolPlacement))).find?
      (·.name == SClean.PoolBytes.threshold.name) = _
  rw [old_code checked]
  rfl

theorem threshold_member (a : EntryInput) (base : Addr)
    (found : a.pools.find? (·.name == SClean.PoolBytes.threshold.name) =
      some ⟨SClean.PoolBytes.threshold.name,base⟩) :
    thresholdRegion base ∈ entryRegions lexerS3 a := by
  have constants : lexerS3.constants = [SClean.PoolBytes.threshold] := rfl
  have pool : thresholdRegion base ∈ poolRegions lexerS3 a := by
    simp only [poolRegions,constants,List.filterMap_cons,List.filterMap_nil,found,
      Option.map_some,thresholdRegion,SClean.PoolBytes.threshold_size,List.mem_cons,
      List.not_mem_nil,or_false]
  rw [SPromote.ShiftedRegions.split]
  exact List.mem_append_right _ (List.mem_cons_of_mem _ pool)

theorem pool_contains (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (base : Addr)
    (member : thresholdRegion base ∈ entryRegions lexerS3 a) (j : Nat) (bound : j < 309) :
    (thresholdRegion base).Contains (base+BitVec.ofNat 64 j) := by
  have nowrap := (contract.2.2.2.2.2.2.1 _ member).1
  change base.toNat+309 ≤ 2^64 at nowrap
  change base.toNat ≤ _ ∧ _ < base.toNat+309
  rw [Lower.add_toNat base j (by omega)]
  omega

theorem pool_initialized (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) (base : Addr)
    (member : thresholdRegion base ∈ entryRegions lexerS3 a) (j : Nat) (bound : j < 309) :
    entryInitialized lexerS3 a (base+BitVec.ofNat 64 j) = true := by
  apply List.any_eq_true.mpr
  refine ⟨thresholdRegion base,member,?_⟩
  simp only [thresholdRegion,Bool.not_false,Bool.true_and,Bool.and_eq_true,decide_eq_true_eq]
  exact pool_contains a memory contract base member j bound

theorem pool_bytes {c : Candidate} (checked : check c = true) (e : Entry c)
    (base : Nat) (space : Space e.a base e.initial) (j : Nat) (bound : j < 309) :
    (state e.a base e.initial).machine.mem
      ((input e.a base).imageBase+24108+BitVec.ofNat 64 j) =
    e.initial.machine.mem (e.a.imageBase+BitVec.ofNat 64 (newPoolOffset c)+BitVec.ofNat 64 j) := by
  have old := Contract.admitted e base space
  have target := SPromote.ContractMemory.machine e.a e.memory e.initial e.contract e.machine
  have size : j < SClean.PoolBytes.threshold.bytes.length := by
    rw [SClean.PoolBytes.threshold_size]; exact bound
  have left := SClean.PoolBytes.matched lexerS3 (input e.a base) _ old.2.2.2.2.2.2.2.2.2
    SClean.PoolBytes.threshold SClean.PoolBytes.threshold_member _ (old_found e.a base) j size
  have right := SClean.PoolBytes.matched lexerS3 e.a _ target.2.2.2.2.2.2.2.2.2
    SClean.PoolBytes.threshold SClean.PoolBytes.threshold_member _ (new_found checked e) j size
  exact left.trans right.symm

theorem pool_ghosts {c : Candidate} (checked : check c = true) (e : Entry c)
    (base : Nat) (space : Space e.a base e.initial) (j : Nat) (bound : j < 309) :
    (state e.a base e.initial).initialized
      ((input e.a base).imageBase+24108+BitVec.ofNat 64 j) =
    e.initial.initialized (e.a.imageBase+BitVec.ofNat 64 (newPoolOffset c)+BitVec.ofNat 64 j) := by
  change entryInitialized lexerS3 (input e.a base) _ = _
  have ghost : e.initial.initialized = entryInitialized lexerS3 e.a := e.machine.2.1
  rw [ghost]
  rw [pool_initialized (input e.a base) _ (Contract.admitted e base space) _
      (threshold_member _ _ (old_found e.a base)) j bound,
    pool_initialized e.a e.memory e.contract _ (threshold_member _ _ (new_found checked e)) j bound]

end Layout.Dscan.SliceA
