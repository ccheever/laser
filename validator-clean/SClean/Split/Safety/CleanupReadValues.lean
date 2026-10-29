import SClean.Split.Safety.CleanupReadSafety
import SClean.Split.Safety.CleanupValueRows
import SClean.Split.Safety.PoolPolicyRules

/-!
[inferred] A live retained load reads public equal bytes, a checked borrowed
private word, or equal bounded pool bytes. Dead load results need no payload
equality, although their actual accesses still need permission.
-- @ref LLP 0002.003#34-producers — justify the actual load payload before assigning its fresh symbolic name.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true
attribute [local irreducible] Position.source Demand.proposal

theorem cleanup_common_read_value (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (facts : AccessFacts run index source)
    (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (nextDemand : List Nat)
    (values : Symbolic.Pair) (environment : Environment)
    (related : JointRows.Related sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (actual : Position.source index = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30) (notPool : index ≠ 4996)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow nextDemand targetRow
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) = true)
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (borrowed : BorrowedReadCheck.row (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) targetRow.out values = true)
    (classified : SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      ⟨true,source.machine.x base+offset,size.bytes⟩)
    (demanded : destination.val ∈ targetRow.out) :
    LoadInterpretation.value source.machine size base offset = LoadInterpretation.value target.machine size base offset := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow nextDemand targetRow _ targetDemand
  have leftNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have rightNeeds := UnknownDemand.load (TargetEffects.row sourceRow targetRow effect) size destination base offset nonframe ordinary targetEffects
  have address := JointValues.register sourceRow.live targetRow.live values environment run.a.frames source.machine target.machine
    related base leftNeeds.1 rightNeeds.1 addressEqual
  rcases classified with data | ⟨bytes,cell,member,cellAddress⟩
  · have sourceMember : (⟨true,source.machine.x base+offset,size.bytes⟩ : Lower.Access) ∈ Lower.accesses (Position.source index) source.machine := by
      rw [actual,SPromote.MemoryResources.accesses]
      exact List.mem_cons_self
    have read := cleanup_data_read run source target heap _ (facts.caller notPool _ sourceMember) data
    unfold LoadInterpretation.value
    rw [←address]
    exact congrArg (BitVec.setWidth 64) read
  · have word : size = .x := by cases size <;> simp_all [Arm64.Size.bytes]
    subst size
    have demandMember : cell ∈ Demand.proposal.taken := by rw [BorrowedReadSound.byte_offsets]; exact member
    exact BorrowedReadRows.value sourceRow targetRow nextDemand values environment run.a.frames source.machine target.machine related
      destination base offset nonframe ordinary sourceEffects targetDemand demanded addressEqual borrowed cell demandMember cellAddress

theorem readLE_one (memory : Mem) (address : Addr) : memory.readLE address 1 = memory address := by
  have byte := Showcase.readLE_byte memory address 1 0 (by decide)
  change (memory.readLE address 1).extractLsb' 0 (8*1) = memory (address+BitVec.ofNat 64 0) at byte
  rw [show address+BitVec.ofNat 64 0 = address by bv_decide] at byte
  simpa only [BitVec.extractLsb'_eq_self] using byte

theorem byte_load_value (source : Arm64.State) (base : Fin 31) :
    LoadInterpretation.value source .b base 0 = (source.mem (source.x base)).setWidth 64 := by
  unfold LoadInterpretation.value
  rw [show source.x base+(0 : Addr) = source.x base by bv_decide]
  change (source.mem.readLE (source.x base) 1).setWidth 64 = _
  rw [readLE_one]

theorem cleanup_pool_read_value (run : Run) (index : Nat) (source target : FragmentV1Machine.State)
    (heap : CleanupHeap run source target) (facts : AccessFacts run index source) (destination base : Fin 31)
    (actual : Position.source index = .memory true .b (Recipe.reg destination) (Recipe.reg base) (.offset 0))
    (atPool : index = 4996) (values : Symbolic.Pair) (environment : Environment)
    (bases : PoolValues.Bases environment (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940) (run.a.imageBase+BitVec.ofNat 64 24108))
    (shape : Symbolic.poolAddress (values.source base.val) (values.target base.val) = true)
    (sourceValue : (values.source base.val).eval environment = source.machine.x base)
    (targetValue : (values.target base.val).eval environment = target.machine.x base) :
    LoadInterpretation.value source.machine .b base 0 = LoadInterpretation.value target.machine .b base 0 := by
  have baseZero := source_pool_base_register index .b destination base 0 actual atPool
  have inside : (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat ≤ ((values.source base.val).eval environment).toNat ∧
      ((values.source base.val).eval environment).toNat < (BitVec.ofNat 64 run.base+BitVec.ofNat 64 35940).toNat+309 := by
    rw [sourceValue,baseZero]
    exact facts.pool atPool
  have equal := PoolRead.byte environment _ _ _ _ source.machine.mem target.machine.mem bases shape inside heap.pool
  rw [sourceValue,targetValue] at equal
  rw [byte_load_value,byte_load_value,equal]

end SClean.Split.Safety
