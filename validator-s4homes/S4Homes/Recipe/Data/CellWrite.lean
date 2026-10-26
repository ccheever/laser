import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.HomeGeometry

/-!
[observed] Syntax port of `S4Homes/R3/Data/CellWrite.lean` to the atomic recipe builder.

[inferred] A scalar owner-slot write updates every borrowed alias. All other
relation fields follow from checked slot separation and the actual byte frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — close the complete data relation after one memory cell update.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem placed_of_public_agreement (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : StateRel p image a ir s)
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

theorem savedLinks_slots (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) (entry : t.entry = s.entry)
    (links : ∀ layout ∈ image.allocation.frames, SlotSame s t
      (a.frames + BitVec.ofNat 64 (layout.offset+layout.savedLink)))
    (frames : List Frame) (callers : List Caller)
    (related : SavedLinkRel p image a s frames callers) : SavedLinkRel p image a t frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> exact related
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil =>
        obtain ⟨root, layout, hl, function, initialized, value⟩ := related
        have same := links layout hl
        exact ⟨root, layout, hl, function, slotSame_initialized s t _ same initialized,
          same.1.trans (by simpa only [entry] using value)⟩
      | cons _ _ => exact related
    | cons caller callers =>
      cases frames
      all_goals
        obtain ⟨head, rest⟩ := related
        obtain ⟨layout, hl, function, initialized, site, hs, callerName, calleeName, continuation, value⟩ := head
        have same := links layout hl
        exact ⟨⟨layout, hl, function, slotSame_initialized s t _ same initialized,
          site, hs, callerName, calleeName, continuation, same.1.trans value⟩, ih callers rest⟩

theorem suspended_slots (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State)
    (links : ∀ layout ∈ image.allocation.frames, SlotSame s t
      (a.frames + BitVec.ofNat 64 (layout.offset+layout.savedLink)))
    (callee : Name) (callers : List Caller)
    (related : ControlContext.Suspended p image a s.machine.mem s.initialized callee callers) :
    ControlContext.Suspended p image a t.machine.mem t.initialized callee callers := by
  induction callers generalizing callee with
  | nil => trivial
  | cons caller callers ih =>
    obtain ⟨fn, lookup, source, hs, destinations, args, location, call, dest, tail, site, older⟩ := related
    obtain ⟨boundary, hb, callerName, calleeName, path, continuation,
      layout, hl, function, initialized, value⟩ := site
    have same := links layout hl
    exact ⟨fn, lookup, source, hs, destinations, args, location, call, dest, tail,
      ⟨boundary, hb, callerName, calleeName, path, continuation, layout, hl, function,
        slotSame_initialized s t _ same initialized, same.1.trans value⟩,
      ih caller.frame.function older⟩

theorem dataRel_memory_setCell (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (memory : owner.home.register = none)
    (typed : ty.accepts value = true)
    (read : ty.read t.machine.mem addr = value) (bits : t.machine.mem.readLE addr 8 = valueBits value)
    (outside : ∀ address, (∀ j, j < 8 → address ≠ addr + BitVec.ofNat 64 j) →
      t.machine.mem address = s.machine.mem address)
    (targetInitialized : SlotInitialized t addr)
    (outsideInit : ∀ address, (∀ j, j < 8 → address ≠ addr + BitVec.ofNat 64 j) →
      t.initialized address = s.initialized address)
    (monotone : ∀ address, s.initialized address = true → t.initialized address = true) (entry : t.entry = s.entry)
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    DataRel p image a (withCell ir cell value) t := by
  have bound : cell < ir.state.nextCell := by
    rw [← owner.sameCell]
    exact related.cellShape.1 owner.frame owner.active owner.binding owner.bound
  have scalar : ty ≠ .lane128 := owner.scalarType ▸ home_scalar p candidate image static
    owner.layout owner.member owner.home owner.homeMember
  have sameSlot (slot : Addr)
      (separate : ∀ i, i < 8 → ∀ j, j < 8 → slot+BitVec.ofNat 64 i ≠ addr+BitVec.ofNat 64 j) : SlotSame s t slot :=
    ⟨Lower.readLE_congr _ _ _ _ (fun i hi => outside _ (separate i hi)), fun i hi => outsideInit _ (separate i hi)⟩
  have otherSlots (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
      (offset : Nat) (ho : offset ∈ Simulation.Statements.Data.nonHomes layout) :
      SlotSame s t (a.frames+BitVec.ofNat 64 (layout.offset+offset)) :=
    sameSlot _ (owner_nonHome_separate p candidate image static a ir s related cell ty addr owner layout hl offset ho)
  have links (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames) :
      SlotSame s t (a.frames+BitVec.ofNat 64 (layout.offset+layout.savedLink)) :=
    otherSlots layout hl layout.savedLink (by simp [Simulation.Statements.Data.nonHomes])
  have pointers (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
      (home : Home) (hm : home ∈ layout.homes) (indirect : home.indirect = true) :
      SlotSame s t (homeAddress a layout home) := by
    apply sameSlot
    apply owner_home_separate p candidate image static a ir s related cell ty addr owner layout hl home hm
    apply Or.inr
    intro same
    rw [same, owner.direct] at indirect
    contradiction
  have others (other : Nat) (otherTy : Ty) (target : Addr) (different : other ≠ cell)
      (otherOwner : CellAddress image a ir other otherTy target) : SlotSame s t target :=
    sameSlot target (cell_address_separate p candidate image static a ir s related other cell different
      otherTy ty target addr otherOwner owner)
  have publicSame (region : Showcase.FragmentV1.Region) (hr : region ∈ entryRegions p a)
      (role : region.role ≠ .frames) (address : Addr) (inside : region.Contains address) :
      t.machine.mem address = s.machine.mem address ∧ t.initialized address = s.initialized address := by
    have separate : ∀ j, j < 8 → address ≠ addr + BitVec.ofNat 64 j := by
      rw [owner.address]
      exact public_private_ne p a s.entry.machine.mem related.entryContract related.artifactEntry.frameNoWrap
        (owner.layout.offset+owner.home.offset)
        (allocation_slot_bound p image.allocation static.allocation owner.layout owner.member owner.home.offset
          (home_is_slot _ _ owner.homeMember)) region hr role address inside
    exact ⟨outside address separate, outsideInit address separate⟩
  have descriptors (frame : Frame) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
      (original : DescriptorRel a frame layout s) : DescriptorRel a frame layout t := by
    intro buffer hb role known
    obtain ⟨home, hm, name, baseValue, lengthValue, baseInit, lengthInit⟩ := original buffer hb role known
    have baseSlot := otherSlots layout hl home.baseOffset (by simp [Simulation.Statements.Data.nonHomes, List.mem_flatMap]; exact Or.inl ⟨home, hm, by simp⟩)
    have lengthSlot := otherSlots layout hl home.lengthOffset (by simp [Simulation.Statements.Data.nonHomes, List.mem_flatMap]; exact Or.inl ⟨home, hm, by simp⟩)
    have baseEq : a.frames+BitVec.ofNat 64 layout.offset+BitVec.ofNat 64 home.baseOffset =
        a.frames+BitVec.ofNat 64 (layout.offset+home.baseOffset) := by rw [BitVec.ofNat_add, BitVec.add_assoc]
    have lengthEq : a.frames+BitVec.ofNat 64 layout.offset+BitVec.ofNat 64 home.lengthOffset =
        a.frames+BitVec.ofNat 64 (layout.offset+home.lengthOffset) := by rw [BitVec.ofNat_add, BitVec.add_assoc]
    refine ⟨home, hm, name, ?_, ?_, ?_, ?_⟩
    · rw [baseEq]; exact baseSlot.1.trans (by simpa only [baseEq] using baseValue)
    · rw [lengthEq]; exact lengthSlot.1.trans (by simpa only [lengthEq] using lengthValue)
    · rw [baseEq]; exact slotSame_initialized s t _ baseSlot (by simpa only [baseEq] using baseInit)
    · rw [lengthEq]; exact slotSame_initialized s t _ lengthSlot (by simpa only [lengthEq] using lengthInit)
  refine ⟨s.machine.pc, {
    entryContract := by simpa only [withPC, entry] using related.entryContract
    rawEntry := by simpa only [withPC, entry] using related.rawEntry
    artifactEntry := by simpa only [withPC, entry] using related.artifactEntry
    placed := placed_of_public_agreement p image a ir s t related (fun r hr role address inside => (publicSame r hr role address inside).1)
    extent := related.extent
    snapshot := by simpa only [withPC, entry] using related.snapshot
    publicMemory := fun r hr role address inside => ((publicSame r hr role address inside).1).trans (related.publicMemory r hr role address inside)
    publicInitialized := fun r hr role address inside =>
      ((publicSame r hr role address inside).2).trans (related.publicInitialized r hr role address inside)
    current := ?_
    callers := ?_
    control := related.control
    completeControl := related.completeControl
    suspendedControl := suspended_slots p image a s t links _ _ related.suspendedControl
    frameShape := related.frameShape
    cellShape := cellShape_setCell p ir cell value related.cellShape bound
    suspendedRegisters := by
      intro caller hc layout hl function home hm registered j hj
      exact monotone _ (related.suspendedRegisters caller hc layout hl function home hm registered j hj)
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := by simpa only [withPC, entry] using stack.trans related.stack }⟩
  · obtain ⟨layout, hl, function, bindings, desc⟩ := related.current
    exact ⟨layout, hl, function, bindingRel_setCell p candidate image static a ir s (withPC t s.machine.pc)
      related cell ty addr value owner memory typed targetInitialized read bits others
      ir.frame (by simp) layout hl function (pointers layout hl) (registers layout hl) true bindings,
      descriptors ir.frame layout hl desc⟩
  · intro caller hc
    obtain ⟨layout, hl, function, bindings, desc⟩ := related.callers caller hc
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) := List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)
    exact ⟨layout, hl, function, bindingRel_setCell p candidate image static a ir s (withPC t s.machine.pc)
      related cell ty addr value owner memory typed targetInitialized read bits others
      caller.frame active layout hl function (pointers layout hl) (registers layout hl) false bindings,
      descriptors caller.frame layout hl desc⟩
  · rw [savedLinks_withPC]
    exact savedLinks_slots p image a s t entry links _ _ related.savedLinks
  · intro j hj
    obtain ⟨hi, value⟩ := related.savedHost j hj
    have separate : SlotSeparate a.frames (8*j) (owner.layout.offset+owner.home.offset) :=
      slot_separate a.frames p.entry.frameBytes _ _ related.artifactEntry.frameNoWrap
        (by have := (static.allocation.2.2.1 owner.layout owner.member).1; have := allocation_slot_bound p image.allocation static.allocation owner.layout owner.member owner.home.offset (home_is_slot _ _ owner.homeMember); omega)
        (allocation_slot_bound p image.allocation static.allocation owner.layout owner.member owner.home.offset (home_is_slot _ _ owner.homeMember))
        (Or.inl (by have := (static.allocation.2.2.1 owner.layout owner.member).1; omega))
    have same := sameSlot (a.frames+BitVec.ofNat 64 (8*j)) (by simpa only [SlotSeparate, owner.address, homeAddress] using separate)
    exact ⟨slotSame_initialized s t _ same hi, same.1.trans (by simpa only [withPC, entry] using value)⟩
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun e => e.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun e => e.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun e => e.machine.v r) entry.symm)⟩

#print axioms dataRel_memory_setCell
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
