import Validator.Lower.FragmentV1.Simulation.Expressions.StorageFrame

/-!
[inferred] Preserve the full runtime relation under changes confined to
nonpermanent evaluation storage. Suspended controls, aliases and saved links
are transported from byte-frame proofs rather than assumed after execution.
-- @ref LLP 0002.003#34-producers — evaluation spills preserve every runtime relation field.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

theorem savedLinks_memoryFrame (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) (hm : MemoryFrame p image a s t) (he : t.entry = s.entry)
    (frames : List Frame) (callers : List Caller)
    (h : SavedLinkRel p image a s frames callers) : SavedLinkRel p image a t frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> exact h
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil =>
        obtain ⟨hf,layout,hl,hfn,hi,hvalue⟩ := h
        have hslot := hm.slots layout hl layout.savedLink (link_permanent layout)
        exact ⟨hf,layout,hl,hfn,hslot.initialized s t _ hi,
          (hslot.read s t _).trans (by simpa only [he] using hvalue)⟩
      | cons _ _ => exact h
    | cons caller callers =>
      cases frames <;> simp only [SavedLinkRel] at h ⊢
      all_goals
        obtain ⟨hframe,hrest⟩ := h
        obtain ⟨layout,hl,hfn,hi,site,hsite,hcaller,hcallee,hcont,hvalue⟩ := hframe
        have hslot := hm.slots layout hl layout.savedLink (link_permanent layout)
        exact ⟨⟨layout,hl,hfn,hslot.initialized s t _ hi,site,hsite,hcaller,hcallee,hcont,
          (hslot.read s t _).trans hvalue⟩,ih callers hrest⟩

theorem suspended_memoryFrame (p : Program) (image : Image) (a : EntryInput)
    (s t : FragmentV1Machine.State) (hm : MemoryFrame p image a s t)
    (callee : Name) (callers : List Caller)
    (h : ControlContext.Suspended p image a s.machine.mem s.initialized callee callers) :
    ControlContext.Suspended p image a t.machine.mem t.initialized callee callers := by
  induction callers generalizing callee with
  | nil => trivial
  | cons caller callers ih =>
    obtain ⟨fn,hfn,source,hsource,destinations,args,location,hcall,hdest,htail,hsite,hrest⟩ := h
    obtain ⟨site,hs,hcaller,hcallee,hpath,hcont,layout,hl,hfnlayout,hi,hvalue⟩ := hsite
    have hslot := hm.slots layout hl layout.savedLink (link_permanent layout)
    exact ⟨fn,hfn,source,hsource,destinations,args,location,hcall,hdest,htail,
      ⟨site,hs,hcaller,hcallee,hpath,hcont,layout,hl,hfnlayout,hslot.initialized s t _ hi,
        (hslot.read s t _).trans hvalue⟩,ih caller.frame.function hrest⟩

theorem stateRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (hs : StateRel p image a ir s) (hm : MemoryFrame p image a s t)
    (he : t.entry = s.entry) (hpc : t.machine.pc = s.machine.pc)
    (hsp : t.machine.sp = s.machine.sp) (hv : t.machine.v = s.machine.v)
    (hr : ∀ r : Fin 31, r ≠ 0 → r ≠ 1 → r ≠ 16 → r ≠ 17 → t.machine.x r = s.machine.x r) :
    StateRel p image a ir t := by
  have regs (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
      (home : Home) (hh : home ∈ layout.homes) (r : Fin 31) (he : home.register = some r) :
      t.machine.x r = s.machine.x r := by
    have bounds := ((h.allocation.2.2.1 layout hl).2.2.2.2.2.2.2.2.1 home hh r he).1
    apply hr r
    · intro eq; subst r; change (9 ≤ 0 ∧ 0 ≤ 15 ∨ 19 ≤ 0 ∧ 0 ≤ 28) at bounds; omega
    · intro eq; subst r; change (9 ≤ 1 ∧ 1 ≤ 15 ∨ 19 ≤ 1 ∧ 1 ≤ 28) at bounds; omega
    · intro eq; subst r; change (9 ≤ 16 ∧ 16 ≤ 15 ∨ 19 ≤ 16 ∧ 16 ≤ 28) at bounds; omega
    · intro eq; subst r; change (9 ≤ 17 ∧ 17 ≤ 15 ∨ 19 ≤ 17 ∧ 17 ≤ 28) at bounds; omega
  refine {
    entryContract := by simpa only [he] using hs.entryContract
    rawEntry := by simpa only [he] using hs.rawEntry
    artifactEntry := by simpa only [he] using hs.artifactEntry
    placed := ?_
    extent := hs.extent
    snapshot := by simpa only [he] using hs.snapshot
    publicMemory := fun r hmem hrole addr haddr =>
      (hm.publicMemory r hmem hrole addr haddr).trans (hs.publicMemory r hmem hrole addr haddr)
    publicInitialized := fun r hmem hrole addr haddr =>
      (hm.publicInitialized r hmem hrole addr haddr).trans (hs.publicInitialized r hmem hrole addr haddr)
    current := ?_
    callers := ?_
    control := by simpa only [hpc] using hs.control
    completeControl := by simpa only [ControlContext.Current,hpc] using hs.completeControl
    suspendedControl := suspended_memoryFrame p image a s t hm _ _ hs.suspendedControl
    frameShape := hs.frameShape
    cellShape := hs.cellShape
    homeStorage := ?_
    activeDistinct := hs.activeDistinct
    savedLinks := savedLinks_memoryFrame p image a s t hm he _ _ hs.savedLinks
    savedHost := ?_
    reserved := by
      simpa only [he,hv,hr 18 (by decide) (by decide) (by decide) (by decide),
        hr 29 (by decide) (by decide) (by decide) (by decide)] using hs.reserved
    constants := hs.constants
    frameBase := (hr 6 (by decide) (by decide) (by decide) (by decide)).trans hs.frameBase
    stack := by simpa only [he,hsp] using hs.stack }
  · apply Word.placed_of_memory_frame _ _ _ _ hs.placed
    intro j hj k hk
    apply hm.publicMemory ⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩
      (by simp [entryRegions]) (by change BufferRole.constant ≠ .frames; decide)
    have hn := hs.artifactEntry.noWrap
    rw [hs.extent] at hn
    change a.imageBase.toNat ≤ (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat ∧
      (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k).toNat < a.imageBase.toNat+a.imageBytes
    rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ (4*j+k) (by omega),hs.extent]
    omega
  · obtain ⟨layout,hl,hfn,hbind,hdesc⟩ := hs.current
    exact ⟨layout,hl,hfn,binding_memoryFrame p candidate image h a ir s t ir.frame layout true hl hm
      (regs layout hl) hbind,descriptor_memoryFrame p image a s t ir.frame layout hl hm hdesc⟩
  · intro caller hc
    obtain ⟨layout,hl,hfn,hbind,hdesc⟩ := hs.callers caller hc
    exact ⟨layout,hl,hfn,binding_memoryFrame p candidate image h a ir s t caller.frame layout false hl hm
      (regs layout hl) hbind,descriptor_memoryFrame p image a s t caller.frame layout hl hm hdesc⟩
  · intro frame hf layout hl hfn home hh
    obtain ⟨hi,hcanonical⟩ := hs.homeStorage frame hf layout hl hfn home hh
    have hslot : SameBytes s t (homeAddress a layout home) :=
      hm.slots layout hl home.offset (home_permanent layout home hh)
    refine ⟨hslot.initialized s t _ hi,?_⟩
    intro hind hreg
    rw [hslot.read s t _,hslot.typed s t _ home.ty (allocation_home_scalar p candidate image h layout hl home hh)]
    exact hcanonical hind hreg
  · intro j hj
    obtain ⟨hi,hvalue⟩ := hs.savedHost j hj
    have hslot := hm.host j hj
    refine ⟨hslot.initialized s t _ hi,?_⟩
    rw [he]
    exact (hslot.read s t _).trans hvalue

theorem dataRel_memoryFrame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (hs : DataRel p image a ir s) (hm : MemoryFrame p image a s t)
    (he : t.entry = s.entry) (hsp : t.machine.sp = s.machine.sp) (hv : t.machine.v = s.machine.v)
    (hr : ∀ r : Fin 31, r ≠ 0 → r ≠ 1 → r ≠ 16 → r ≠ 17 → t.machine.x r = s.machine.x r) :
    DataRel p image a ir t := by
  obtain ⟨pc,hs⟩ := hs
  have hm' : MemoryFrame p image a (withPC s pc) (withPC t pc) := {
    slots := hm.slots, host := hm.host, publicMemory := hm.publicMemory, publicInitialized := hm.publicInitialized }
  exact ⟨pc,stateRel_memoryFrame p candidate image h a ir _ _ hs hm' he rfl hsp hv hr⟩

#print axioms dataRel_memoryFrame
end Validator.Lower.FragmentV1.Simulation.Expressions
