import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.RegisterWrite
import S4Homes.R3.HomeRead

/-!
[observed] Syntax port of `S4Homes/R3/Data/WriteExecution.lean` to the atomic recipe builder.

[inferred] S3's owner extraction and safe encoded write are adapted to the
wide recipe. Pointer reads require initialization; destination stores establish
it. Suspended-register initialization survives by store monotonicity.
-- @ref LLP 0002.003#118-s4-the-route — execute defined-only home writes through all aliases.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem binding_write_target (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (hb : binding ∈ ir.frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (_ty : home.ty = binding.decl.ty)
    (stored : home.indirect = true ∨ home.register = none) :
    ∃ owner : CellAddress image a ir binding.cell home.ty (resultTarget a s layout home),
      owner.home.register = none := by
  obtain ⟨actual, ham, haname, haty, aliases, _⟩ := bindings binding hb
  have same := home_name_unique p candidate image static ir ir.frame related.frameShape.1 layout hl function
    actual home ham hm (haname.trans name.symm)
  subst actual
  cases indirect : home.indirect with
  | false =>
    have memory : home.register = none := stored.resolve_left (by simp [indirect])
    let owner : CellAddress image a ir binding.cell home.ty (resultTarget a s layout home) :=
      ⟨ir.frame, by simp, layout, hl, function, binding, hb, rfl, home, hm, name, rfl, indirect,
        by simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]⟩
    exact ⟨owner, memory⟩

  | true =>
    obtain ⟨_, caller, older, ancestor, ha, af, ah, hah, direct, memory, aty, address, b, hb, bname, cell⟩ := aliases indirect
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir ir.frame caller older, rfl⟩)
    let owner : CellAddress image a ir binding.cell home.ty (resultTarget a s layout home) :=
      ⟨caller.frame, active, ancestor, ha, af, b, hb, cell, ah, hah, bname.symm, aty, direct, address⟩
    exact ⟨owner, memory⟩


theorem encoded_memory_write (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (homes : HomeLaws)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (hb : binding ∈ ir.frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (ty : home.ty = binding.decl.ty) (value : Value)
    (typed : binding.decl.ty.accepts value = true) (valueAt : s.machine.x 0 = valueBits value)
    (stored : home.indirect = true ∨ home.register = none)
    (located : Word.Located image (writeHomeCode layout home) s) :
    Word.Segment image s (Word.execute (writeHomeCode layout home) s) ∧
      DataRel p image a (withCell ir binding.cell value) (Word.execute (writeHomeCode layout home) s) := by
  obtain ⟨pc, related⟩ := data
  have scalar := home_scalar p candidate image static layout hl home hm
  have typedHome : home.ty.accepts value = true := ty ▸ typed
  obtain ⟨owner, memory⟩ := binding_write_target p candidate image static a ir (withPC s pc) related
    layout hl function bindings binding hb home hm name ty stored
  have preserved := Word.reserved_execute (writeHomeCode layout home) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  have noRegisters (r : Fin 31) (bounds : 9 ≤ r.val ∧ r.val ≤ 15 ∨ 19 ≤ r.val ∧ r.val ≤ 28) :
      (Word.execute (writeHomeCode layout home) s).machine.x r = s.machine.x r := by
    rw [Word.execute_machine]
    apply writeHome_other layout home s.machine r
      (by intro eq; have := congrArg Fin.val eq; change r.val = 16 at this; omega)
      (by intro eq; have := congrArg Fin.val eq; change r.val = 17 at this; omega)
    intro assigned register
    cases indirect : home.indirect with
    | true =>
      have direct := (allocated_register_bounds p image.allocation static.allocation layout hl home hm assigned register).2
      rw [direct] at indirect
      contradiction
    | false =>
      have none := stored.resolve_left (by simp [indirect])
      rw [none] at register
      contradiction
  have base : s.machine.x 6 = a.frames := related.frameBase
  have target : resultTarget a s layout home = homeAddress a owner.layout owner.home := owner.address
  have region : frameRegion p a ∈ s.entry.regions := by
    rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
    exact privateFrameRegion_mem p a
  have safe : Word.Safe (writeHomeCode layout home) s := by
    unfold writeHomeCode
    split
    · rename_i indirect
      obtain ⟨actual, ham, haname, _, aliases, _⟩ := bindings binding hb
      have same := home_name_unique p candidate image static ir ir.frame related.frameShape.1 layout hl function
        actual home ham hm (haname.trans name.symm)
      subst actual
      have pointer := (aliases indirect).1
      apply (Word.safe_append _ _ s).mpr
      refine ⟨compactSlot_safe p a s 16 _ true related.frameBase region related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation layout hl home.offset (home_is_slot _ _ hm))
        (fun _ => pointer), ?_⟩
      let middle := Word.execute (compactMemoryAt true .x 16 6 (layout.offset+home.offset)) s
      have address : middle.machine.x 16 + BitVec.ofNat 64 0 = resultTarget a s layout home := by
        rw [Word.execute_machine, compactMemoryAt_load _ .x 16 6 _ (by decide) (by decide)]
        simp only [resultTarget, indirect, ite_true, base, homeAddress,
          Arm64.Size.bytes, BitVec.setWidth_eq, BitVec.add_zero]
      apply compactMemory_safe middle false .x 0 16 0 (by decide) (by decide)
      have allowed := slot_access p a s (owner.layout.offset+owner.home.offset) false related.frameBase region
        related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation owner.layout owner.member owner.home.offset
          (home_is_slot _ _ owner.homeMember)) (by simp)
      rw [address, target]
      have middleEntry : middle.entry = s.entry := Word.execute_entry _ _
      simpa only [FragmentV1Machine.AccessAllowed, middleEntry, homeAddress, Bool.false_eq_true, ite_false] using allowed
    · rename_i direct
      have register : home.register = none := stored.resolve_left direct
      rw [register]
      exact homes.safe p a s 0 _ related.frameBase region related.artifactEntry.frameNoWrap
        (allocation_slot_bound p image.allocation static.allocation layout hl home.offset (home_is_slot _ _ hm))
  refine ⟨⟨_, rfl, located, safe⟩, ?_⟩
  apply dataRel_memory_setCell p candidate image static a ir (withPC s pc) _ related binding.cell home.ty
    (resultTarget a s layout home) value owner memory typedHome
    (writeHome_read a layout home s value scalar related.frameBase typedHome valueAt stored)
    (writeHome_bits a layout home s value related.frameBase valueAt stored)
  · intro address outside
    exact (writeHome_outside a layout home s related.frameBase address outside).1
  · exact writeHome_initializes homes a layout home s related.frameBase stored
  · intro address outside
    exact (writeHome_outside a layout home s related.frameBase address outside).2
  · intro address old
    exact Word.execute_initialized _ _ _ old
  · exact Word.execute_entry _ _
  · intro l hl h hh r hr
    exact noRegisters r (allocated_register_bounds p image.allocation static.allocation l hl h hh r hr).1
  · exact preserved.2.1
  · exact preserved.1
  · exact preserved.2.2

#print axioms encoded_memory_write
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data