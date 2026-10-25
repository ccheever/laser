import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.CopyRegisters

/-!
[inferred] Match a successful source assignment to the caller's checked
home and identify the direct memory root of any borrowed destination.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source cell identity, not local spelling, determines result-copy aliases.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem write_binding_home (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (ctx : Context) (context : ContextAt p image ir ctx)
    (name : Name) (home : Home) (lookup : contextHome ctx name = .ok home)
    (value : Value) (state : State) (written : ir.frame.write ir.state name value = .ok state) :
    ∃ binding, binding ∈ ir.frame.bindings ∧ home.name = binding.decl.name ∧
      home.ty.accepts value = true ∧ state = ir.state.setCell binding.cell value ∧
      (home.indirect = true → SlotInitialized s (homeAddress a ctx.frame home) ∧
        ∃ caller ∈ olderCallers ir ir.frame, ∃ ancestor ∈ image.allocation.frames,
          ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
            ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
            (if home.indirect then s.machine.mem.readLE (homeAddress a ctx.frame home) 8 else homeAddress a ctx.frame home) = homeAddress a ancestor ah ∧
            ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) := by
  obtain ⟨binding, _, bound, bindingName, typed, stateEq⟩ := write_effect ir.frame ir.state state name value written
  obtain ⟨layout, member, function, bindings, _⟩ := related.current
  have contextMember := context.2.2.2.2.1
  have contextFunction := context.2.2.2.2.2.1
  have sameLayout := layout_unique p candidate image static layout ctx.frame member contextMember
    (function.trans contextFunction.symm)
  subst layout
  obtain ⟨actualHome, actualMember, actualName, actualTy, aliases, _⟩ := bindings binding bound
  have homeFacts := Expressions.contextHome_member p image ir ctx context name home lookup
  have homeEq := home_name_unique p candidate image static ir ir.frame related.frameShape.1 ctx.frame
    contextMember contextFunction actualHome home actualMember homeFacts.1
    (actualName.trans (bindingName.trans homeFacts.2.symm))
  subst actualHome
  exact ⟨binding, bound, actualName, actualTy.symm ▸ typed, stateEq, aliases⟩

theorem memory_cell_owner (image : Image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function)
    (binding : Binding) (bound : binding ∈ ir.frame.bindings) (home : Home) (homeMember : home ∈ layout.homes)
    (name : home.name = binding.decl.name)
    (mode : home.indirect = true ∨ home.register = none)
    (aliases : home.indirect = true → SlotInitialized s (homeAddress a layout home) ∧
      ∃ caller ∈ olderCallers ir ir.frame, ∃ ancestor ∈ image.allocation.frames,
        ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
          ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
          (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home) = homeAddress a ancestor ah ∧
          ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) :
    ∃ owner : CellAddress image a ir binding.cell home.ty (resultTarget a s layout home),
      owner.home.register = none := by
  cases indirect : home.indirect with
  | false =>
    have memory : home.register = none := mode.resolve_left (by simp [indirect])
    exact ⟨⟨ir.frame, by simp, layout, member, function, binding, bound, rfl, home, homeMember,
      name, rfl, indirect, by simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]⟩, memory⟩
  | true =>
    obtain ⟨_, caller, older, ancestor, ancestorMember, ancestorFunction, ah, ahMember,
      direct, memory, ty, address, b, bMember, bName, bCell⟩ := aliases indirect
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir ir.frame caller older, rfl⟩)
    exact ⟨⟨caller.frame, active, ancestor, ancestorMember, ancestorFunction, b, bMember, bCell,
      ah, ahMember, bName.symm, ty, direct, by simpa only [resultTarget] using address⟩, memory⟩

#print axioms write_binding_home
#print axioms memory_cell_owner
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
