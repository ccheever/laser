import Validator.Lower.FragmentV1.Simulation.Contracts
import Validator.Lower.FragmentV1.CompactSafety
import Validator.Lower.FragmentV1.LinearPaths
import Validator.Lower.FragmentV1.RecipeSyntax

/-!
[inferred] Expression recipes use x0, x1, x16 and x17 as scratch. A recipe
that preserves memory, initialization and the remaining architectural state
preserves the source relation, independently of its internal PC.
-- @ref LLP 0002.003#34-producers — compose local expression recipes against the runtime relation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Expressions
open Showcase.FragmentV1

private theorem binding_readOnly (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame) (active : Bool)
    (h : BindingRel image a ir s frame layout active)
    (hm : t.machine.mem = s.machine.mem) (hi : t.initialized = s.initialized)
    (hr : ∀ home ∈ layout.homes, ∀ r, home.register = some r → t.machine.x r = s.machine.x r) :
    BindingRel image a ir t frame layout active := by
  intro binding hb
  obtain ⟨home, hh, hn, hty, ha, hv⟩ := h binding hb
  refine ⟨home, hh, hn, hty, ?_, ?_⟩
  · simpa only [SlotInitialized, hm, hi] using ha
  · intro value hvalue
    obtain ⟨htype, hbits⟩ := hv value hvalue
    refine ⟨htype, ?_⟩
    cases he : home.register with
    | none => simpa only [he, Option.isSome_none, Bool.and_false, Bool.false_and,
        Bool.false_eq_true, ite_false, hm, hi, SlotInitialized] using hbits
    | some r =>
      simpa only [he, Option.getD_some, hr home hh r he, hm, hi, SlotInitialized] using hbits

/-- Read-only expression steps preserve all fields, including suspended
caller aliases and the raw-entry snapshot. Only the PC is existentially hidden. -/
theorem dataRel_readOnly (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (ha : AllocationValid p image.allocation)
    (h : DataRel p image a ir s)
    (hm : t.machine.mem = s.machine.mem) (hi : t.initialized = s.initialized)
    (he : t.entry = s.entry) (hsp : t.machine.sp = s.machine.sp)
    (hv : t.machine.v = s.machine.v)
    (hr : ∀ r : Fin 31, r ≠ 0 → r ≠ 1 → r ≠ 16 → r ≠ 17 →
      t.machine.x r = s.machine.x r) : DataRel p image a ir t := by
  obtain ⟨pc, h⟩ := h
  have regs (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
      (home : Home) (hh : home ∈ layout.homes) (r : Fin 31) (he : home.register = some r) :
      (withPC t pc).machine.x r = (withPC s pc).machine.x r := by
    have bounds := ((ha.2.2.1 layout hl).2.2.2.2.2.2.2.2.1 home hh r he).1
    apply hr r
    · intro eq; subst r
      change (9 ≤ 0 ∧ 0 ≤ 15 ∨ 19 ≤ 0 ∧ 0 ≤ 28) at bounds
      omega
    · intro eq; subst r
      change (9 ≤ 1 ∧ 1 ≤ 15 ∨ 19 ≤ 1 ∧ 1 ≤ 28) at bounds
      omega
    · intro eq; subst r
      change (9 ≤ 16 ∧ 16 ≤ 15 ∨ 19 ≤ 16 ∧ 16 ≤ 28) at bounds
      omega
    · intro eq; subst r
      change (9 ≤ 17 ∧ 17 ≤ 15 ∨ 19 ≤ 17 ∧ 17 ≤ 28) at bounds
      omega
  refine ⟨pc, {
    entryContract := by simpa only [withPC_entry, he] using h.entryContract
    rawEntry := by simpa only [withPC_entry, he] using h.rawEntry
    artifactEntry := by simpa only [withPC_entry, he] using h.artifactEntry
    placed := by simpa only [withPC_mem, hm] using h.placed
    extent := h.extent
    snapshot := by simpa only [withPC_entry, he] using h.snapshot
    publicMemory := by simpa only [withPC_mem, hm] using h.publicMemory
    publicInitialized := by simpa only [withPC_initialized, hi] using h.publicInitialized
    current := ?_
    callers := ?_
    control := h.control
    completeControl := h.completeControl
    suspendedControl := by simpa only [withPC_mem, withPC_initialized, hm, hi] using h.suspendedControl
    frameShape := h.frameShape
    cellShape := h.cellShape
    homeStorage := by simpa only [HomeStorage, SlotInitialized, withPC_mem, withPC_initialized, hm, hi] using h.homeStorage
    activeDistinct := h.activeDistinct
    savedLinks := ?_
    savedHost := by simpa only [SlotInitialized, withPC_mem, withPC_initialized, withPC_entry, hm, hi, he] using h.savedHost
    reserved := ?_
    constants := h.constants
    frameBase := (hr 6 (by decide) (by decide) (by decide) (by decide)).trans h.frameBase
    stack := by
      change t.machine.sp = t.entry.machine.sp
      rw [hsp, he]
      exact h.stack }⟩
  · obtain ⟨layout, hl, hf, hb, hd⟩ := h.current
    exact ⟨layout, hl, hf, binding_readOnly image a ir _ _ ir.frame layout true hb hm hi
      (regs layout hl), by simpa only [DescriptorRel, SlotInitialized, withPC_mem,
        withPC_initialized, hm, hi] using hd⟩
  · intro caller hc
    obtain ⟨layout, hl, hf, hb, hd⟩ := h.callers caller hc
    exact ⟨layout, hl, hf, binding_readOnly image a ir _ _ caller.frame layout false hb hm hi
      (regs layout hl), by simpa only [DescriptorRel, SlotInitialized, withPC_mem,
        withPC_initialized, hm, hi] using hd⟩
  · rw [savedLinks_withPC]
    have hsaved := h.savedLinks
    rw [savedLinks_withPC] at hsaved
    have transfer (frames : List Frame) (callers : List Caller) :
        SavedLinkRel p image a t frames callers = SavedLinkRel p image a s frames callers := by
      induction frames generalizing callers with
      | nil => cases callers <;> rfl
      | cons frame frames ih =>
        cases callers with
        | nil => cases frames <;> simp only [SavedLinkRel, SlotInitialized, hm, hi, he]
        | cons caller callers => simp only [SavedLinkRel, SlotInitialized, hm, hi, he, ih]
    exact (transfer _ _).symm ▸ hsaved
  · dsimp only [withPC]
    simpa only [withPC, he, hv, hr 18 (by decide) (by decide) (by decide) (by decide),
      hr 29 (by decide) (by decide) (by decide) (by decide)] using h.reserved

#print axioms dataRel_readOnly
end Validator.Lower.FragmentV1.Simulation.Expressions
