import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Cells
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.RegisterCell

/-!
[observed] Port of S3's full cell-update assembly with suspended-register
initialization preserved by full-slot writes or unchanged initialization.
-- @ref LLP 0002.003#118-s4-the-route — first writes establish all eight destination bytes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 Simulation.Frames Validator.Lower.FragmentV1.Recipe
open Simulation.Frames.ReturnResume
set_option backward.isDefEq.respectTransparency false

theorem initialized_mono_of_storeFrame (s t : FragmentV1Machine.State) (target : Addr)
    (frame : StoreFrame s t target) (initialized : SlotInitialized t target) :
    ∀ addr, s.initialized addr = true → t.initialized addr = true := by
  intro addr old
  by_cases inside : ∃ j, j < 8 ∧ addr = target + BitVec.ofNat 64 j
  · obtain ⟨j, bound, rfl⟩ := inside
    exact initialized j bound
  · exact (frame addr (fun j bound equal => inside ⟨j, bound, equal⟩)).2.trans old

theorem placed_of_public_agreement (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (bytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr) : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem := by
  apply Word.placed_of_memory_frame image.words a.imageBase s.machine.mem t.machine.mem related.placed
  intro j hj k hk
  apply bytes ⟨"$image", .constant, a.imageBase, a.imageBytes, 4, false⟩
  · simp [entryRegions]
  · change BufferRole.constant ≠ BufferRole.frames
    decide
  · change a.imageBase.toNat ≤ (a.imageBase + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 k).toNat ∧
      (a.imageBase + BitVec.ofNat 64 (4*j) + BitVec.ofNat 64 k).toNat < a.imageBase.toNat + a.imageBytes
    have noWrap := related.artifactEntry.noWrap
    have extent := related.extent
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat a.imageBase (4*j+k) (by omega)]
    omega

theorem storeFrame_public (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (allocation : AllocationValid p image.allocation) (owner : FunctionFrame)
    (member : owner ∈ image.allocation.frames) (home : Home) (homeMember : home ∈ owner.homes)
    (frame : StoreFrame s t (homeAddress a owner home)) :
    ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr := by
  intro region regionMember role addr inside
  apply frame addr
  intro j hj
  exact public_private_ne p a s.entry.machine.mem related.entryContract related.artifactEntry.frameNoWrap
    (owner.offset + home.offset)
    (allocation_slot_bound p image.allocation allocation owner member home.offset (home_is_slot owner home homeMember))
    region regionMember role addr inside j hj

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

theorem dataRel_setCell_memory (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (ownerMemory : owner.home.register = none)
    (typed : ty.accepts value = true) (initialized : SlotInitialized t addr)
    (read : ty.read t.machine.mem addr = value) (bits : t.machine.mem.readLE addr 8 = valueBits value)
    (frame : StoreFrame s t addr) (entry : t.entry = s.entry)
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    R3.DataRel p image a (withCell ir cell value) t := by
  have frame' : StoreFrame s t (homeAddress a owner.layout owner.home) := by simpa only [owner.address] using frame
  have slots := slotsExcept_of_storeFrame p image.allocation static.allocation a s t owner.layout owner.member
    owner.home owner.homeMember related.artifactEntry.frameNoWrap frame'
  have initialized_mono := initialized_mono_of_storeFrame s t addr frame initialized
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
    suspendedRegisters := by
      intro caller hc layout hl hf home hh registered j hj
      exact initialized_mono _ (related.suspendedRegisters caller hc layout hl hf home hh registered j hj)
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

theorem register_binding_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr)
    (owner : CellAddress image a ir cell ty addr) (current : owner.frame = ir.frame)
    (r : Fin 31) (register : owner.home.register = some r)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (binding : Binding) (bound : binding ∈ frame.bindings) (home : Home) (homeMember : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (changed : binding.cell = cell)
    (aliases : home.indirect = true → SlotInitialized s (homeAddress a layout home) ∧
      ∃ caller ∈ olderCallers ir frame, ∃ ancestor ∈ image.allocation.frames,
        ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
          ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
          (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home) = homeAddress a ancestor ah ∧
          ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) :
    frame = ir.frame ∧ layout = owner.layout ∧ home = owner.home := by
  cases indirect : home.indirect with
  | false =>
    have cellEq := changed.trans owner.sameCell.symm
    have frames := direct_owner_unique p candidate image static a ir s related frame owner.frame active owner.active
      layout owner.layout member owner.member function owner.function binding owner.binding bound owner.bound
      home owner.home homeMember owner.homeMember name owner.name indirect owner.direct cellEq
    have homes := direct_owner_home_unique p candidate image static a ir s related frame owner.frame active owner.active
      layout owner.layout member owner.member function owner.function binding owner.binding bound owner.bound
      home owner.home homeMember owner.homeMember name owner.name indirect owner.direct cellEq
    exact ⟨frames.1.trans current, homes⟩
  | true =>
    obtain ⟨_, caller, older, ancestor, ancestorMember, ancestorFunction, ah, ahMember,
      direct, memory, _, _, b, bMember, bName, bCell⟩ := aliases indirect
    have activeAncestor : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
    have homes := direct_owner_home_unique p candidate image static a ir s related caller.frame owner.frame
      activeAncestor owner.active ancestor owner.layout ancestorMember owner.member ancestorFunction owner.function
      b owner.binding bMember owner.bound ah owner.home ahMember owner.homeMember bName.symm owner.name
      direct owner.direct (bCell.trans (changed.trans owner.sameCell.symm))
    rw [homes.2, register] at memory
    cases memory

theorem bindingRel_setCell_register (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (current : owner.frame = ir.frame)
    (r : Fin 31) (register : owner.home.register = some r) (typed : ty.accepts value = true)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (written : t.machine.x r = valueBits value)
    (registers : ∀ q : Fin 31, (9 ≤ q.val ∧ q.val ≤ 15 ∨ 19 ≤ q.val ∧ q.val ≤ 28) →
      q ≠ r → t.machine.x q = s.machine.x q)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (flag : Bool) (mode : flag = true ↔ frame = ir.frame)
    (bindings : BindingRel image a ir s frame layout flag) :
    BindingRel image a (withCell ir cell value) t frame layout flag := by
  intro binding bound
  obtain ⟨home, homeMember, name, homeTy, aliases, values⟩ := bindings binding bound
  refine ⟨home, homeMember, name, homeTy, ?_, ?_⟩
  · simpa only [memory, initialized, SlotInitialized, withCell, olderCallers] using aliases
  · intro observed observedCell
    by_cases changed : binding.cell = cell
    · have observedValue : value = observed := by
        simpa only [withCell, State.setCell, changed, ite_true, Option.some.injEq] using observedCell
      subst observed
      obtain ⟨sameFrame, sameLayout, sameHome⟩ := register_binding_unique p candidate image static a ir s
        related cell ty addr owner current r register frame active layout member function binding bound home homeMember name changed aliases
      have type : binding.decl.ty = ty := homeTy.symm.trans ((congrArg Home.ty sameHome).trans owner.scalarType)
      refine ⟨type.symm ▸ typed, ?_⟩
      have flagEq := mode.mpr sameFrame
      simpa only [sameHome, flagEq, register, owner.direct, Option.isSome_some, Bool.true_and,
        Bool.not_false, ite_true, Option.getD_some] using written
    · have oldCell : ir.state.cells binding.cell = some observed := by
        simpa only [withCell, State.setCell, changed, ite_false] using observedCell
      obtain ⟨accepted, stored⟩ := values observed oldCell
      refine ⟨accepted, ?_⟩
      by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
      · simp only [allocated, ite_true] at stored ⊢
        cases homeRegister : home.register with
        | none => simp [homeRegister] at allocated
        | some q =>
          simp only [homeRegister, Option.getD_some] at stored ⊢
          have different : q ≠ r := by
            intro equal
            subst q
            have flagTrue := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp allocated).1).1
            have sameFrame := mode.mp flagTrue
            have sameLayout := layout_unique p candidate image static layout owner.layout member owner.member
              (function.trans ((congrArg Frame.function sameFrame).trans
                ((congrArg Frame.function current).symm.trans owner.function.symm)))
            subst layout
            have sameHome := register_home_unique p image.allocation static.allocation owner.layout owner.member
              home owner.home homeMember owner.homeMember r homeRegister register
            have frameEq : frame = owner.frame := sameFrame.trans current.symm
            have ownerMember : owner.binding ∈ frame.bindings := frameEq.symm ▸ owner.bound
            have names := frame_binding_names static {ir with frame}
              (active_frame_shape p image a ir s related frame active)
            have sameBinding := key_injective (·.decl.name) frame.bindings names binding owner.binding bound ownerMember
              (name.symm.trans ((congrArg Home.name sameHome).trans owner.name))
            exact changed ((congrArg Binding.cell sameBinding).trans owner.sameCell)
          exact (registers q
            (allocated_register_bounds p image.allocation static.allocation layout member home homeMember q homeRegister).1
            different).trans stored
      · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
        simpa only [memory, initialized, SlotInitialized] using stored

theorem dataRel_setCell_register (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : S4Homes.StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (current : owner.frame = ir.frame)
    (r : Fin 31) (register : owner.home.register = some r) (typed : ty.accepts value = true)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (entry : t.entry = s.entry) (written : t.machine.x r = valueBits value)
    (registers : ∀ q : Fin 31, (9 ≤ q.val ∧ q.val ≤ 15 ∨ 19 ≤ q.val ∧ q.val ≤ 28) →
      q ≠ r → t.machine.x q = s.machine.x q)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ q : Fin 32, 8 ≤ q.val → q.val < 16 → t.machine.v q = s.machine.v q) :
    R3.DataRel p image a (withCell ir cell value) t := by
  have cellBound : cell < ir.state.nextCell := by
    simpa only [owner.sameCell] using related.cellShape.1 owner.frame owner.active owner.binding owner.bound
  refine ⟨s.machine.pc, {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := ?_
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
    suspendedRegisters := by
      simpa only [withPC, withCell, initialized, SlotInitialized] using related.suspendedRegisters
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
  · simpa only [withPC, memory] using related.placed
  · simpa only [withPC, entry] using related.snapshot
  · simpa only [withPC, withCell, memory, State.setCell] using related.publicMemory
  · simpa only [withPC, withCell, initialized, State.setCell] using related.publicInitialized
  · obtain ⟨layout, member, function, bindings, descriptors⟩ := related.current
    refine ⟨layout, member, function, ?_, ?_⟩
    · exact bindingRel_setCell_register p candidate image static a ir s (withPC t s.machine.pc) related
        cell ty addr value owner current r register typed memory initialized written registers
        ir.frame (by simp) layout member function true (by simp) bindings
    · simpa only [DescriptorRel, withPC, withCell, memory, initialized, SlotInitialized] using descriptors
  · intro caller member
    obtain ⟨layout, layoutMember, function, bindings, descriptors⟩ := related.callers caller member
    have frameNe : caller.frame ≠ ir.frame := by
      intro equal
      have names : caller.frame.function ∈ ir.callers.map (·.frame.function) := List.mem_map.mpr ⟨caller, member, rfl⟩
      exact (List.pairwise_cons.mp related.activeDistinct).1 _ names (congrArg Frame.function equal).symm
    refine ⟨layout, layoutMember, function, ?_, ?_⟩
    · exact bindingRel_setCell_register p candidate image static a ir s (withPC t s.machine.pc) related
        cell ty addr value owner current r register typed memory initialized written registers
        caller.frame (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩))
        layout layoutMember function false (by simp [frameNe]) bindings
    · simpa only [DescriptorRel, withPC, withCell, memory, initialized, SlotInitialized] using descriptors
  · simpa only [withPC, withCell] using related.control
  · simpa only [ControlContext.Current, withPC, withCell] using related.completeControl
  · simpa only [withPC, withCell, memory, initialized] using related.suspendedControl
  · exact (savedLinks_memory_congr p image a s (withPC t s.machine.pc) _ _ memory initialized entry).mpr related.savedLinks
  · simpa only [withPC, memory, initialized, entry, SlotInitialized] using related.savedHost
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun q lo hi => ((reserved.2.2 q lo hi).trans (related.reserved.2.2 q lo hi)).trans
        (congrArg (fun x => x.machine.v q) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)


#print axioms dataRel_setCell_memory
#print axioms dataRel_setCell_register
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
