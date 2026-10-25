import Validator.Lower.FragmentV1.Simulation.Boundary.ResultBytes

/-!
[inferred] The checked allocation separates result slots from all source
homes, descriptors and saved state, including out-of-range compact stores.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve DataRel after each checked result copy.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
set_option Elab.async false
attribute [-simp] Lower.exec_memory

theorem result_owned (layout : FunctionFrame) (j off : Nat) (h : layout.results[j]? = some off) :
    (.result j,off) ∈ ownedSlots layout := by
  have hm : (off,j) ∈ layout.results.zipIdx := List.mk_mem_zipIdx_iff_getElem?.mpr h
  simp only [ownedSlots,List.append_assoc,List.mem_append]
  exact Or.inr (Or.inr (Or.inl (List.mem_map.mpr ⟨_,hm,rfl⟩)))

theorem context_no_lanes (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (ir : Config) (ctx : Context) (context : ContextAt p image ir ctx) :
    ∀ home ∈ ctx.frame.homes, home.ty ≠ .lane128 := by
  obtain ⟨_,_,hf,hn,hm,hfn,_⟩ := context
  have member := function_member p ir.frame.function ctx.fn hf
  have metadata := (h.allocation.2.2.1 ctx.frame hm).2.2.2.2.2.2.2.1 ctx.fn member (hn.trans hfn.symm)
  intro home hh he
  obtain ⟨decl,hd,_,hty⟩ := (metadata.2.2.1 home hh).2.1
  have found : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = true :=
    List.any_eq_true.mpr ⟨ctx.fn,member,List.any_eq_true.mpr ⟨decl,hd,by rw [← hty,he]; decide +kernel⟩⟩
  have excluded := h.certificate.2.2.2.1
  rw [found] at excluded
  contradiction

theorem result_bound (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (layout : FunctionFrame) (hm : layout ∈ image.allocation.frames)
    (j off : Nat) (hi : layout.results[j]? = some off) : layout.offset+off+8 ≤ p.entry.frameBytes := by
  have laws := h.allocation.2.2.1 layout hm
  have hs : off ∈ layout.slots := by
    rw [← ownedSlots_offsets]
    exact List.mem_map.mpr ⟨_,result_owned layout j off hi,rfl⟩
  have bound := (laws.2.2.2.2.2.1 off hs).2
  have frameBound := laws.2.2.2.1
  omega

theorem result_store_owned_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (ctx : Context) (context : ContextAt p image ir ctx)
    (j off : Nat) (hi : ctx.frame.results[j]? = some off)
    (slot : SlotOwner × Nat) (hm : slot ∈ ownedSlots ctx.frame) (hne : slot.1 ≠ .result j) :
    BytesAgree s (Word.execute (compactMemoryAt false .x 0 6 (ctx.frame.offset+off)) s)
      (a.frames+BitVec.ofNat 64 (ctx.frame.offset+slot.2)) := by
  obtain ⟨pc,relation⟩ := data
  have base : s.machine.x 6 = a.frames := relation.frameBase
  have laws := h.allocation.2.2.1 ctx.frame context.2.2.2.2.1
  have hwrap : a.frames.toNat+ctx.frame.offset+ctx.frame.bytes ≤ 2^64 := by
    have nowrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := relation.artifactEntry.frameNoWrap
    have := laws.2.2.2.1
    omega
  have sep := ownedSlots_separate ctx.frame a.frames hwrap
    (fun off hm => (laws.2.2.2.2.2.1 off hm).2) laws.2.2.2.2.2.2.1
    slot (.result j,off) hm (result_owned ctx.frame j off hi) hne
  intro k hk
  apply compactStore_byte_frame s (ctx.frame.offset+off) _
  intro n hn
  rw [base]
  exact sep k hk n hn

attribute [local irreducible] Word.execute Lower.execList compactMemoryAt

set_option maxHeartbeats 1000000 in
theorem result_store_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (ctx : Context) (context : ContextAt p image ir ctx)
    (hc : ir.callers = []) (j off : Nat) (hi : ctx.frame.results[j]? = some off)
    (located : Word.Located image (compactMemoryAt false .x 0 6 (ctx.frame.offset+off)) s) :
    let code := compactMemoryAt false .x 0 6 (ctx.frame.offset+off)
    let t := Word.execute code s
    Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = s.machine.pc+BitVec.ofNat 64 (4*code.length) ∧
      SlotInitialized t (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)) ∧
      t.machine.mem.readLE (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)) 8 = s.machine.x 0 := by
  dsimp only
  let code := compactMemoryAt false .x 0 6 (ctx.frame.offset+off)
  let t := Word.execute code s
  obtain ⟨pc,relation⟩ := data
  have data : DataRel p image a ir s := ⟨pc,relation⟩
  have hb := result_bound p candidate image h ctx.frame context.2.2.2.2.1 j off hi
  have base : s.machine.x 6 = a.frames := relation.frameBase
  have laws := h.allocation.2.2.1 ctx.frame context.2.2.2.2.1
  have region : frameRegion p a ∈ s.entry.regions := by
    have regions : s.entry.regions = entryRegions p a := relation.snapshot.2
    rw [regions]
    simp [frameRegion,privateFrameRegion,entryRegions]
  have safe : Word.Safe code s := compactSlot_safe p a s 0 (ctx.frame.offset+off) false
    relation.frameBase region relation.artifactEntry.frameNoWrap hb (by simp)
  have reserved := Word.reserved_execute code s (fun i hm =>
    h.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s located i hm))
  have publicFrame := private_store_public p image a ir s data (ctx.frame.offset+off) hb
  have owned := result_store_owned_frame p candidate image h a ir s data ctx context j off hi
  have placed : FragmentV1Machine.Placed image.words a.imageBase t.machine.mem := by
    intro k hk
    apply Eq.trans _ (relation.placed k hk)
    apply Lower.readLE_congr
    intro n hn
    apply (publicFrame ⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩ (by simp [entryRegions]) (by change BufferRole.constant ≠ .frames; decide) _ _).1
    have noWrap : a.imageBase.toNat+4*image.words.length ≤ 2^64 := by
      simpa only [← relation.extent] using relation.artifactEntry.noWrap
    have extent := relation.extent
    change a.imageBase.toNat ≤ (a.imageBase+BitVec.ofNat 64 (4*k)+BitVec.ofNat 64 n).toNat ∧
      (a.imageBase+BitVec.ofNat 64 (4*k)+BitVec.ofNat 64 n).toNat < a.imageBase.toNat+a.imageBytes
    rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by omega)]
    omega
  have frame : RootFrame p image a ctx.frame s t := {
    entry := by exact Word.execute_entry code s
    placed := by exact placed
    publicBytes := by exact publicFrame
    homes := by exact fun home hm => owned (.home home.name,home.offset) (home_owned _ _ hm) (by simp)
    base := by exact fun d hm => owned (.descriptorBase d.name,d.baseOffset) (descriptor_base_owned _ _ hm) (by simp)
    length := by exact fun d hm => owned (.descriptorLength d.name,d.lengthOffset) (descriptor_length_owned _ _ hm) (by simp)
    link := by exact owned (.link,ctx.frame.savedLink) (by simp [ownedSlots]) (by simp)
    host := ?_
    regs := fun r hr => by rw [Word.execute_machine]; exact compactMemoryAt_store_other _ .x 0 6 r _ (by decide) hr
    sp := by exact reserved.1
    vec := by exact reserved.2.2.2.2 }
  · refine ⟨⟨code,rfl,located,safe⟩,root_data_transport p candidate image h a ir s t ctx context hc data frame
      (context_no_lanes p candidate image h ir ctx context),?_,?_,?_⟩
    · rw [Word.execute_machine]
      exact linear_pc code s.machine (compactMemoryAt_linear _ _ _ _ _)
    · simpa only [base] using compactMemoryAt_initializes s 0 6 (ctx.frame.offset+off) (by decide)
    · rw [Word.execute_machine,compactMemoryAt_store _ .x 0 6 _ (by decide) (by decide) (by decide),base]
      exact readLE_writeLE _ _ 8 _ (by decide)
  · intro k hk n hn
    apply compactStore_byte_frame
    intro m hm
    rw [base]
    intro he
    have noWrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64 := relation.artifactEntry.frameNoWrap
    have h80 := laws.1
    have left : (a.frames+BitVec.ofNat 64 (8*k)+BitVec.ofNat 64 n).toNat = a.frames.toNat+(8*k+n) := by
      rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by omega)]
    have right : (a.frames+BitVec.ofNat 64 (ctx.frame.offset+off)+BitVec.ofNat 64 m).toNat =
        a.frames.toNat+(ctx.frame.offset+off+m) := by
      rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by omega)]
    have := congrArg BitVec.toNat he
    rw [left,right] at this
    omega

#print axioms result_store_data
end Validator.Lower.FragmentV1.Simulation.Boundary
