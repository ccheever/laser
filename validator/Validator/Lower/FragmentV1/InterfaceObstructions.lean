import Validator.Lower.FragmentV1.Interface

/-!
[observed] The body relation ignores live LR when allocation excludes x30.
Completion now compares the restored link with the saved raw entry snapshot.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the headline must apply to the stated body relation.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1

def withLink (s : FragmentV1Machine.State) (link : Addr) : FragmentV1Machine.State :=
  { s with machine := s.machine.writeX 30 link }

@[simp] theorem withLink_mem (s : FragmentV1Machine.State) (link : Addr) :
    (withLink s link).machine.mem = s.machine.mem := rfl

@[simp] theorem withLink_initialized (s : FragmentV1Machine.State) (link : Addr) :
    (withLink s link).initialized = s.initialized := rfl

@[simp] theorem withLink_entry (s : FragmentV1Machine.State) (link : Addr) :
    (withLink s link).entry = s.entry := rfl

def NoLinkHomes (image : Image) : Prop :=
  ∀ layout ∈ image.allocation.frames, ∀ home ∈ layout.homes, home.register ≠ some 30

theorem noLinkHomes_of_allocationValid (p : Program) (image : Image)
    (h : AllocationValid p image.allocation) : NoLinkHomes image := by
  intro layout hl home hh he
  obtain ⟨_, _, frames, _⟩ := h
  have hr := (frames layout hl).2.2.2.2.2.2.2.2.1 home hh 30 he
  have hh := hr.1
  change (9 ≤ 30 ∧ 30 ≤ 15 ∨ 19 ≤ 30 ∧ 30 ≤ 28) at hh
  omega

theorem withLink_x (s : FragmentV1Machine.State) (link : Addr) (r : Fin 31)
    (h : r ≠ 30) : (withLink s link).machine.x r = s.machine.x r := by
  have hn : r.val ≠ 30 := fun he => h (Fin.ext he)
  simp [withLink, Arm64.State.writeX, hn]

theorem bindingRel_withLink (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame)
    (active : Bool) (link : Addr)
    (hr : ∀ home ∈ layout.homes, home.register ≠ some 30)
    (h : BindingRel image a ir s frame layout active) :
    BindingRel image a ir (withLink s link) frame layout active := by
  intro binding hb
  obtain ⟨home, hh, hn, hty, hind, hval⟩ := h binding hb
  have hn30 : home.register.getD 0 ≠ (30 : Fin 31) := by
    cases he : home.register with
    | none => decide
    | some r => simpa [he] using hr home hh
  refine ⟨home, hh, hn, hty, hind, ?_⟩
  intro value hv
  have hs := hval value hv
  have hm : (withLink s link).machine.mem = s.machine.mem := rfl
  have hx := withLink_x s link (home.register.getD 0) hn30
  simpa only [hm, hx, SlotInitialized, withLink_initialized] using hs

theorem savedLinkRel_withLink (p : Program) (image : Image) (a : EntryInput)
    (s : FragmentV1Machine.State) (link : Addr) (frames : List Frame) (callers : List Caller) :
    SavedLinkRel p image a (withLink s link) frames callers =
      SavedLinkRel p image a s frames callers := by
  induction frames generalizing callers with
  | nil => cases callers <;> rfl
  | cons frame frames ih =>
    cases callers with
    | nil => cases frames <;> rfl
    | cons caller callers =>
      simp only [SavedLinkRel, ih, SlotInitialized, withLink_mem, withLink_initialized]

/-- A body relation is insensitive to LR when allocation excludes x30. -/
theorem stateRel_withLink (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (link : Addr)
    (hr : NoLinkHomes image) (h : StateRel p image a ir s) :
    StateRel p image a ir (withLink s link) := by
  refine {
    entryContract := h.entryContract
    rawEntry := h.rawEntry
    artifactEntry := h.artifactEntry
    placed := h.placed
    extent := h.extent
    snapshot := h.snapshot
    publicMemory := h.publicMemory
    publicInitialized := h.publicInitialized
    current := ?_
    callers := ?_
    control := h.control
    completeControl := h.completeControl
    suspendedControl := h.suspendedControl
    frameShape := h.frameShape
    cellShape := h.cellShape
    homeStorage := h.homeStorage
    activeDistinct := h.activeDistinct
    savedLinks := (savedLinkRel_withLink p image a s link _ _).symm ▸ h.savedLinks
    savedHost := h.savedHost
    reserved := ?_
    constants := h.constants
    frameBase := ?_
    stack := h.stack }
  · obtain ⟨layout, hl, hf, hb, hd⟩ := h.current
    exact ⟨layout, hl, hf, bindingRel_withLink image a ir s ir.frame layout true link (hr layout hl) hb, hd⟩
  · intro caller hc
    obtain ⟨layout, hl, hf, hb, hd⟩ := h.callers caller hc
    exact ⟨layout, hl, hf, bindingRel_withLink image a ir s caller.frame layout false link (hr layout hl) hb, hd⟩
  · exact ⟨(withLink_x s link 18 (by decide)).trans h.reserved.1,
      (withLink_x s link 29 (by decide)).trans h.reserved.2.1, h.reserved.2.2⟩
  · exact (withLink_x s link 6 (by decide)).trans h.frameBase

-- [observed] Session 3 repairs MachineCompletion to compare with the saved raw
-- entry. Live-link invariance above remains useful for nested-call composition.
#print axioms stateRel_withLink
end Validator.Lower.FragmentV1
