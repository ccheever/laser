import SClean.Split.Control.Invariant
import SClean.BorrowedReadRows
import SClean.PoolValues
import SClean.JointLoad

/-!
[inferred] The ordinary and relocated-pool cases establish real retained
read equality for the reference family. Borrowed words use the independent
checked private-word demands; public reads use fresh-placement provenance.
-- @ref LLP 0002.003#34-producers — give fresh load names their actual shared value before interpreting control predicates.
-/
namespace SClean.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal SPromote.Context.proposal SPromote.Target.bundle bundle

theorem register_term (tracked : Nat → Prop) (values : Nat → Term) (environment : Environment)
    (frame : Addr) (state : Arm64.State) (register : Fin 31)
    (holds : Represents tracked values environment frame state) (member : tracked register.val) :
    (values register.val).eval environment = state.x register := by
  have actual := holds register.val member (by simp [valid,SPromote.WordView.valid,register.isLt])
  simpa only [Interpretation.view,show register.val ≠ 33 by have := register.isLt; omega,
    ↓reduceIte,SPromote.WordView.view,register.isLt,↓reduceDIte] using actual

theorem Heap.pool {run sources target} (heap : Heap run sources target) :
    ∀ placement, ∀ i, i < 312 →
      (sources placement).machine.mem (BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+BitVec.ofNat 64 i) =
        target.machine.mem (run.a.imageBase+BitVec.ofNat 64 24108+BitVec.ofNat 64 i) := by
  intro placement
  have left := (heap.sourceRuntime placement).placed
  have right := heap.targetRuntime.placed
  have sourceBase : (sources placement).entry.input.imageBase = BitVec.ofNat 64 placement.val := by
    rw [(heap.certified placement).1]
    rfl
  have targetBase : target.entry.input.imageBase = run.a.imageBase := by
    rw [heap.targetEntry,run.entry.canonical]
    rfl
  rw [sourceBase] at left
  rw [targetBase] at right
  exact placed_pool_tail _ _ _ _ left right

theorem ordinary_load_reads (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (values : Symbolic.Pair) (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (scalar : size ≠ .q) (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) = true)
    (addressEqual : Symbolic.same (values.source base.val) (values.target base.val) = true)
    (borrowed : BorrowedReadCheck.row (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
      (some (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))) targetRow.out values = true)
    (allowed : ∀ placement, FragmentV1Machine.AccessAllowed (sources placement)
      ⟨true,(sources placement).machine.x base+offset,size.bytes⟩)
    (scope : ∀ placement, SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken ⟨true,(sources placement).machine.x base+offset,size.bytes⟩)
    (demanded : destination.val ∈ targetRow.out) :
    ∀ placement, LoadInterpretation.value (sources placement).machine size base offset =
      LoadInterpretation.value target.machine size base offset := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow next targetRow _ targetDemand
  have sourceNeeds := UnknownDemand.load sourceRow size destination base offset nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.load (TargetEffects.row sourceRow targetRow effect)
    size destination base offset nonframe ordinary targetEffects
  have address : ∀ placement, (sources placement).machine.x base = target.machine.x base := by
    intro placement
    obtain ⟨environment,related,_bases⟩ := meaning placement
    exact JointValues.register sourceRow.live targetRow.live values environment run.a.frames
      (sources placement).machine target.machine related base sourceNeeds.1 targetNeeds.1 addressEqual
  let anchor : Placement run := ⟨run.base,run.space⟩
  rcases scope anchor with dataBytes | privateWord
  · have positive : 0 < size.bytes := by cases size <;> decide
    have outside := (dataBytes 0 positive).1
    have outsideCommon : ¬ (run.a.frames.toNat ≤ (target.machine.x base+offset).toNat ∧
        (target.machine.x base+offset).toNat < run.a.frames.toNat+25904) := by
      have zeroAddress : (sources anchor).machine.x base+offset+BitVec.ofNat 64 0 = target.machine.x base+offset := by
        rw [address anchor]
        bv_omega
      rw [zeroAddress] at outside
      exact outside
    have commonAllowed : ∀ placement, FragmentV1Machine.AccessAllowed (sources placement)
        ⟨true,target.machine.x base+offset,size.bytes⟩ := by
      intro placement
      have one := allowed placement
      rw [address placement] at one
      exact one
    have reads := common_read run sources target (target.machine.x base+offset) size.bytes positive
      heap.sourceRegions commonAllowed outsideCommon heap.memory
    intro placement
    unfold LoadInterpretation.value
    rw [address placement,reads placement]
  · obtain ⟨width,cell,member,sourceAddress⟩ := privateWord
    have sizeEq : size = .x := by
      change size.bytes = 8 at width
      cases size <;> simp only [Arm64.Size.bytes] at width <;> first | rfl | omega
    subst size
    have targetAddress : target.machine.x base+offset = run.a.frames+BitVec.ofNat 64 cell := by
      rw [address anchor] at sourceAddress
      exact sourceAddress
    intro placement
    obtain ⟨environment,related,_bases⟩ := meaning placement
    apply BorrowedReadRows.value sourceRow targetRow next values environment run.a.frames
      (sources placement).machine target.machine related destination base offset nonframe ordinary
      sourceEffects targetDemand demanded addressEqual borrowed cell
    · rw [BorrowedReadSound.byte_offsets]
      exact member
    · rw [address placement]
      exact targetAddress

theorem pool_load_reads (run : Run) (sources : Placement run → FragmentV1Machine.State)
    (target : FragmentV1Machine.State) (heap : Heap run sources target)
    (sourceRow : Demand.Row) (targetRow : TargetDemand.Row) (next : List Nat)
    (values : Symbolic.Pair) (meaning : Meaning run sourceRow.live targetRow.live values sources target)
    (destination base : Fin 31) (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30)
    (sourceEffects : DemandSound.CheckedEffects sourceRow (.memory true .b (Recipe.reg destination) (Recipe.reg base) (.offset 0)))
    (targetDemand : TargetDemand.rowCheck sourceRow next targetRow
      (some (.memory true .b (Recipe.reg destination) (Recipe.reg base) (.offset 0))) = true)
    (poolNames : Symbolic.poolAddress (values.source base.val) (values.target base.val) = true)
    (allowed : ∀ placement, FragmentV1Machine.AccessAllowed (sources placement)
      ⟨true,(sources placement).machine.x base,1⟩)
    (scope : ∀ placement, SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken ⟨true,(sources placement).machine.x base,1⟩) :
    ∀ placement, LoadInterpretation.value (sources placement).machine .b base 0 =
      LoadInterpretation.value target.machine .b base 0 := by
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked sourceRow next targetRow _ targetDemand
  have sourceNeeds := UnknownDemand.load sourceRow .b destination base 0 nonframe ordinary sourceEffects
  have targetNeeds := UnknownDemand.load (TargetEffects.row sourceRow targetRow effect)
    .b destination base 0 nonframe ordinary targetEffects
  let offset : Addr := target.machine.x base-(run.a.imageBase+BitVec.ofNat 64 24108)
  have sourceAddress : ∀ placement, (sources placement).machine.x base =
      BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset := by
    intro placement
    obtain ⟨environment,related,bases⟩ := meaning placement
    obtain ⟨delta,left,right⟩ := PoolValues.address environment _ _ _ _ bases poolNames
    have sourceValue := register_term _ _ environment run.a.frames (sources placement).machine base related.1 (Or.inl sourceNeeds.1)
    have targetValue := register_term _ _ environment run.a.frames target.machine base related.2 (Or.inl targetNeeds.1)
    rw [sourceValue] at left
    rw [targetValue] at right
    dsimp only [offset]
    bv_omega
  have sourceAllowed : ∀ placement, FragmentV1Machine.AccessAllowed (sources placement)
      ⟨true,BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset,1⟩ := by
    intro placement
    rw [←sourceAddress placement]
    exact allowed placement
  have sourceScope : ∀ placement : Placement run, SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 placement.val)
      SPromote.Context.proposal.taken ⟨true,BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+offset,1⟩ := by
    intro placement
    rw [←sourceAddress placement]
    exact scope placement
  have bound := pool_offset_bound run sources offset heap.sourceRegions sourceAllowed sourceScope
  have targetAddress : target.machine.x base = run.a.imageBase+BitVec.ofNat 64 24108+offset := by
    dsimp only [offset]
    bv_omega
  intro placement
  have equal := heap.pool placement offset.toNat bound
  rw [BitVec.ofNat_toNat,BitVec.setWidth_eq,←sourceAddress placement,←targetAddress] at equal
  have sourceByte : (sources placement).machine.mem.readLE ((sources placement).machine.x base) 1 =
      (sources placement).machine.mem ((sources placement).machine.x base) := by
    have byte := Showcase.readLE_byte (sources placement).machine.mem ((sources placement).machine.x base) 1 0 (by decide)
    change ((sources placement).machine.mem.readLE ((sources placement).machine.x base) 1).extractLsb' 0 (8*1) =
      (sources placement).machine.mem ((sources placement).machine.x base+0#64) at byte
    simpa only [BitVec.extractLsb'_eq_self,BitVec.add_zero] using byte
  have targetByte : target.machine.mem.readLE (target.machine.x base) 1 = target.machine.mem (target.machine.x base) := by
    have byte := Showcase.readLE_byte target.machine.mem (target.machine.x base) 1 0 (by decide)
    change (target.machine.mem.readLE (target.machine.x base) 1).extractLsb' 0 (8*1) =
      target.machine.mem (target.machine.x base+0#64) at byte
    simpa only [BitVec.extractLsb'_eq_self,BitVec.add_zero] using byte
  unfold LoadInterpretation.value
  change ((sources placement).machine.mem.readLE ((sources placement).machine.x base+0#64) 1).setWidth 64 =
    (target.machine.mem.readLE (target.machine.x base+0#64) 1).setWidth 64
  rw [BitVec.add_zero,BitVec.add_zero,sourceByte,targetByte,equal]

#print axioms ordinary_load_reads
#print axioms pool_load_reads
end SClean.Split.Control
