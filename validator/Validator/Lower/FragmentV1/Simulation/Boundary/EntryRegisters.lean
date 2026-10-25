import Validator.Lower.FragmentV1.Simulation.Boundary.EntryStorage

/-!
[inferred] The checked register assignment keeps the two scalar entry homes
in distinct registers. The final compact reload sequence therefore relates
both active parameter registers to the values in their captured slots.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — finish parameter ingress after all scratch use.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem home_register_exclusion (homes : List Home)
    (h : homes.Pairwise (fun x y => ∀ r, x.register = some r → y.register ≠ some r))
    (x y : Home) (hx : x ∈ homes) (hy : y ∈ homes) (hne : x ≠ y)
    (r : Fin 31) (hr : x.register = some r) : y.register ≠ some r := by
  let rel (x y : Home) := x = y ∨ ∀ r, x.register = some r → y.register ≠ some r
  have forward : homes.Pairwise rel := h.imp (fun {_ _} h => Or.inr h)
  have backward : homes.Pairwise (flip rel) := by
    apply h.imp
    intro x y h
    exact Or.inr (fun r hy hx => h r hx hy)
  rcases List.Pairwise.forall_of_forall_of_flip (fun x _ => (show rel x x from Or.inl rfl))
      forward backward hx hy with he | hreg
  · exact False.elim (hne he)
  · exact hreg r hr

theorem entry_parameter_registers (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (mem : Mem) (ir : Config) (hir : entryStart p a mem = .ok ir) :
    (reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
      reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity).Pairwise (fun x y => x.1 ≠ y.1) ∧
    (∀ slot ∈ reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
      reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity, slot.1 ≠ 6 ∧ slot.1 ≠ 17) := by
  obtain ⟨_,_,_,_,_,_,_,_,hregs,hregpairs⟩ := h.allocation.2.2.1 entry.ctx.frame entry.frameMember
  have hn := home_member _ _ _ entry.homes.logicalLengthLookup
  have hc := home_member _ _ _ entry.homes.tokenCapacityLookup
  have names := entryStart_input_names p a mem ir hir
  have ln := lookup_home_name _ _ _ entry.homes.logicalLengthLookup
  have cn := lookup_home_name _ _ _ entry.homes.tokenCapacityLookup
  have different : entry.homes.logicalLength ≠ entry.homes.tokenCapacity := by
    intro he
    have heq := congrArg Home.name he
    rw [ln,cn,entry.program] at heq
    exact names heq
  have exclusion := home_register_exclusion _ hregpairs _ _ hn hc different
  constructor
  · cases hrn : entry.homes.logicalLength.register <;> cases hrc : entry.homes.tokenCapacity.register
    all_goals simp [reloadHomeSlots,hrn,hrc]
    next r s =>
      intro he
      subst s
      exact exclusion r hrn hrc
  · intro slot hm
    rcases List.mem_append.mp hm with hm | hm
    · obtain ⟨r,hr,rfl⟩ := List.mem_map.mp hm
      have hr' : entry.homes.logicalLength.register = some r := by simpa using hr
      have allowed := (hregs _ hn r hr').1
      constructor <;> intro he <;> have val := congrArg Fin.val he <;> dsimp only at val <;> omega
    · obtain ⟨r,hr,rfl⟩ := List.mem_map.mp hm
      have hr' : entry.homes.tokenCapacity.register = some r := by simpa using hr
      have allowed := (hregs _ hc r hr').1
      constructor <;> intro he <;> have val := congrArg Fin.val he <;> dsimp only at val <;> omega

attribute [local irreducible] preparationCode Word.execute Lower.execList reload

theorem preparation_register_values (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    let body := Word.execute (preparationCode entry.homes) (lift p a raw)
    (∀ r, entry.homes.logicalLength.register = some r → body.machine.x r = BitVec.ofNat 64 a.n) ∧
    (∀ r, entry.homes.tokenCapacity.register = some r → body.machine.x r = BitVec.ofNat 64 a.tokenCapacity) := by
  let initial := entry.homes.ingressCode ++ compactConstant 0 0 ++ capture (zeroSlots entry.ctx.fn entry.ctx.frame)
  let slots := reloadHomeSlots entry.ctx.frame entry.homes.logicalLength ++
    reloadHomeSlots entry.ctx.frame entry.homes.tokenCapacity
  let mid := Lower.execList initial raw
  have hcode : preparationCode entry.homes = initial ++ reload slots := by
    simp only [preparationCode,initial,slots,List.append_assoc]
  have hb : mid.x 6 = a.frames := by
    simp only [mid,initial,Lower.execList_append,capture_other _ _ 6 (by decide),
      compactConstant_other _ 0 6 _ (by decide),ingress_base]
    exact he.2.2.2.2.2.2.2.2
  obtain ⟨hd,hr⟩ := entry_parameter_registers p candidate image h entry a raw.mem ir hir
  have loaded (slot : RegisterSlot) (hm : slot ∈ slots) :
      (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.x slot.1 =
        (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.mem.readLE (a.frames+BitVec.ofNat 64 slot.2) 8 := by
    rw [Word.execute_machine,hcode,Lower.execList_append,reload_mem]
    exact reload_value slots mid a.frames hb hr hd slot hm
  have values := preparation_parameter_values p candidate image h entry a raw ir he ha hir
  constructor
  · intro r hr
    have hm : (r,entry.ctx.frame.offset+entry.homes.logicalLength.offset) ∈ slots := by
      apply List.mem_append_left
      simp only [reloadHomeSlots,hr,Option.toList_some,List.map_cons,List.map_nil,List.mem_singleton]
    exact (loaded (r,entry.ctx.frame.offset+entry.homes.logicalLength.offset) hm).trans values.1.2
  · intro r hr
    have hm : (r,entry.ctx.frame.offset+entry.homes.tokenCapacity.offset) ∈ slots := by
      apply List.mem_append_right
      simp only [reloadHomeSlots,hr,Option.toList_some,List.map_cons,List.map_nil,List.mem_singleton]
    exact (loaded (r,entry.ctx.frame.offset+entry.homes.tokenCapacity.offset) hm).trans values.2.2

#print axioms preparation_register_values
end Validator.Lower.FragmentV1.Simulation.Boundary
