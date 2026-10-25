import Validator.Lower.FragmentV1.Simulation.Statements.Data.CellWrite

/-!
[inferred] Execute the compact home write from a related body state. The
memory case reuses the unique owner witness even for forwarded inout homes.
-- @ref LLP 0002.003#34-producers — connect typed writes to located, safe encoded execution.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Data
open Showcase.FragmentV1 Recipe Simulation.Frames
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem writeHome_other (layout : FunctionFrame) (home : Home) (s : Arm64.State) (r : Fin 31)
    (scalar : home.ty ≠ .lane128)
    (nonpointer : r ≠ 16) (nonscratch : r ≠ 17)
    (unassigned : ∀ assigned, home.register = some assigned → r ≠ assigned) :
    (Lower.execList (compactWriteHome layout home 0) s).x r = s.x r := by
  unfold compactWriteHome
  split
  · rw [Lower.execList_append, compactMemoryAt_store_other _ _ _ _ _ _ (scalarSize_ne_q _ scalar) nonscratch]
    exact compactMemoryAt_load_other _ _ _ _ _ _ (by decide) nonpointer nonscratch
  · cases register : home.register with
    | none => exact compactMemoryAt_store_other _ _ _ _ _ _ (scalarSize_ne_q _ scalar) nonscratch
    | some assigned => simp [move_correct, write_reg_other, unassigned assigned register]

theorem writeHome_initialized (a : EntryInput) (layout : FunctionFrame) (home : Home)
    (s : FragmentV1Machine.State) (scalar : home.ty ≠ .lane128)
    (base : s.machine.x 6 = a.frames) (target : SlotInitialized s (resultTarget a s layout home)) :
    (Word.execute (compactWriteHome layout home 0) s).initialized = s.initialized := by
  funext address
  by_cases inside : ∃ j, j < 8 ∧ address = resultTarget a s layout home+BitVec.ofNat 64 j
  · obtain ⟨j, hj, rfl⟩ := inside
    have old := target j hj
    exact (Word.execute_initialized _ _ _ old).trans old.symm
  · exact (writeHome_outside a layout home s scalar base address (fun j hj equal =>
      inside ⟨j, Nat.lt_of_lt_of_le hj (scalar_size_bytes home.ty scalar).2, equal⟩)).2

theorem binding_write_target (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (hb : binding ∈ ir.frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (_ty : home.ty = binding.decl.ty)
    (stored : home.indirect = true ∨ home.register = none) :
    ∃ owner : CellAddress image a ir binding.cell home.ty (resultTarget a s layout home),
      owner.home.register = none ∧ SlotInitialized s (resultTarget a s layout home) ∧
      s.machine.mem.readLE (resultTarget a s layout home) 8 =
        valueBits (home.ty.read s.machine.mem (resultTarget a s layout home)) := by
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
    have storage := related.homeStorage ir.frame (by simp) layout hl function home hm
    exact ⟨owner, memory, by simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false] using storage.1,
      by simpa only [resultTarget, indirect, Bool.false_eq_true, ite_false] using storage.2 indirect memory⟩
  | true =>
    obtain ⟨_, caller, older, ancestor, ha, af, ah, hah, direct, memory, aty, address, b, hb, bname, cell⟩ := aliases indirect
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir ir.frame caller older, rfl⟩)
    let owner : CellAddress image a ir binding.cell home.ty (resultTarget a s layout home) :=
      ⟨caller.frame, active, ancestor, ha, af, b, hb, cell, ah, hah, bname.symm, aty, direct, address⟩
    have storage := related.homeStorage caller.frame active ancestor ha af ah hah
    refine ⟨owner, memory, ?_, ?_⟩
    · rw [show resultTarget a s layout home = homeAddress a ancestor ah from address]
      exact storage.1
    · rw [show resultTarget a s layout home = homeAddress a ancestor ah from address, ← aty]
      exact storage.2 direct memory

theorem encoded_memory_write (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (layout : FunctionFrame) (hl : layout ∈ image.allocation.frames)
    (function : layout.function = ir.frame.function) (bindings : BindingRel image a ir s ir.frame layout true)
    (binding : Binding) (hb : binding ∈ ir.frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (ty : home.ty = binding.decl.ty) (value : Value)
    (typed : binding.decl.ty.accepts value = true) (valueAt : s.machine.x 0 = valueBits value)
    (stored : home.indirect = true ∨ home.register = none)
    (located : Word.Located image (compactWriteHome layout home 0) s) :
    Word.Segment image s (Word.execute (compactWriteHome layout home 0) s) ∧
      DataRel p image a (withCell ir binding.cell value) (Word.execute (compactWriteHome layout home 0) s) := by
  obtain ⟨pc, related⟩ := data
  have scalar := home_scalar p candidate image static layout hl home hm
  have typedHome : home.ty.accepts value = true := ty ▸ typed
  obtain ⟨owner, memory, initialized, canonical⟩ := binding_write_target p candidate image static a ir (withPC s pc) related
    layout hl function bindings binding hb home hm name ty stored
  have preserved := Word.reserved_execute (compactWriteHome layout home 0) s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  have noRegisters (r : Fin 31) (bounds : 9 ≤ r.val ∧ r.val ≤ 15 ∨ 19 ≤ r.val ∧ r.val ≤ 28) :
      (Word.execute (compactWriteHome layout home 0) s).machine.x r = s.machine.x r := by
    rw [Word.execute_machine]
    apply writeHome_other layout home s.machine r scalar (by intro eq; have := congrArg Fin.val eq; change r.val = 16 at this; omega)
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
  refine ⟨⟨_, rfl, located, ?_⟩, ?_⟩
  · refine writeHome_safe p a s layout home related.frameBase ?_ related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation layout hl home.offset (home_is_slot _ _ hm))
      (related.homeStorage ir.frame (by simp) layout hl function home hm).1 scalar ?_
    · rw [show s.entry.regions = entryRegions p a from related.snapshot.2]
      exact privateFrameRegion_mem p a
    · intro indirect
      -- The unique name selects the same home as the recipe.
      obtain ⟨actual, ham, haname, _, _, allowed, _⟩ := binding_home_storage p candidate image static a ir (withPC s pc) related
        ir.frame (by simp) layout hl function true bindings binding hb
      have same := home_name_unique p candidate image static ir ir.frame related.frameShape.1 layout hl function
        actual home ham hm (haname.trans name.symm)
      subst actual
      simpa only [resultTarget, indirect, ite_true, FragmentV1Machine.AccessAllowed, withPC] using allowed
  · apply dataRel_memory_setCell p candidate image static a ir (withPC s pc) _ related binding.cell home.ty
      (resultTarget a s layout home) value owner memory typedHome
      (writeHome_read a layout home s value scalar related.frameBase typedHome valueAt stored)
      (writeHome_bits a layout home s value scalar related.frameBase typedHome valueAt stored canonical)
    · intro address outside
      exact (writeHome_outside a layout home s scalar related.frameBase address
        (fun j hj => outside j (Nat.lt_of_lt_of_le hj (scalar_size_bytes home.ty scalar).2))).1
    · exact writeHome_initialized a layout home s scalar related.frameBase initialized
    · exact Word.execute_entry _ _
    · intro l hl h hh r hr
      exact noRegisters r (allocated_register_bounds p image.allocation static.allocation l hl h hh r hr).1
    · exact preserved.2.1
    · exact preserved.1
    · exact preserved.2.2

#print axioms encoded_memory_write
end Validator.Lower.FragmentV1.Simulation.Statements.Data
