import SClean.PoolBytes
import SClean.LocalAccess

/-!
[inferred] A relocated heap agrees on the six ordinary entry regions and on
corresponding canonical-pool bytes. Scalar cells retain identity; access-log
metadata is deliberately checked per transition rather than compared as data.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — state and instantiate the non-global memory relation for IR replay.
-/
namespace SClean.RelocatedHeap
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

structure Related (a : EntryInput) (sourcePool targetPool : Addr) (source target : State) : Prop where
  cells : source.cells = target.cells
  nextCell : source.nextCell = target.nextCell
  publicBytes : RegionMemory.EqualOn (RegionMemory.Public lexerS3 a) source target
  sourceNoWrap : sourcePool.toNat+309 ≤ 2^64
  targetNoWrap : targetPool.toNat+309 ≤ 2^64
  sourceInit : ∀ i, i < 309 → initializedRange source (sourcePool+BitVec.ofNat 64 i) 1 = true
  targetInit : ∀ i, i < 309 → initializedRange target (targetPool+BitVec.ofNat 64 i) 1 = true
  poolBytes : ∀ i, i < 309 → source.mem (sourcePool+BitVec.ofNat 64 i) = target.mem (targetPool+BitVec.ofNat 64 i)

theorem access_facts (a : EntryInput) (sourcePool targetPool : Addr) (source : Config) (target : State)
    (program : ProgramContract lexerS3)
    (pools : poolRegions lexerS3 a = [⟨"$threshold",.constant,sourcePool,309,1,false⟩])
    (origins : BufferDescriptors.ConfigShapes (fun descriptor => ∃ original ∈ entryBuffers lexerS3 a, descriptor = BufferDescriptors.shape original) source)
    (related : Related a sourcePool targetPool source.state target) :
    LocalAccess.Facts (fun _ => targetPool) lexerS3 a source.frame source.state target := by
  refine ⟨program,related.cells,related.publicBytes,?_,?_⟩
  · intro b member
    exact DescriptorGeometry.current lexerS3 program a source origins b member
  · intro b member role
    obtain ⟨region,base,length,layout⟩ := PoolGeometry.lexer_constant a source sourcePool pools origins b member role
    refine ⟨layout,length,?_,related.targetNoWrap,?_,related.targetInit,?_⟩
    · rw [base]; exact related.sourceNoWrap
    · rw [base]; exact related.sourceInit
    · rw [base]; exact related.poolBytes

theorem readonly_initialized (p : Program) (a : EntryInput) (region : Region)
    (member : region ∈ entryRegions p a) (readonly : region.writable = false) (address : Addr) (inside : region.Contains address) :
    entryInitialized p a address = true := by
  apply List.any_eq_true.mpr
  refine ⟨region,member,?_⟩
  simp only [readonly,Bool.not_false,Bool.true_and,Bool.and_eq_true,decide_eq_true_eq]
  exact inside

theorem pool_initialized (a : EntryInput) (pool : Addr) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (pools : poolRegions lexerS3 a = [⟨"$threshold",.constant,pool,309,1,false⟩]) (i : Nat) (bound : i < 309) :
    initializedRange (Lexer.RootSplit.Init.state a memory) (pool+BitVec.ofNat 64 i) 1 = true := by
  let region : Region := ⟨"$threshold",.constant,pool,309,1,false⟩
  have member : region ∈ entryRegions lexerS3 a := by rw [SPromote.ShiftedRegions.split,pools]; simp [region]
  have nowrap := (contract.2.2.2.2.2.2.1 region member).1
  have inside := RegionMemory.region_range region pool 309 nowrap (by exact Nat.le_refl _) (by exact Nat.le_refl _) i bound
  have initialized := readonly_initialized lexerS3 a region member rfl _ inside
  simpa only [initializedRange,List.range_one,List.all_cons,List.all_nil,Bool.and_true,BitVec.ofNat_zero,BitVec.add_zero,Lexer.RootSplit.Init.state] using initialized

#print axioms access_facts
#print axioms pool_initialized
end SClean.RelocatedHeap
