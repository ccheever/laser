import S4Homes.Recipe.QRet.Contracts
import Validator.Lower.FragmentV1.Simulation.Frames.ExplicitReturn.Store

/-!
[observed] Transport S3's live-slot memory frame and result store proofs to
S4. Suspended register spills are live home slots, so their initialization
survives each result store without initializing unrelated undefined homes.
-- @ref LLP 0002.003#118-s4-the-route — preserve suspended spill initialization across return preparation.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
open Validator.Lower.FragmentV1.S4Homes.Recipe.QRet
open Showcase.FragmentV1 FragmentV1Machine _root_.Validator.Lower.FragmentV1.Recipe
open Simulation.Frames
set_option backward.isDefEq.respectTransparency false

theorem scalar_locals {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : QRet.Static p candidate image) :
    p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false := by
  have run := h.compiled
  change Encode.compileWith FragmentV1Alloc.check (S4Homes.emitImage atomicWide) p candidate = .ok image at run
  unfold Encode.compileWith at run
  rw [h.valid] at run
  obtain ⟨_, _, run⟩ := (Simulation.Statements.bind_ok _ _ _).mp run
  obtain ⟨emitted, emitRun, _⟩ := (Simulation.Statements.bind_ok _ _ _).mp run
  unfold S4Homes.emitImage at emitRun
  obtain ⟨raw, rawRun, _⟩ := (Simulation.Statements.bind_ok _ _ _).mp emitRun
  unfold S4Homes.emitImageRaw at rawRun
  cases entry : decide (EntryShape p) <;>
    cases lanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) <;>
    cases prep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) <;>
    simp only [entry, lanes, prep, Bool.not_true, Bool.not_false, Bool.false_eq_true,
      ite_true, ite_false, bind, Except.bind] at rawRun
  all_goals first | rfl | cases rawRun

theorem home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (home : Home) (hm : home ∈ layout.homes) :
    home.ty ≠ .lane128 := by
  have nameMember : layout.function ∈ p.functions.map (·.name) := by
    rw [← static.allocation.1]
    exact List.mem_map.mpr ⟨layout, member, rfl⟩
  obtain ⟨fn, fnMember, name⟩ := List.mem_map.mp nameMember
  have matching := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember name
  obtain ⟨decl, declMember, _, ty⟩ := (matching.2.2.1 home hm).2.1
  have noFn : fn.locals.any (fun decl => decl.ty == .lane128) = false :=
    Bool.eq_false_iff.mpr ((List.any_eq_false.mp (scalar_locals static)) fn fnMember)
  have noDecl := (List.any_eq_false.mp noFn) decl declMember
  intro lane
  apply noDecl
  rw [← ty, lane]
  rfl

theorem bindingRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (same : LiveSlotsSame image a ir s t)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (function : layout.function = frame.function) (flag : Bool)
    (registers : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r)
    (related : BindingRel image a ir s frame layout flag) : BindingRel image a ir t frame layout flag := by
  intro binding hb
  obtain ⟨home, hm, name, ty, aliases, values⟩ := related binding hb
  have slot : SlotSame s t (homeAddress a layout home) :=
    same frame active layout member function home.offset (live_home layout home hm)
  have targetSame : SlotSame s t (resultTarget a s layout home) := by
    cases indirect : home.indirect with
    | false => simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false] using slot
    | true =>
      obtain ⟨_, caller, older, ancestor, ha, af, ah, hah, _, _, _, address, _⟩ := aliases indirect
      have ancestorActive : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
        List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
      have target := same caller.frame ancestorActive ancestor ha af ah.offset (live_home ancestor ah hah)
      simp only [resultTarget, indirect, ite_true]
      simp only [indirect, ite_true] at address
      rw [address]
      exact target
  have targetEq : resultTarget a t layout home = resultTarget a s layout home := by
    simp only [resultTarget, slot.1]
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · intro indirect
    obtain ⟨initialized, caller, older, ancestor, ha, af, ah, hah, direct, register, aty, address, owner⟩ := aliases indirect
    refine ⟨slotSame_initialized s t _ slot initialized, caller, older, ancestor, ha, af,
      ah, hah, direct, register, aty, ?_, owner⟩
    simpa only [slot.1] using address
  · intro value hv
    obtain ⟨typed, stored⟩ := values value hv
    refine ⟨typed, ?_⟩
    rw [← ty] at stored ⊢
    by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
    · simp only [allocated, ite_true] at stored ⊢
      cases register : home.register with
      | none => simp [register] at allocated
      | some r =>
        simp only [register, Option.getD_some] at stored ⊢
        exact (registers home hm r register).trans stored
    · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
      change SlotInitialized t (resultTarget a t layout home) ∧
        home.ty.read t.machine.mem (resultTarget a t layout home) = value ∧
        t.machine.mem.readLE (resultTarget a t layout home) 8 = valueBits value
      rw [targetEq]
      exact ⟨slotSame_initialized s t _ targetSame stored.1,
        (slotSame_read s t _ targetSame home.ty (home_scalar p candidate image static layout member home hm)).trans stored.2.1,
        targetSame.1.trans stored.2.2⟩

theorem dataRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (related : S4Homes.StateRel p image a ir s)
    (same : LiveSlotsSame image a ir s t) (entry : t.entry = s.entry)
    (placed : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem)
    (publicBytes : ∀ region ∈ entryRegions p a, region.role ≠ .frames → ∀ addr, region.Contains addr →
      t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr)
    (host : ∀ j, j < 10 → SlotSame s t (a.frames + BitVec.ofNat 64 (8*j)))
    (registers : ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, ∀ r,
      home.register = some r → t.machine.x r = s.machine.x r)
    (base : t.machine.x 6 = s.machine.x 6) (stack : t.machine.sp = s.machine.sp)
    (reserved : t.machine.x 18 = s.machine.x 18 ∧ t.machine.x 29 = s.machine.x 29 ∧
      ∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.machine.v r = s.machine.v r) :
    QRet.DataRel p image a ir t := by
  refine ⟨s.machine.pc, ?_⟩
  refine {
    entryContract := ?_
    rawEntry := ?_
    artifactEntry := ?_
    placed := placed
    extent := related.extent
    snapshot := ?_
    publicMemory := ?_
    publicInitialized := ?_
    current := ?_
    callers := ?_
    control := ?_
    completeControl := ?_
    suspendedControl := ?_
    suspendedRegisters := by
      intro caller hc layout hl hf home hh reg
      have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
        List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, hc, rfl⟩)
      have slot := same caller.frame active layout hl hf home.offset (live_home layout home hh)
      exact slotSame_initialized s t _ slot (related.suspendedRegisters caller hc layout hl hf home hh reg)
    frameShape := related.frameShape
    cellShape := related.cellShape
    activeDistinct := related.activeDistinct
    savedLinks := ?_
    savedHost := ?_
    reserved := ?_
    constants := related.constants
    frameBase := base.trans related.frameBase
    stack := ?_ }
  · simpa only [withPC, entry] using related.entryContract
  · simpa only [withPC, entry] using related.rawEntry
  · simpa only [withPC, entry] using related.artifactEntry
  · simpa only [withPC, entry] using related.snapshot
  · intro region hr role addr inside
    exact ((publicBytes region hr role addr inside).1).trans (related.publicMemory region hr role addr inside)
  · intro region hr role addr inside
    exact ((publicBytes region hr role addr inside).2).trans (related.publicInitialized region hr role addr inside)
  · obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.current
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same ir.frame (by simp)
        layout hl function true (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same ir.frame (by simp) layout hl function descriptors⟩
  · intro caller member
    obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.callers caller member
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩)
    exact ⟨layout, hl, function,
      bindingRel_memoryFrame p candidate image static a ir s _ same caller.frame active
        layout hl function false (registers layout hl) bindings,
      descriptorRel_memoryFrame image a ir s _ same caller.frame active layout hl function descriptors⟩
  · simpa only [withPC] using related.control
  · simpa only [ControlContext.Current, withPC] using related.completeControl
  · exact suspended_memoryFrame p image a ir s _ same ir.frame (by simp) ir.callers
      (fun _ member => member) related.suspendedControl
  · rw [savedLinks_withPC]
    exact savedLinks_memoryFrame p image a ir s t same entry _ _ (fun _ member => member) related.savedLinks
  · intro j hj
    obtain ⟨initialized, value⟩ := related.savedHost j hj
    have slot := host j hj
    refine ⟨slotSame_initialized s t _ slot initialized, ?_⟩
    rw [show (withPC t s.machine.pc).entry = s.entry from entry]
    exact slot.1.trans value
  · exact ⟨(reserved.1.trans related.reserved.1).trans (congrArg (fun x => x.machine.x 18) entry.symm),
      (reserved.2.1.trans related.reserved.2.1).trans (congrArg (fun x => x.machine.x 29) entry.symm),
      fun r lo hi => ((reserved.2.2 r lo hi).trans (related.reserved.2.2 r lo hi)).trans
        (congrArg (fun x => x.machine.v r) entry.symm)⟩
  · exact (stack.trans related.stack).trans (congrArg (fun x => x.machine.sp) entry.symm)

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

theorem encoded_result_store (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : QRet.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : QRet.DataRel p image a ir s) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (offset : Nat) (result : offset ∈ callee.results)
    (located : Word.Located image (compactMemoryAt false .x 0 6 (callee.offset + offset)) s) :
    ∃ t, t = Word.execute (compactMemoryAt false .x 0 6 (callee.offset + offset)) s ∧
      Word.Segment image s t ∧ QRet.DataRel p image a ir t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + offset)) 8 = s.machine.x 0 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  obtain ⟨pc, related⟩ := data
  have base : s.machine.x 6 = a.frames := related.frameBase
  have noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64 := related.artifactEntry.frameNoWrap
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have slot := result_is_slot callee offset result
  have bound := allocation_slot_bound p image.allocation static.allocation callee member offset slot
  let code := compactMemoryAt false .x 0 6 (callee.offset + offset)
  let t := Word.execute code s
  have publicBytes (r : Showcase.FragmentV1.Region) (hr : r ∈ entryRegions p a) (role : r.role ≠ .frames)
      (addr : Addr) (inside : r.Contains addr) : t.machine.mem addr = s.machine.mem addr ∧ t.initialized addr = s.initialized addr :=
    compactStore_outside s 0 6 _ (by decide) (by decide) addr
      (fun j hj => by simpa only [base] using (public_private_ne p a s.entry.machine.mem related.entryContract
        noWrap _ bound r hr role addr inside j hj))
  have same : LiveSlotsSame image a ir s t := by
    intro frame active layout hl function protectedOffset hp
    apply store_slotSame a s 0 _ (layout.offset + protectedOffset) base (by decide)
    by_cases equal : layout = callee
    · subst layout
      exact result_live_separate p image.allocation static.allocation a noWrap callee member
        offset result protectedOffset hp
    · exact allocation_slot_separate p image.allocation static.allocation a.frames noWrap
        layout callee hl member equal protectedOffset offset (live_is_slot layout protectedOffset hp) slot
  have reserved := Word.reserved_execute code s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hi))
  refine ⟨t, rfl, ⟨code, rfl, located, compactSlot_safe p a s 0 _ false base region noWrap bound (by simp)⟩,
    ?_, ?_, ?_⟩
  · apply dataRel_memoryFrame p candidate image static a ir (withPC s pc) t related same (Word.execute_entry code s)
      (placed_of_public_agreement p image a ir (withPC s pc) t related
        (fun r hr role addr inside => (publicBytes r hr role addr inside).1)) publicBytes ?_ ?_
      reserved.2.1 reserved.1 reserved.2.2
    · intro j hj
      apply store_slotSame a s 0 _ (8*j) base (by decide)
      have lower : 80 ≤ callee.offset := (static.allocation.2.2.1 callee member).1
      exact slot_separate a.frames p.entry.frameBytes (8*j) (callee.offset+offset) noWrap
        (by omega) bound (Or.inl (by omega))
    · intro layout hl home hm r hr
      have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r hr).1
      have scratch : r ≠ (17 : Fin 31) := by
        intro equal
        have val := congrArg Fin.val equal
        change r.val = 17 at val
        omega
      rw [Word.execute_machine]
      exact compactMemoryAt_store_other s.machine .x 0 6 r _ (by decide) scratch
  · rw [Word.execute_machine, compactMemoryAt_store _ _ _ _ _ (by decide) (by decide) (by decide), base]
    exact readLE_writeLE _ _ 8 _ (by decide)
  · simpa only [base] using compactMemoryAt_initializes s 0 6 (callee.offset + offset) (by decide)


#print axioms dataRel_memoryFrame
#print axioms encoded_result_store
end Validator.Lower.FragmentV1.S4Homes.Recipe.QRet.ReturnProof
