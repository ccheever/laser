import Validator.Lower.FragmentV1.Simulation.Boundary.EntryBounds
import Validator.Lower.FragmentV1.Simulation.Boundary.EntryControl

/-!
[inferred] Execute the complete emitted prologue safely from raw ABI entry.
Captured-slot initialization is monotone across later stores; preserving the
captured values is a separate separation obligation for StateRel.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ingress safety starts before any private byte is initialized.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

structure Ready (p : Program) (a : EntryInput) (slots : List RegisterSlot)
    (s : FragmentV1Machine.State) : Prop where
  base : s.machine.x 6 = a.frames
  region : frameRegion p a ∈ s.entry.regions
  initialized : ∀ slot ∈ slots, SlotInitialized s (a.frames+BitVec.ofNat 64 slot.2)

theorem Ready.after {p : Program} {a : EntryInput} {slots : List RegisterSlot}
    {s : FragmentV1Machine.State} (h : Ready p a slots s) (code : List Arm64.Instr)
    (hr : ∀ i ∈ code, ReservedInstruction i) : Ready p a slots (Word.execute code s) := by
  refine ⟨(Word.reserved_execute code s hr).2.1.trans h.base, ?_, ?_⟩
  · simpa only [Word.execute_entry] using h.region
  · intro slot hm j hj
    exact Word.execute_initialized code s _ (h.initialized slot hm j hj)

def SafeOnReady (p : Program) (a : EntryInput) (slots : List RegisterSlot)
    (code : List Arm64.Instr) : Prop :=
  ∀ s, Ready p a slots s → (∀ i ∈ code, ReservedInstruction i) → Word.Safe code s

theorem safeOnReady_append {p : Program} {a : EntryInput} {slots : List RegisterSlot}
    {xs ys : List Arm64.Instr} (hx : SafeOnReady p a slots xs) (hy : SafeOnReady p a slots ys) :
    SafeOnReady p a slots (xs++ys) := by
  intro s hs hr
  have hrx : ∀ i ∈ xs, ReservedInstruction i := fun i hi => hr i (List.mem_append_left ys hi)
  have hry : ∀ i ∈ ys, ReservedInstruction i := fun i hi => hr i (List.mem_append_right xs hi)
  exact (Word.safe_append _ _ s).mpr ⟨hx s hs hrx,hy _ (hs.after xs hrx) hry⟩

theorem reload_safe (p : Program) (a : EntryInput) (slots : List RegisterSlot)
    (s : FragmentV1Machine.State) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (hr : ∀ slot ∈ slots, slot.1 ≠ 6)
    (bounds : ∀ slot ∈ slots, slot.2+8 ≤ p.entry.frameBytes)
    (hi : ∀ slot ∈ slots, SlotInitialized s (a.frames+BitVec.ofNat 64 slot.2)) :
    Word.Safe (reload slots) s := by
  induction slots generalizing s with
  | nil => trivial
  | cons slot slots ih =>
    rw [reload_cons]
    apply (Word.safe_append _ _ s).mpr
    constructor
    · exact compactSlot_safe p a s slot.1 slot.2 true hb hm hn (bounds slot (by simp))
        (fun _ => hi slot (by simp))
    · apply ih
      · rw [Word.execute_machine]
        exact (compactMemoryAt_load_other _ _ _ _ _ _ (by decide)
          (Ne.symm (hr slot (by simp))) (by decide)).trans hb
      · simpa only [Word.execute_entry] using hm
      · exact fun slot hs => hr slot (by simp [hs])
      · exact fun slot hs => bounds slot (by simp [hs])
      · intro next hn j hj
        exact Word.execute_initialized _ s _ (hi next (by simp [hn]) j hj)

theorem preparation_safe_from_base (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (initial : FragmentV1Machine.State)
    (hb : initial.machine.x 6 = a.frames)
    (hregion : frameRegion p a ∈ initial.entry.regions)
    (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64) :
    Word.Safe (preparationCode entry.homes) initial := by
  let slots := rawSaveSlots entry.homes.arguments (entry.ctx.frame.offset+entry.ctx.frame.savedLink)
  let before := DescriptorInit.code entry.homes.beforeLevels
  let levelConstant := compactConstant 0 (BitVec.ofNat 64 entry.ctx.program.entry.levelCount)
  let levelStores := capture entry.homes.levelSlots
  let saved := entry.homes.savedBase.code
  let zeroConstant := compactConstant 0 0
  let zeroStores := capture (zeroSlots entry.ctx.fn entry.ctx.frame)
  let reloads := reload (reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
    reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity)
  let body := before ++ levelConstant ++ levelStores ++ saved ++ zeroConstant ++ zeroStores ++ reloads
  have hcode : preparationCode entry.homes = capture slots ++ body := by
    simp only [preparationCode,EntryHomes.ingressCode,slots,body,before,levelConstant,levelStores,
      saved,zeroConstant,zeroStores,reloads,List.append_assoc]
  have laws := preparation_laws p candidate image h entry
  have hr : ∀ i ∈ preparationCode entry.homes, ReservedInstruction i := by
    intro i hi
    apply h.placement.2.2.2.2.2.2.2.2.2.2.1 i
    obtain ⟨rest,he⟩ := entry.instructions
    rw [he]
    exact List.mem_append_left rest hi
  have capReserved : ∀ i ∈ capture slots, ReservedInstruction i := by
    intro i hi
    apply hr i
    rw [hcode]
    exact List.mem_append_left body hi
  have bodyReserved : ∀ i ∈ body, ReservedInstruction i := by
    intro i hi
    apply hr i
    rw [hcode]
    exact List.mem_append_right (capture slots) hi
  have capSafe := capture_safe slots p a initial hb hregion hn laws.captureBounds
  have ready : Ready p a slots (Word.execute (capture slots) initial) := by
    refine ⟨(Word.reserved_execute _ _ capReserved).2.1.trans hb, ?_, ?_⟩
    · simpa only [Word.execute_entry] using hregion
    · intro slot hm
      simpa only [show initial.machine.x 6 = a.frames from hb] using
        capture_initialized slots initial slot hm
  have capturedBound : ∀ slot ∈ slots, slot.2+8 ≤ p.entry.frameBytes := laws.captureBounds
  have opsSafe (ops : List DescriptorInit.Op)
      (bounds : ∀ op ∈ ops, op.target+8 ≤ p.entry.frameBytes)
      (sources : ∀ op ∈ ops, ∀ source, op.source = some source → ∃ r, (r,source) ∈ slots) :
      SafeOnReady p a slots (DescriptorInit.code ops) := by
    intro s hs _
    apply DescriptorInit.safe ops p a s hs.base hs.region hn bounds
    · intro op hm source hsource
      obtain ⟨r,hr⟩ := sources op hm source hsource
      exact capturedBound (r,source) hr
    · intro op hm source hsource
      obtain ⟨r,hr⟩ := sources op hm source hsource
      exact hs.initialized (r,source) hr
  have beforeSafe : SafeOnReady p a slots before := opsSafe _ laws.beforeBounds laws.beforeSources
  have savedSafe : SafeOnReady p a slots saved := by
    have hs := opsSafe [entry.homes.savedBase]
      (fun op hm => by have he := List.mem_singleton.mp hm; subst op; exact laws.savedBounds)
      (fun op hm => by have he := List.mem_singleton.mp hm; subst op; exact laws.savedSource)
    simpa only [DescriptorInit.code,List.flatMap_cons,List.flatMap_nil,List.append_nil] using hs
  have constSafe (value : Addr) : SafeOnReady p a slots (compactConstant 0 value) :=
    fun s _ _ => compactConstant_safe 0 value s
  have storesSafe (targets : List RegisterSlot)
      (bounds : ∀ slot ∈ targets, slot.2+8 ≤ p.entry.frameBytes) : SafeOnReady p a slots (capture targets) :=
    fun s hs _ => capture_safe targets p a s hs.base hs.region hn bounds
  have reloadSafe : SafeOnReady p a slots reloads := by
    intro s hs _
    apply reload_safe p a _ s hs.base hs.region hn laws.reloadRegisters
    · intro slot hm
      obtain ⟨r,hr⟩ := laws.reloadSources slot hm
      exact capturedBound (r,slot.2) hr
    · intro slot hm
      obtain ⟨r,hr⟩ := laws.reloadSources slot hm
      exact hs.initialized (r,slot.2) hr
  have safeBody' :=
    safeOnReady_append beforeSafe (safeOnReady_append (constSafe (BitVec.ofNat 64 entry.ctx.program.entry.levelCount))
      (safeOnReady_append (storesSafe _ laws.levelBounds) (safeOnReady_append savedSafe
        (safeOnReady_append (constSafe 0) (safeOnReady_append (storesSafe _ laws.zeroBounds) reloadSafe)))))
  have safeBody : SafeOnReady p a slots body := by
    simpa only [body,List.append_assoc] using safeBody'
  rw [hcode]
  exact (Word.safe_append _ _ _).mpr ⟨capSafe,safeBody _ ready bodyReserved⟩

theorem preparation_safe (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw)) :
    Word.Safe (preparationCode entry.homes) (lift p a raw) :=
  preparation_safe_from_base p candidate image h entry a (lift p a raw)
    he.2.2.2.2.2.2.2.2 (by simp [frameRegion,privateFrameRegion,lift,entryRegions]) ha.frameNoWrap

theorem preparation_prefix (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw)) :
    Word.Prefix image a (preparationCode entry.homes).length (lift p a raw)
      (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  obtain ⟨rest,hcode⟩ := entry.instructions
  have located := Word.located_of_linear_prefix image _ rest (lift p a raw)
    (preparation_linear entry.homes) hcode (by simpa [h.certificate.2.1,lift] using ha.pc)
  exact Word.prefix_of_path p image a _ _ h.placement ha.placed rfl rfl hc.2.2.2.2.2.2.2.1
    ha.aligned (by rw [← ha.extent]; exact ha.noWrap) ha.extent located
    (preparation_safe p candidate image h entry a raw he ha)

#print axioms preparation_safe
#print axioms preparation_prefix
end Validator.Lower.FragmentV1.Simulation.Boundary
