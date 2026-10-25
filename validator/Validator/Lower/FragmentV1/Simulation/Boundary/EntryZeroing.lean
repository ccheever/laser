import Validator.Lower.FragmentV1.Simulation.Boundary.EntryParameters

/-!
[inferred] Every nonparameter home is initialized by the actual compact
zero-store sequence. Pairwise slot separation comes from AllocationValid;
final parameter reloads leave both memory and initialization unchanged.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — zero the full physical home before a narrow first assignment.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false
attribute [-simp] Lower.exec_memory

theorem ingress_base {ctx : Certificate.Context} (homes : EntryHomes ctx) (s : Arm64.State) :
    (Lower.execList homes.ingressCode s).x 6 = s.x 6 := by
  simp only [EntryHomes.ingressCode,Lower.execList_append,DescriptorInit.Op.base,
    capture_other _ _ 6 (by decide),DescriptorInit.code_base,
    compactConstant_other _ 0 6 _ (by decide)]

theorem zeroSlots_disjoint (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64) :
    SlotsDisjoint a.frames (zeroSlots entry.ctx.fn entry.ctx.frame) := by
  have hs := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have homes : (entry.ctx.frame.homes.map (·.offset)).Pairwise
      (fun x y => x+8 ≤ y ∨ y+8 ≤ x) := by
    have hg := hs.2.2.2.2.2.2.1
    unfold FunctionFrame.slots at hg
    exact (List.pairwise_append.mp (List.pairwise_append.mp (List.pairwise_append.mp
      (List.pairwise_append.mp hg).1).1).1).1
  apply slotsDisjoint_of_offsets a.frames _ p.entry.frameBytes hn
    (preparation_laws p candidate image h entry).zeroBounds
  apply List.pairwise_map.mpr
  have pair := List.pairwise_map.mp homes
  apply (pair.filter (fun home => !isParameter entry.ctx.fn home)).imp
  intro x y hg
  rcases hg with hg | hg
  · exact Or.inl (by dsimp only; omega)
  · exact Or.inr (by dsimp only; omega)

attribute [local irreducible] preparationCode Word.execute capture Lower.execList

theorem preparation_zero_values (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (home : Home) (hm : home ∈ entry.ctx.frame.homes.filter (fun home => !isParameter entry.ctx.fn home)) :
    let body := Word.execute (preparationCode entry.homes) (lift p a raw)
    SlotInitialized body (homeAddress a entry.ctx.frame home) ∧
      body.machine.mem.readLE (homeAddress a entry.ctx.frame home) 8 = 0 := by
  let s0 := lift p a raw
  let s1 := Word.execute entry.homes.ingressCode s0
  let s2 := Word.execute (compactConstant 0 0) s1
  let slots := zeroSlots entry.ctx.fn entry.ctx.frame
  let s3 := Word.execute (capture slots) s2
  let reloads := reload (reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
    reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity)
  have hcode : preparationCode entry.homes = entry.homes.ingressCode ++ compactConstant 0 0 ++ capture slots ++ reloads := by
    simp only [preparationCode,slots,reloads,List.append_assoc]
  have hb0 : raw.x 6 = a.frames := he.2.2.2.2.2.2.2.2
  have hb1 : s1.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (ingress_base entry.homes raw).trans hb0
  have hb2 : s2.machine.x 6 = a.frames := by
    rw [Word.execute_machine]
    exact (compactConstant_other s1.machine 0 6 0 (by decide)).trans hb1
  have slotMember : (0,entry.ctx.frame.offset+home.offset) ∈ slots := List.mem_map.mpr ⟨home,hm,rfl⟩
  have hinit := capture_initialized slots s2 (0,entry.ctx.frame.offset+home.offset) slotMember
  have hvalue := capture_value slots s2.machine a.frames hb2
    (zeroSlots_disjoint p candidate image h entry a ha.frameNoWrap)
    (by intro slot hs; obtain ⟨location,_,rfl⟩ := List.mem_map.mp hs
        change (0 : Fin 31) ≠ 17; decide)
    (0,entry.ctx.frame.offset+home.offset) slotMember
  have hz : s2.machine.x 0 = 0 := by
    rw [Word.execute_machine]
    exact compactConstant_value s1.machine 0 0
  rw [hz] at hvalue
  constructor
  · change SlotInitialized (Word.execute (preparationCode entry.homes) s0) _
    rw [hcode,Word.execute_append,Word.execute_append,Word.execute_append]
    simpa only [hb2,homeAddress,SlotInitialized] using (fun j hj => Word.execute_initialized reloads s3 _ (hinit j hj))
  · change (Word.execute (preparationCode entry.homes) s0).machine.mem.readLE _ 8 = 0
    rw [hcode,Word.execute_append,Word.execute_append,Word.execute_append,Word.execute_machine,reload_mem,Word.execute_machine]
    exact hvalue

#print axioms zeroSlots_disjoint
#print axioms preparation_zero_values
end Validator.Lower.FragmentV1.Simulation.Boundary
