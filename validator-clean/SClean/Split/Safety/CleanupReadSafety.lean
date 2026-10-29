import SClean.Split.Safety.AccessFacts
import SClean.Split.Safety.CleanupHeapStep
import SClean.Split.Safety.PoolPolicyComplete

/-!
[inferred] Actual retained reads use either a common caller-region witness
and ghost equality or the separately bounded relocated canonical pool.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge actual target read permission without assuming a safe target path.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source

theorem cleanup_common_load_allowed (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (facts : AccessFacts run index source)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (notPool : index ≠ 4996) (address : source.machine.x base = target.machine.x base)
    (sourceSafe : ∀ event ∈ Lower.accesses (Position.source index) source.machine, AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target.machine,
      AccessAllowed target event := by
  intro event member
  rw [SPromote.MemoryResources.accesses,List.mem_singleton] at member
  subst event
  rw [←address]
  have sourceMember : (⟨true,source.machine.x base+offset,size.bytes⟩ : Lower.Access) ∈ Lower.accesses (Position.source index) source.machine := by
    rw [actual,SPromote.MemoryResources.accesses]
    exact List.mem_cons_self
  exact fixed_read_of_ghosts run.a source target _ rfl heap.targetRegions
    (facts.caller notPool _ sourceMember) (sourceSafe _ sourceMember) heap.ghosts

theorem cleanup_pool_load_allowed (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (facts : AccessFacts run index source)
    (destination base : Fin 31)
    (actual : Position.source index = .memory true .b (Recipe.reg destination) (Recipe.reg base) (.offset 0))
    (atPool : index = 4996) (values : Symbolic.Pair) (environment : Environment)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (shape : Symbolic.poolAddress (values.source base.val) (values.target base.val) = true)
    (sourceValue : (values.source base.val).eval environment = source.machine.x base)
    (targetValue : (values.target base.val).eval environment = target.machine.x base) :
    ∀ event ∈ Lower.accesses (.memory true .b (Recipe.reg destination) (Recipe.reg base) (.offset 0)) target.machine,
      AccessAllowed target event := by
  have baseZero := source_pool_base_register index .b destination base 0 actual atPool
  have initial := Boundary.initial run.a run.base run.memory run.target run.contract run.machine run.entry run.space
  have inside : (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat ≤ ((values.source base.val).eval environment).toNat ∧
      ((values.source base.val).eval environment).toNat < (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat+309 := by
    rw [sourceValue,baseZero]
    exact facts.pool atPool
  have allowed := relocated_pool_read run.a target environment _ _ _ _ bases shape inside heap.targetRegions
    (PoolGeometry.clean_pools run.a run.target run.entry) initial.targetPoolNoWrap heap.poolInitialized
  rw [targetValue] at allowed
  intro event member
  rw [SPromote.MemoryResources.accesses,List.mem_singleton] at member
  subst event
  simpa only [Arm64.Size.bytes,show target.machine.x base+(0 : Addr) = target.machine.x base by bv_decide] using allowed

theorem cleanup_private_load_allowed (run : Run) (source target : FragmentV1Machine.State) (heap : CleanupHeap run source target)
    (destination : Fin 31) (slot : Fin 3238)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine,
      AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (.memory true .x (Recipe.reg destination) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target.machine,
      AccessAllowed target event := by
  intro event member
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,SPromote.MemoryResources.accesses,List.mem_singleton] at member
  subst event
  apply PrivateLoadSafety.allowed run.a source target slot heap.sourceBase heap.targetBase heap.targetRegions run.entry.frameNoWrap
    (cleanup_frame_ghosts run source target heap)
  apply sourceSafe
  rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,SPromote.MemoryResources.accesses]
  exact List.mem_cons_self

end SClean.Split.Safety
