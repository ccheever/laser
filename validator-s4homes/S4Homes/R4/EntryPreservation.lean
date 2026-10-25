import S4Homes.R4.EntryCaptures
import Validator.Lower.FragmentV1.Simulation.Boundary.EntryPreservation

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/EntryPreservation.lean`; S3 source stays unchanged.
[inferred] Frame a captured full slot across the exact descriptor, parameter reload suffix. The only premises are bytewise address
separation and static register exclusions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep raw ABI saves through actual ingress scratch use.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false
attribute [-simp] Lower.exec_memory

def preparationWrites {ctx : Certificate.Context} (homes : EntryHomes ctx) : List Nat :=
  homes.beforeLevels.map (·.target) ++ homes.levelSlots.map (·.2) ++ [homes.savedBase.target]

theorem preparation_capture_frame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (off : Nat) (hb : raw.x 6 = a.frames)
    (hd : ∀ target ∈ preparationWrites entry.homes, DescriptorInit.Separate a.frames off target) :
    (Lower.execList (preparationCode entry.homes) raw).mem.readLE (a.frames+BitVec.ofNat 64 off) 8 =
      (Lower.execList (capture (rawSaveSlots entry.homes.arguments
        (entry.ctx.frame.offset+entry.ctx.frame.savedLink))) raw).mem.readLE (a.frames+BitVec.ofNat 64 off) 8 := by
  have before := slotFrame_descriptors a.frames off entry.homes.beforeLevels (by
    intro op hm
    apply hd
    simp only [preparationWrites,List.append_assoc,List.mem_append]
    exact Or.inl (List.mem_map.mpr ⟨op,hm,rfl⟩))
  have levels := slotFrame_capture a.frames off entry.homes.levelSlots
    (by intro slot hm; simp only [EntryHomes.levelSlots,List.mem_cons,List.not_mem_nil,or_false] at hm
        rcases hm with rfl | rfl <;> change (0 : Fin 31) ≠ 17 <;> decide)
    (by intro slot hm; apply hd
        simp only [preparationWrites,List.append_assoc,List.mem_append]
        exact Or.inr (Or.inl (List.mem_map.mpr ⟨slot,hm,rfl⟩)))
  have saved := slotFrame_descriptors a.frames off [entry.homes.savedBase] (by
    intro op hm
    have he := List.mem_singleton.mp hm
    subst op
    apply hd
    simp only [preparationWrites,List.append_assoc,List.mem_append]
    exact Or.inr (Or.inr (by simp)))
  have reloads := slotFrame_reload a.frames off
    (reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++ reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity)
    (preparation_laws p candidate image h entry).reloadRegisters
  have hs := slotFrame_append before (slotFrame_append
    (slotFrame_constant a.frames off (BitVec.ofNat 64 entry.ctx.program.entry.levelCount))
    (slotFrame_append levels (slotFrame_append saved reloads)))
  have hcaptured : (Lower.execList (capture (rawSaveSlots entry.homes.arguments
      (entry.ctx.frame.offset+entry.ctx.frame.savedLink))) raw).x 6 = a.frames :=
    (capture_other _ raw 6 (by decide)).trans hb
  have hm := (hs _ hcaptured).2
  simpa only [preparationCode,EntryHomes.ingressCode,DescriptorInit.code,List.flatMap_cons,
    List.flatMap_nil,List.append_nil,List.append_assoc,Lower.execList_append] using hm

#print axioms preparation_capture_frame
end Validator.Lower.FragmentV1.S4Homes.R4
