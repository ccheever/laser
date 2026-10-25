import Validator.Lower.FragmentV1.Simulation.Boundary.EntryCaptures

/-!
[inferred] Frame a captured full slot across the exact descriptor, zeroing
and parameter reload suffix. The only premises are bytewise address
separation and static register exclusions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep raw ABI saves through actual ingress scratch use.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false
attribute [-simp] Lower.exec_memory

def SlotFrame (base : Addr) (off : Nat) (code : List Arm64.Instr) : Prop :=
  ∀ s : Arm64.State, s.x 6 = base →
    (Lower.execList code s).x 6 = base ∧
    (Lower.execList code s).mem.readLE (base+BitVec.ofNat 64 off) 8 =
      s.mem.readLE (base+BitVec.ofNat 64 off) 8

theorem slotFrame_append {base : Addr} {off : Nat} {xs ys : List Arm64.Instr}
    (hx : SlotFrame base off xs) (hy : SlotFrame base off ys) : SlotFrame base off (xs++ys) := by
  intro s hb
  obtain ⟨hb',hm⟩ := hx s hb
  obtain ⟨hb'',hm'⟩ := hy (Lower.execList xs s) hb'
  simpa only [Lower.execList_append] using And.intro hb'' (hm'.trans hm)

theorem slotFrame_constant (base : Addr) (off : Nat) (value : Addr) :
    SlotFrame base off (compactConstant 0 value) := by
  intro s hb
  exact ⟨(compactConstant_other s 0 6 value (by decide)).trans hb,
    congrArg (fun mem => mem.readLE (base+BitVec.ofNat 64 off) 8) (compactConstant_mem s 0 value)⟩

theorem slotFrame_capture (base : Addr) (off : Nat) (slots : List RegisterSlot)
    (hr : ∀ slot ∈ slots, slot.1 ≠ 17)
    (hd : ∀ slot ∈ slots, DescriptorInit.Separate base off slot.2) : SlotFrame base off (capture slots) := by
  intro s hb
  exact ⟨(capture_other slots s 6 (by decide)).trans hb,
    capture_read_frame slots s base _ 8 hb hr hd⟩

theorem slotFrame_descriptors (base : Addr) (off : Nat) (ops : List DescriptorInit.Op)
    (hd : ∀ op ∈ ops, DescriptorInit.Separate base off op.target) :
    SlotFrame base off (DescriptorInit.code ops) := by
  intro s hb
  exact ⟨(DescriptorInit.code_base ops s).trans hb,DescriptorInit.code_read_frame ops s base off hb hd⟩

theorem slotFrame_reload (base : Addr) (off : Nat) (slots : List RegisterSlot)
    (hr : ∀ slot ∈ slots, slot.1 ≠ 6) : SlotFrame base off (reload slots) := by
  intro s hb
  exact ⟨(reload_other slots s 6 (by decide) (fun slot hm => Ne.symm (hr slot hm))).trans hb,
    congrArg (fun mem => mem.readLE (base+BitVec.ofNat 64 off) 8) (reload_mem slots s)⟩

def preparationWrites {ctx : Certificate.Context} (homes : EntryHomes ctx) : List Nat :=
  homes.beforeLevels.map (·.target) ++ homes.levelSlots.map (·.2) ++ [homes.savedBase.target] ++
    (zeroSlots ctx.fn ctx.frame).map (·.2)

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
    exact Or.inr (Or.inr (Or.inl (by simp))))
  have zeroes := slotFrame_capture a.frames off (zeroSlots entry.ctx.fn entry.ctx.frame)
    (by intro slot hm; obtain ⟨home,_,rfl⟩ := List.mem_map.mp hm; change (0 : Fin 31) ≠ 17; decide)
    (by intro slot hm; apply hd
        simp only [preparationWrites,List.append_assoc,List.mem_append]
        exact Or.inr (Or.inr (Or.inr (List.mem_map.mpr ⟨slot,hm,rfl⟩))))
  have reloads := slotFrame_reload a.frames off
    (reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++ reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity)
    (preparation_laws p candidate image h entry).reloadRegisters
  have hs := slotFrame_append before (slotFrame_append
    (slotFrame_constant a.frames off (BitVec.ofNat 64 entry.ctx.program.entry.levelCount))
    (slotFrame_append levels (slotFrame_append saved (slotFrame_append (slotFrame_constant a.frames off 0)
      (slotFrame_append zeroes reloads)))))
  have hcaptured : (Lower.execList (capture (rawSaveSlots entry.homes.arguments
      (entry.ctx.frame.offset+entry.ctx.frame.savedLink))) raw).x 6 = a.frames :=
    (capture_other _ raw 6 (by decide)).trans hb
  have hm := (hs _ hcaptured).2
  simpa only [preparationCode,EntryHomes.ingressCode,DescriptorInit.code,List.flatMap_cons,
    List.flatMap_nil,List.append_nil,List.append_assoc,Lower.execList_append] using hm

#print axioms preparation_capture_frame
end Validator.Lower.FragmentV1.Simulation.Boundary
