import S4Shape.V2.RootJoint.CallsReadEntry
import S4Shape.V2.RootJoint.PublicSource
import S4Shape.V2.Prep.RootClosed

-- @ref LLP 0002.003#118-s4-the-route — recover original input and initialized pool facts from the joint root's public-byte relation.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory
open S4Shape.Callee (CallSetup)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem root_pools (buffers : RootBuffers a c) : S4Shape.Callee.PoolsReady lexerS3 a c :=
  S4Shape.Callee.LiteWire.poolsReady_of_pool (RootSplit.IndentScan.root_pool buffers)

theorem paired_root_pools (buffers : RootBuffers a c) (pair : Stages.StatePair a stage c d) :
    S4Shape.Callee.PoolsReady shapeProgram a d := by
  intro pool member
  rw [constants_eq,Simple.threshold_constants] at member
  have eq : pool = Simple.thresholdPool := List.mem_singleton.mp member
  subst pool
  obtain ⟨placement,selected,descriptor,bytes⟩ := root_pools buffers Simple.thresholdPool (by rw [Simple.threshold_constants]; simp)
  let region : Region := ⟨Simple.thresholdPool.name,.constant,placement.base,Simple.thresholdPool.bytes.length,
    Simple.thresholdPool.alignment,false⟩
  have regionMember : region ∈ entryRegions lexerS3 a := List.mem_append_right _
    (List.mem_filterMap.mpr ⟨Simple.thresholdPool,by rw [Simple.threshold_constants]; simp,by
      simp only [selected,Option.map_some]; rfl⟩)
  have nowrap := (buffers.1.1.2.2.2.2.2.2.1 region regionMember).1
  refine ⟨placement,selected,?_,?_⟩
  · exact (pair.buffers "$threshold" (by simp)).symm.trans descriptor
  · intro j bound
    have visible : Public a (placement.base+BitVec.ofNat 64 j) :=
      ⟨region,regionMember,(by change BufferRole.constant ≠ .frames; decide),(by change "$threshold" ≠ "$image"; decide),Hoare.CoreRules.region_offset_contains region nowrap j bound⟩
    obtain ⟨memory,initialized⟩ := pair.memory _ visible
    exact ⟨memory ▸ (bytes j bound).1,initialized ▸ (bytes j bound).2⟩

theorem call_constants (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup shapeProgram vn d baseV)
    (source : S4Shape.Callee.PoolsReady lexerS3 a c) (target : S4Shape.Callee.PoolsReady shapeProgram a d) :
    ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name := by
  intro pool member
  have inVariant : pool ∈ shapeProgram.constants := by rw [constants_eq]; exact member
  obtain ⟨placement,selected,sourceDescriptor,_⟩ := source pool member
  obtain ⟨other,selected',targetDescriptor,_⟩ := target pool inVariant
  have eq : other = placement := Option.some.inj (selected'.symm.trans selected)
  subst other
  exact (frozen.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
    sourceDescriptor rfl).trans
    (variant.constant_buffer (buffer := ⟨pool.name,pool.name,.constant,placement.base,pool.bytes.length,"u8",false⟩)
      targetDescriptor rfl).symm

theorem call_public (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup shapeProgram vn d baseV)
    (pair : Stages.StatePair a stage c d) : PublicEqual (Public a) baseF baseV := by
  intro addr visible
  simpa only [frozen.memory.1,frozen.memory.2,variant.memory.1,variant.memory.2] using pair.memory addr visible

theorem call_same (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup shapeProgram vn d baseV)
    (pair : Stages.StatePair a stage c d) :
    FragmentV1Machine.SameCaller lexerS3 a a baseF.state.mem baseV.state.mem := by
  refine ⟨rfl,rfl,rfl,rfl,rfl,rfl,?_⟩
  intro region member addr inside
  rw [frozen.memory.1,variant.memory.1]
  exact (pair.memory addr (S4Shape.Callee.caller_region_public member inside)).1.symm

#print axioms paired_root_pools
#print axioms call_constants
end S4Shape.V2.RootJoint
