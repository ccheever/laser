import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.MetadataUpdate

/-!
[inferred] Transport the full data invariant through a memory destination,
including all aliases of the changed ancestor cell.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — result assignment updates cells and canonical memory together.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem cellShape_setCell (p : Program) (ir : Config) (cell : Nat) (value : Value)
    (shape : ControlContext.CellShape p ir) (bound : cell < ir.state.nextCell) :
    ControlContext.CellShape p (withCell ir cell value) := by
  obtain ⟨bounds, fresh, owners⟩ := shape
  refine ⟨bounds, ?_, owners⟩
  intro other otherBound
  have different : other ≠ cell := by change ir.state.nextCell ≤ other at otherBound; omega
  simpa only [withCell, State.setCell, different, ite_false] using fresh other otherBound

theorem pointer_slotSame (p : Program) (image : Image) (valid : AllocationValid p image.allocation)
    (a : EntryInput) (owner : FunctionFrame) (ownerMember : owner ∈ image.allocation.frames)
    (root : Home) (rootMember : root ∈ owner.homes) (direct : root.indirect = false)
    (s t : FragmentV1Machine.State) (same : SlotsExcept image.allocation a owner root s t)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (home : Home) (homeMember : home ∈ layout.homes) (indirect : home.indirect = true) :
    SlotSame s t (homeAddress a layout home) := by
  apply same layout member home.offset (home_is_slot layout home homeMember)
  by_cases equal : layout = owner
  · subst layout
    right
    intro offsets
    have homes := home_offset_unique p image.allocation valid owner ownerMember home root homeMember rootMember offsets
    have modes : home.indirect = false := homes ▸ direct
    rw [modes] at indirect
    cases indirect
  · exact Or.inl equal

theorem homeStorage_setCell (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr)
    (same : SlotsExcept image.allocation a owner.layout owner.home s t)
    (initialized : SlotInitialized t addr) (read : ty.read t.machine.mem addr = value)
    (bits : t.machine.mem.readLE addr 8 = valueBits value) :
    ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), ∀ layout ∈ image.allocation.frames,
      layout.function = frame.function → HomeStorage a layout t := by
  intro frame active layout member function home homeMember
  by_cases layouts : layout = owner.layout
  · subst layout
    by_cases homes : home = owner.home
    · subst home
      refine ⟨owner.address ▸ initialized, ?_⟩
      intro _ _
      rw [← owner.address, owner.scalarType, read]
      exact bits
    · have offsets : home.offset ≠ owner.home.offset := by
        intro equal
        exact homes (home_offset_unique p image.allocation static.allocation owner.layout owner.member
          home owner.home homeMember owner.homeMember equal)
      have slot := same owner.layout member home.offset (home_is_slot owner.layout home homeMember) (Or.inr offsets)
      have old := related.homeStorage frame active owner.layout member function home homeMember
      refine ⟨slotSame_initialized s t _ slot old.1, ?_⟩
      intro direct memory
      exact slot.1.trans ((old.2 direct memory).trans
        (congrArg valueBits (slotSame_read s t _ slot home.ty
          (home_scalar p candidate image static owner.layout member home homeMember)).symm))
  · have slot := same layout member home.offset (home_is_slot layout home homeMember) (Or.inl layouts)
    have old := related.homeStorage frame active layout member function home homeMember
    refine ⟨slotSame_initialized s t _ slot old.1, ?_⟩
    intro direct memory
    exact slot.1.trans ((old.2 direct memory).trans
      (congrArg valueBits (slotSame_read s t _ slot home.ty
        (home_scalar p candidate image static layout member home homeMember)).symm))

theorem dataRel_setCell_memory (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (ownerMemory : owner.home.register = none)
    (typed : ty.accepts value = true) (initialized : SlotInitialized t addr)
    (read : ty.read t.machine.mem addr = value) (bits : t.machine.mem.readLE addr 8 = valueBits value)
    (frame : StoreFrame s t addr) (entry : t.entry = s.entry)
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a (withCell ir cell value) t := by
  have frame' : StoreFrame s t (homeAddress a owner.layout owner.home) := by simpa only [owner.address] using frame
  have slots := slotsExcept_of_storeFrame p image.allocation static.allocation a s t owner.layout owner.member
    owner.home owner.homeMember related.artifactEntry.frameNoWrap frame'
  have publicBytes := storeFrame_public p image a ir s t related static.allocation owner.layout owner.member
    owner.home owner.homeMember frame'
  have host := storeFrame_host p image.allocation static.allocation a owner.layout owner.member owner.home
    owner.homeMember s t related.artifactEntry.frameNoWrap frame'
  have links := linkSlotsSame_of_except p image static.allocation a owner.layout owner.member owner.home owner.homeMember s t slots
  have others (other : Nat) (otherTy : Ty) (target : Addr) (different : other ≠ cell)
      (location : CellAddress image a ir other otherTy target) : SlotSame s t target := by
    apply slotSame_of_storeFrame s t addr target frame
    exact cell_address_separate p candidate image static a ir s related other cell different otherTy ty target addr location owner
  have bindings (f : Frame) (active : f ∈ ir.frame :: ir.callers.map (·.frame))
      (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = f.function)
      (flag : Bool) (old : BindingRel image a ir s f layout flag) :
      BindingRel image a (withCell ir cell value) t f layout flag :=
    bindingRel_setCell p candidate image static a ir s t related cell ty addr value owner ownerMemory typed initialized
      read bits others f active layout member function
      (pointer_slotSame p image static.allocation a owner.layout owner.member owner.home owner.homeMember
        owner.direct s t slots layout member) (registers layout member) flag old
  have cellBound : cell < ir.state.nextCell := by
    simpa only [owner.sameCell] using related.cellShape.1 owner.frame owner.active owner.binding owner.bound
  refine ⟨s.machine.pc, {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := placed_of_public_agreement p image a ir s t related (fun r hr role addr inside => (publicBytes r hr role addr inside).1)
    extent := related.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ?_
    callers := ?_
    control := ?_
    completeControl := ?_
    suspendedControl := ?_
    frameShape := related.frameShape
    cellShape := cellShape_setCell p ir cell value related.cellShape cellBound
    homeStorage := ?_
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := ?_ }⟩
  · simpa only [withPC, entry] using related.entryContract
  · simpa only [withPC, entry] using related.rawEntry
  · simpa only [withPC, entry] using related.artifactEntry
  · simpa only [withPC, entry] using related.snapshot
  · intro region member role addr inside
    exact ((publicBytes region member role addr inside).1).trans (related.publicMemory region member role addr inside)
  · intro region member role addr inside
    exact ((publicBytes region member role addr inside).2).trans (related.publicInitialized region member role addr inside)
  · obtain ⟨layout, member, function, old, descriptors⟩ := related.current
    exact ⟨layout, member, function, bindings ir.frame (by simp) layout member function true old,
      descriptorRel_slotsExcept p image static.allocation a owner.layout owner.member owner.home owner.homeMember
        s t slots ir.frame layout member descriptors⟩
  · intro caller member
    obtain ⟨layout, layoutMember, function, old, descriptors⟩ := related.callers caller member
    exact ⟨layout, layoutMember, function, bindings caller.frame
      (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩)) layout layoutMember function false old,
      descriptorRel_slotsExcept p image static.allocation a owner.layout owner.member owner.home owner.homeMember
        s t slots caller.frame layout layoutMember descriptors⟩
  · simpa only [withPC, withCell] using related.control
  · simpa only [ControlContext.Current, withPC, withCell] using related.completeControl
  · exact suspended_linkSlots p image a s t links _ _ related.suspendedControl
  · exact homeStorage_setCell p candidate image static a ir s t related cell ty addr value owner slots initialized read bits
  · rw [savedLinks_withPC]
    exact savedLinks_linkSlots p image a s t links entry _ _ related.savedLinks
  · intro j hj
    have slot := host j hj
    have old := related.savedHost j hj
    exact ⟨slotSame_initialized s t _ slot old.1, entry.symm ▸ slot.1.trans old.2⟩
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)

#print axioms dataRel_setCell_memory
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
