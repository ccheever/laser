import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.CellMemory

/-!
[inferred] A register cell has exactly one binding in the current frame;
borrowed aliases are excluded because their direct roots are memory homes.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — update active register destinations without changing unrelated cells or inactive callers.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem register_binding_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr)
    (owner : CellAddress image a ir cell ty addr) (current : owner.frame = ir.frame)
    (r : Fin 31) (register : owner.home.register = some r)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (binding : Binding) (bound : binding ∈ frame.bindings) (home : Home) (homeMember : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (changed : binding.cell = cell)
    (aliases : home.indirect = true → SlotInitialized s (homeAddress a layout home) ∧
      ∃ caller ∈ olderCallers ir frame, ∃ ancestor ∈ image.allocation.frames,
        ancestor.function = caller.frame.function ∧ ∃ ah ∈ ancestor.homes,
          ah.indirect = false ∧ ah.register = none ∧ ah.ty = home.ty ∧
          (if home.indirect then s.machine.mem.readLE (homeAddress a layout home) 8 else homeAddress a layout home) = homeAddress a ancestor ah ∧
          ∃ b ∈ caller.frame.bindings, b.decl.name = ah.name ∧ b.cell = binding.cell) :
    frame = ir.frame ∧ layout = owner.layout ∧ home = owner.home := by
  cases indirect : home.indirect with
  | false =>
    have cellEq := changed.trans owner.sameCell.symm
    have frames := direct_owner_unique p candidate image static a ir s related frame owner.frame active owner.active
      layout owner.layout member owner.member function owner.function binding owner.binding bound owner.bound
      home owner.home homeMember owner.homeMember name owner.name indirect owner.direct cellEq
    have homes := direct_owner_home_unique p candidate image static a ir s related frame owner.frame active owner.active
      layout owner.layout member owner.member function owner.function binding owner.binding bound owner.bound
      home owner.home homeMember owner.homeMember name owner.name indirect owner.direct cellEq
    exact ⟨frames.1.trans current, homes⟩
  | true =>
    obtain ⟨_, caller, older, ancestor, ancestorMember, ancestorFunction, ah, ahMember,
      direct, memory, _, _, b, bMember, bName, bCell⟩ := aliases indirect
    have activeAncestor : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir frame caller older, rfl⟩)
    have homes := direct_owner_home_unique p candidate image static a ir s related caller.frame owner.frame
      activeAncestor owner.active ancestor owner.layout ancestorMember owner.member ancestorFunction owner.function
      b owner.binding bMember owner.bound ah owner.home ahMember owner.homeMember bName.symm owner.name
      direct owner.direct (bCell.trans (changed.trans owner.sameCell.symm))
    rw [homes.2, register] at memory
    cases memory

theorem register_home_unique (p : Program) (allocation : AllocationCandidate) (valid : AllocationValid p allocation)
    (layout : FunctionFrame) (member : layout ∈ allocation.frames) (left right : Home)
    (hl : left ∈ layout.homes) (hr : right ∈ layout.homes) (r : Fin 31)
    (lr : left.register = some r) (rr : right.register = some r) : left = right := by
  classical
  by_cases same : left = right
  · exact same
  · have pairs := (valid.2.2.1 layout member).2.2.2.2.2.2.2.2.2
    have separate := pairwise_symmetric_mem layout.homes _ pairs
      (fun a b hab q hbr har => hab q har hbr) left right hl hr same
    exact False.elim (separate r lr rr)

theorem bindingRel_setCell_register (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (cell : Nat) (ty : Ty) (addr : Addr) (value : Value)
    (owner : CellAddress image a ir cell ty addr) (current : owner.frame = ir.frame)
    (r : Fin 31) (register : owner.home.register = some r) (typed : ty.accepts value = true)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (written : t.machine.x r = valueBits value)
    (registers : ∀ q : Fin 31, (9 ≤ q.val ∧ q.val ≤ 15 ∨ 19 ≤ q.val ∧ q.val ≤ 28) →
      q ≠ r → t.machine.x q = s.machine.x q)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (flag : Bool) (mode : flag = true ↔ frame = ir.frame)
    (bindings : BindingRel image a ir s frame layout flag) :
    BindingRel image a (withCell ir cell value) t frame layout flag := by
  intro binding bound
  obtain ⟨home, homeMember, name, homeTy, aliases, values⟩ := bindings binding bound
  refine ⟨home, homeMember, name, homeTy, ?_, ?_⟩
  · simpa only [memory, initialized, SlotInitialized, withCell, olderCallers] using aliases
  · intro observed observedCell
    by_cases changed : binding.cell = cell
    · have observedValue : value = observed := by
        simpa only [withCell, State.setCell, changed, ite_true, Option.some.injEq] using observedCell
      subst observed
      obtain ⟨sameFrame, sameLayout, sameHome⟩ := register_binding_unique p candidate image static a ir s
        related cell ty addr owner current r register frame active layout member function binding bound home homeMember name changed aliases
      have type : binding.decl.ty = ty := homeTy.symm.trans ((congrArg Home.ty sameHome).trans owner.scalarType)
      refine ⟨type.symm ▸ typed, ?_⟩
      have flagEq := mode.mpr sameFrame
      simpa only [sameHome, flagEq, register, owner.direct, Option.isSome_some, Bool.true_and,
        Bool.not_false, ite_true, Option.getD_some] using written
    · have oldCell : ir.state.cells binding.cell = some observed := by
        simpa only [withCell, State.setCell, changed, ite_false] using observedCell
      obtain ⟨accepted, stored⟩ := values observed oldCell
      refine ⟨accepted, ?_⟩
      by_cases allocated : (flag && home.register.isSome && !home.indirect) = true
      · simp only [allocated, ite_true] at stored ⊢
        cases homeRegister : home.register with
        | none => simp [homeRegister] at allocated
        | some q =>
          simp only [homeRegister, Option.getD_some] at stored ⊢
          have different : q ≠ r := by
            intro equal
            subst q
            have flagTrue := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp allocated).1).1
            have sameFrame := mode.mp flagTrue
            have sameLayout := layout_unique p candidate image static layout owner.layout member owner.member
              (function.trans ((congrArg Frame.function sameFrame).trans
                ((congrArg Frame.function current).symm.trans owner.function.symm)))
            subst layout
            have sameHome := register_home_unique p image.allocation static.allocation owner.layout owner.member
              home owner.home homeMember owner.homeMember r homeRegister register
            have frameEq : frame = owner.frame := sameFrame.trans current.symm
            have ownerMember : owner.binding ∈ frame.bindings := frameEq.symm ▸ owner.bound
            have names := frame_binding_names static {ir with frame}
              (active_frame_shape p image a ir s related frame active)
            have sameBinding := key_injective (·.decl.name) frame.bindings names binding owner.binding bound ownerMember
              (name.symm.trans ((congrArg Home.name sameHome).trans owner.name))
            exact changed ((congrArg Binding.cell sameBinding).trans owner.sameCell)
          exact (registers q
            (allocated_register_bounds p image.allocation static.allocation layout member home homeMember q homeRegister).1
            different).trans stored
      · simp only [allocated, Bool.false_eq_true, ite_false] at stored ⊢
        simpa only [memory, initialized, SlotInitialized] using stored

#print axioms bindingRel_setCell_register
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
