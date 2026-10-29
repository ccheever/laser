import STune.Split.Safety.ReadProvenance
import STune.Split.Safety.MemoryFacts

/-! [inferred] Translate read provenance to the exact demanded-byte domain.
An indexed target can read an address-taken word through a different base;
its actual address and the direct semantic demand check identify the cell.
-- @ref LLP 0002.003#34-producers — prove both interpretations of retained load names.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem taken_bound (cell : Nat) (member : cell ∈ SClean.Demand.proposal.taken) : cell+8 ≤ 25904 := by
  have original : cell ∈ SPromote.Context.proposal.taken := SClean.BorrowedReadSound.byte_offsets ▸ member
  obtain ⟨slot,same,_fixed,_nonlink⟩ := SPromote.BorrowedFacts.slot cell original
  rw [same]
  have := slot.isLt
  omega

theorem load_memory_cell (a : EntryInput) (live out : List Nat) (target : Arm64.State)
    (destination base : Reg) (mode : Address) (cell : Nat)
    (taken : cell ∈ SClean.Demand.proposal.taken)
    (demanded : destination.toNat ∈ out)
    (checked : Live.loadMemory .x destination base mode out live = true)
    (frame : target.x 6 = a.frames)
    (address : (Arm64.address target base mode).1 = a.frames+BitVec.ofNat 64 cell) : cell ∈ live := by
  unfold Live.loadMemory at checked
  rw [if_pos demanded,if_pos rfl] at checked
  by_cases direct : base = 6
  · rw [if_pos direct] at checked
    subst base
    cases mode with
    | offset offset =>
      have member : offset.toNat ∈ live := of_decide_eq_true checked
      change target.x 6+offset = a.frames+BitVec.ofNat 64 cell at address
      rw [frame] at address
      have same : offset = BitVec.ofNat 64 cell := by bv_omega
      have bounded := taken_bound cell taken
      have numeric := congrArg BitVec.toNat same
      rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at numeric
      exact numeric ▸ member
    | reg _ _ _ | pre _ | post _ => exact subset_sound _ _ checked cell taken
  · rw [if_neg direct] at checked
    exact subset_sound _ _ checked cell taken

theorem read_of_class (run : Run) (live out : List Nat) (source target : FragmentV1Machine.State)
    (heap : Heap run live source target) (size : Size) (sourceAddress : Addr) (destination base : Reg) (mode : Address)
    (classified : ReadClass run.a sourceAddress size.bytes)
    (address : sourceAddress = (Arm64.address target.machine base mode).1)
    (demanded : destination.toNat ∈ out)
    (checked : Live.loadMemory size destination base mode out live = true) :
    source.machine.mem.readLE sourceAddress size.bytes =
      target.machine.mem.readLE (Arm64.address target.machine base mode).1 size.bytes := by
  rw [←address]
  apply heap_read run live source target heap sourceAddress size.bytes
  cases classified with
  | visible footprint => exact fun byte bound => Or.inl (footprint byte bound)
  | pool width cell bound equal =>
    intro byte byteBound
    have zero : byte = 0 := by rw [width] at byteBound; omega
    subst byte
    exact Or.inr (Or.inl ⟨cell,bound,by simpa using equal⟩)
  | word width cell member equal =>
    have sizeEq : size = .x := by cases size <;> simp_all [Size.bytes]
    subst size
    have cellLive := load_memory_cell run.a live out target.machine destination base mode cell member demanded checked heap.targetBase
      (address.symm.trans equal)
    intro byte bound
    exact Or.inr (Or.inr ⟨cell,cellLive,byte,bound,by rw [equal,BitVec.add_assoc,←BitVec.ofNat_add]⟩)

theorem direct_read (run : Run) (cursor : Cursor) (source target : FragmentV1Machine.State)
    (heap : Heap run cursor.demand.memoryLive source target)
    (size : Size) (sourceDestination : Reg) (offset : Addr) (targetDestination targetBase : Reg) (targetMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory true size sourceDestination 6 (.offset offset)))
    (selected : Local.targetOption cursor.index = some (.memory true size targetDestination targetBase targetMode))
    (demanded : targetDestination.toNat ∈ cursor.demand.targetOut) :
    source.machine.mem.readLE (Arm64.address source.machine 6 (.offset offset)).1 size.bytes =
      target.machine.mem.readLE (Arm64.address target.machine targetBase targetMode).1 size.bytes := by
  obtain ⟨rfl,_aligned,_bound⟩ := source_frame cursor true size sourceDestination offset actual
  obtain ⟨rfl,rfl⟩ := frame_target cursor true .x sourceDestination offset actual true .x targetDestination targetBase targetMode selected
  have checked := cursor.target_live
  rw [selected] at checked
  have memory := load_memory .x targetDestination 6 (.offset offset) _ _ _ _ checked
  have member : offset.toNat ∈ cursor.demand.memoryLive := by
    simpa only [Live.loadMemory,if_pos demanded,↓reduceIte,decide_eq_true_eq] using memory
  have left : (Arm64.address source.machine 6 (.offset offset)).1 = run.a.frames+offset := by
    change source.machine.x 6+offset = _
    rw [heap.sourceBase]
  have right : (Arm64.address target.machine 6 (.offset offset)).1 = run.a.frames+offset := by
    change target.machine.x 6+offset = _
    rw [heap.targetBase]
  rw [left,right]
  apply heap_read run _ source target heap _ 8
  intro byte bound
  exact Or.inr (Or.inr ⟨offset.toNat,member,byte,bound,by
    rw [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]⟩)

end STune.Split.Safety
