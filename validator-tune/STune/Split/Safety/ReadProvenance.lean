import STune.Split.Safety.Demand
import STune.Split.Safety.Heap
import STune.Split.Safety.Projection

/-! [inferred] Fresh load names require a real memory interpretation. The
closed clean traversal supplies universally admitted promoted replicas. A
common address is caller data, an address-taken private word, or the identical
literal pool tail; it cannot silently name unrelated compacted code.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover actual retained-read provenance.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks
  SClean.Position.source SClean.Position.target SClean.Position.kept SClean.Position.point

inductive ReadClass (a : EntryInput) (address : Addr) (bytes : Nat) : Prop where
  | visible : (∀ byte, byte < bytes → SClean.MachineMemory.Visible a (address+BitVec.ofNat 64 byte)) → ReadClass a address bytes
  | word : bytes = 8 → ∀ offset ∈ SClean.Demand.proposal.taken,
      address = a.frames+BitVec.ofNat 64 offset → ReadClass a address bytes
  | pool : bytes = 1 → ∀ offset, offset < 312 →
      address = a.imageBase+BitVec.ofNat 64 (24108+offset) → ReadClass a address bytes

theorem clean_memory_source (index : Nat) (bound : index < 8985) (load : Bool) (size : Size)
    (rt rn : Reg) (offset : Addr) (nonframe : rn ≠ 6)
    (actual : Local.sourceOption index = some (.memory load size rt rn (.offset offset))) :
    SClean.Position.source index = .memory load size rt rn (.offset offset) := by
  have checked := Forms.checked index bound
  unfold Forms.site at checked
  rw [actual] at checked
  simp only [if_neg nonframe,Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.2.1

theorem old_read_shape (cursor : Cursor) (size : Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (scalar : size ≠ .q)
    (source : SClean.Position.source cursor.index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (selected : Local.sourceOption cursor.index = some (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (result : SClean.Symbolic.Pair)
    (checked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some result) :
    SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true ∨
    (size = .b ∧ offset = 0 ∧ SClean.Symbolic.poolAddress ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) := by
  have selected' : SClean.Split.Control.selected cursor.index = some (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) := selected
  rw [source,selected'] at checked
  dsimp only [SClean.Symbolic.step] at checked
  rw [if_neg (SClean.Split.Control.reg_nonframe rn nonframe)] at checked
  simp only [Recipe.reg_toNat,rt.isLt,rn.isLt,true_and,↓reduceIte] at checked
  rw [if_pos scalar] at checked
  split at checked
  · rename_i readShape
    rcases Bool.or_eq_true_iff.mp readShape with equal | pool
    · exact Or.inl equal
    · simp only [Bool.and_eq_true,Bool.true_and,decide_eq_true_eq] at pool
      exact Or.inr ⟨pool.1.1,pool.1.2,pool.2⟩
  · contradiction

theorem ordinary_read_class (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (size : Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (raw : SClean.Position.source cursor.index = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (selected : Local.sourceOption cursor.index = some (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (addressEqual : SClean.Symbolic.same ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) :
    ReadClass old.a (source.machine.x rn+offset) size.bytes := by
  have sourceValid := cursor.source_valid
  rw [raw] at sourceValid
  have targetDemand := cursor.target_checked
  change SClean.TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow (Local.sourceOption cursor.index) = true at targetDemand
  rw [selected] at targetDemand
  obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have sourceNeeds := SClean.UnknownDemand.load cursor.row size rt rn offset nonframe ordinary sourceValid.checked
  have targetNeeds := SClean.UnknownDemand.load (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
    size rt rn offset nonframe ordinary targetEffects
  have address : ∀ placement, (sources placement).machine.x rn = source.machine.x rn := by
    intro placement
    obtain ⟨environment,related,_bases⟩ := invariant.meaning placement
    exact SClean.JointValues.register cursor.row.live cursor.targetRow.live (SClean.Tables.interpret cursor.before) environment
      old.a.frames (sources placement).machine source.machine related rn sourceNeeds.1 targetNeeds.1 addressEqual
  have input := SClean.Split.Control.memory_input old cursor sources source invariant true size rt rn offset nonframe raw
  let anchor : SClean.Split.Control.Placement old := ⟨old.base,old.space⟩
  rcases input.2 anchor with data | ⟨width,cell,member,cellAddress⟩
  · have positive : 0 < size.bytes := by cases size <;> decide
    have outside := (data 0 positive).1
    have outsideCommon : ¬(old.a.frames.toNat ≤ (source.machine.x rn+offset).toNat ∧
        (source.machine.x rn+offset).toNat < old.a.frames.toNat+25904) := by
      have zero : (sources anchor).machine.x rn+offset+BitVec.ofNat 64 0 = source.machine.x rn+offset := by rw [address anchor]; bv_omega
      rw [zero] at outside
      exact outside
    have allowed : ∀ placement, AccessAllowed (sources placement) ⟨true,source.machine.x rn+offset,size.bytes⟩ := by
      intro placement
      rw [←address placement]
      exact input.1 placement
    obtain ⟨region,member,lower,upper⟩ := SClean.Split.Control.common_region old sources _ size.bytes positive invariant.heap.sourceRegions allowed
    exact .visible (SClean.Split.Control.region_visible old region member _ size.bytes positive lower upper outsideCommon)
  · apply ReadClass.word width cell
    · rw [SClean.BorrowedReadSound.byte_offsets]
      exact member
    · rw [address anchor] at cellAddress
      exact cellAddress

theorem pool_read_class (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (rt rn : Fin 31) (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (raw : SClean.Position.source cursor.index = .memory true .b (Recipe.reg rt) (Recipe.reg rn) (.offset 0))
    (selected : Local.sourceOption cursor.index = some (.memory true .b (Recipe.reg rt) (Recipe.reg rn) (.offset 0)))
    (shape : SClean.Symbolic.poolAddress ((SClean.Tables.interpret cursor.before).source rn.val)
      ((SClean.Tables.interpret cursor.before).target rn.val) = true) :
    ReadClass old.a (source.machine.x rn+0) 1 := by
  have sourceValid := cursor.source_valid
  rw [raw] at sourceValid
  have targetDemand := cursor.target_checked
  change SClean.TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow (Local.sourceOption cursor.index) = true at targetDemand
  rw [selected] at targetDemand
  obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have sourceNeeds := SClean.UnknownDemand.load cursor.row .b rt rn 0 nonframe ordinary sourceValid.checked
  have targetNeeds := SClean.UnknownDemand.load (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
    .b rt rn 0 nonframe ordinary targetEffects
  let delta : Addr := source.machine.x rn-(old.a.imageBase+BitVec.ofNat 64 24108)
  have address : ∀ placement, (sources placement).machine.x rn = BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+delta := by
    intro placement
    obtain ⟨environment,related,bases⟩ := invariant.meaning placement
    obtain ⟨offset,left,right⟩ := SClean.PoolValues.address environment _ _ _ _ bases shape
    have first := SClean.Split.Control.register_term _ _ environment old.a.frames (sources placement).machine rn related.1 (Or.inl sourceNeeds.1)
    have second := SClean.Split.Control.register_term _ _ environment old.a.frames source.machine rn related.2 (Or.inl targetNeeds.1)
    rw [first] at left
    rw [second] at right
    dsimp only [delta]
    bv_omega
  have input := SClean.Split.Control.memory_input old cursor sources source invariant true .b rt rn 0 nonframe raw
  have allowed : ∀ placement, AccessAllowed (sources placement)
      ⟨true,BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+delta,1⟩ := by
    intro placement
    rw [←address placement]
    simpa [Size.bytes] using input.1 placement
  have scope : ∀ placement : SClean.Split.Control.Placement old,
      SPromote.AccessClass.Classified old.a.frames (BitVec.ofNat 64 placement.val) SPromote.Context.proposal.taken
        ⟨true,BitVec.ofNat 64 placement.val+BitVec.ofNat 64 35940+delta,1⟩ := by
    intro placement
    rw [←address placement]
    simpa [Size.bytes] using input.2 placement
  have bound := SClean.Split.Control.pool_offset_bound old sources delta invariant.heap.sourceRegions allowed scope
  apply ReadClass.pool rfl delta.toNat bound
  rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  dsimp only [delta]
  bv_omega

theorem indirect_read_class (old : SClean.Split.Run) (cursor : Cursor)
    (sources : SClean.Split.Control.Placement old → FragmentV1Machine.State) (source : FragmentV1Machine.State)
    (invariant : SClean.Split.Control.RowInvariant old cursor sources source)
    (size : Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) (scalar : size ≠ .q)
    (selected : Local.sourceOption cursor.index = some (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (result : SClean.Symbolic.Pair)
    (checked : SClean.Symbolic.step cursor.index cursor.row.out (SClean.Position.source cursor.index)
      (SClean.Split.Control.selected cursor.index) (SClean.Tables.interpret cursor.before) = some result) :
    ReadClass old.a (source.machine.x rn+offset) size.bytes := by
  have raw := clean_memory_source cursor.index cursor.bounds.2.2 true size (Recipe.reg rt) (Recipe.reg rn) offset
    (SClean.Split.Control.reg_nonframe rn nonframe) selected
  have ordinary := SClean.Split.Control.memory_ordinary cursor true size rt rn offset nonframe raw
  rcases old_read_shape cursor size rt rn offset nonframe scalar raw selected result checked with equal | ⟨rfl,rfl,pool⟩
  · exact ordinary_read_class old cursor sources source invariant size rt rn offset nonframe ordinary raw selected equal
  · exact pool_read_class old cursor sources source invariant rt rn nonframe ordinary raw selected pool

end STune.Split.Safety
