import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SourceArguments

/-!
[inferred] The source-side setup invariant keeps declarations and cell
identities explicit. Reservations prevent a later value argument from writing
through an earlier borrow, and unsupplied fresh locals remain undefined.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain fresh callee state throughout left-to-right preparation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem prepareArg_undefined (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (run : prepareArg caller before param arg = .ok after)
    (cells : (before.callee.bindings.map (·.cell)).Nodup) (undefined : UnsuppliedUndefined before) :
    UnsuppliedUndefined after := by
  cases argumentTransfer caller before after param arg run with
  | value name expr value state unsupplied evaluated written =>
    obtain ⟨target, found, targetMember, targetName, typed, stateEq⟩ :=
      write_effect before.callee before.state state name value written
    intro binding member absent
    have oldAbsent : binding.decl.name ∉ before.supplied := by
      intro supplied
      exact absent (List.mem_cons_of_mem _ supplied)
    have different : binding.cell ≠ target.cell := by
      intro same
      have sameBinding := key_injective (·.cell) before.callee.bindings cells binding target member targetMember same
      apply absent
      rw [sameBinding, targetName]
      exact List.mem_cons_self
    change state.cells binding.cell = none
    rw [stateEq]
    change (if binding.cell = target.cell then some value else before.state.cells binding.cell) = none
    rw [if_neg different]
    exact undefined binding member oldAbsent
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    exact undefined
  | inout names actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    intro binding member absent
    change binding ∈ forwardBindings before.callee.bindings targets sources at member
    unfold forwardBindings at member
    obtain ⟨original, originalMember, rfl⟩ := List.mem_map.mp member
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none =>
      simp only [selected] at absent ⊢
      apply undefined original originalMember
      intro supplied
      exact absent (List.mem_append_right _ supplied)
    | some pair =>
      rcases pair with ⟨destination, owner⟩
      have pairMember := List.mem_of_find?_eq_some selected
      have destinationMember := (List.of_mem_zip pairMember).1
      have named : destination.decl.name = original.decl.name := by simpa using List.find?_some selected
      have supplied : original.decl.name ∈ names := by
        rw [← named]
        exact rootBindings_names before.callee names targets target destination destinationMember
      have contradiction := absent (by simpa only [selected] using List.mem_append_left before.supplied supplied)
      exact False.elim contradiction

structure SourcePrepared (fn : Function) (limit : Nat) (caller : Frame)
    (initial : State) (prepared : Prepared) : Prop where
  declarations : prepared.callee.bindings.map (·.decl) = fn.locals
  names : (prepared.callee.bindings.map (·.decl.name)).Nodup
  cells : (prepared.callee.bindings.map (·.cell)).Nodup
  borrowed : Borrowed limit caller prepared
  undefined : UnsuppliedUndefined prepared
  oldCells : ∀ cell, cell < limit → prepared.state.cells cell = initial.cells cell

theorem sourcePrepared_allocate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (fn : Function) (lookup : p.function fn.name = .ok fn) (frame : Frame) (state : State)
    (run : allocateFrame fn ir.state = .ok (frame, state)) :
    SourcePrepared fn ir.state.nextCell ir.frame ir.state {callee := frame, state} := by
  have declarations := allocateFrame_declarations fn ir.state state frame run
  let ghost : Config := {ir with frame := {ir.frame with function := fn.name}}
  obtain ⟨ctx, context⟩ := lookup_context static ghost fn lookup
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.1.symm.trans lookup)
  have fnNames := context_local_names p image ghost ctx context
  rw [fnEq] at fnNames
  refine ⟨declarations, ?_, allocateFrame_cells_nodup fn ir.state state frame run, ?_,
    allocate_unsupplied p image a ir s related fn frame state run, ?_⟩
  · have names := congrArg (List.map Local.name) declarations
    have names : frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
      simpa only [List.map_map, Function.comp_def] using names
    rw [names]
    exact fnNames
  · intro binding member old
    have bound := (allocateFrame_cell_bounds fn ir.state state frame run binding member).1
    omega
  · intro cell old
    rw [(allocateFrame_effect fn ir.state frame state run).2.2.2]

theorem sourcePrepared_arg (fn : Function) (limit : Nat) (caller : Frame) (initial : State)
    (before after : Prepared) (param : Param) (arg : CallArg)
    (run : prepareArg caller before param arg = .ok after)
    (callerNames : (caller.bindings.map (·.decl.name)).Nodup)
    (callerCells : (caller.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ binding ∈ caller.bindings, binding.cell < limit)
    (ready : SourcePrepared fn limit caller initial before) :
    SourcePrepared fn limit caller initial after := by
  exact {
    declarations := (argument_declarations caller before after param arg run).trans ready.declarations
    names := by rw [prepareArg_names caller before after param arg run]; exact ready.names
    cells := prepareArg_cells_nodup limit caller before after param arg run callerNames callerCells callerBound
      ready.names ready.cells ready.borrowed
    borrowed := prepareArg_borrowed limit caller before after param arg run callerNames ready.borrowed
    undefined := prepareArg_undefined caller before after param arg run ready.cells ready.undefined
    oldCells := fun cell old => (prepareArg_old_cells limit caller before after param arg run ready.borrowed cell old).trans
      (ready.oldCells cell old) }

theorem sourcePrepared_args (fn : Function) (limit : Nat) (caller : Frame) (initial : State)
    (before after : Prepared) (params : List Param) (args : List CallArg)
    (run : prepareArgs caller before params args = .ok after)
    (callerNames : (caller.bindings.map (·.decl.name)).Nodup)
    (callerCells : (caller.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ binding ∈ caller.bindings, binding.cell < limit)
    (ready : SourcePrepared fn limit caller initial before) :
    SourcePrepared fn limit caller initial after := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases run; exact ready
    | cons arg args => simp [prepareArgs] at run
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at run
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs, first, bind, Except.bind] at run
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs, first, bind, Except.bind] using run
        exact ih middle args last (sourcePrepared_arg fn limit caller initial before middle param arg first
          callerNames callerCells callerBound ready)

#print axioms prepareArg_undefined
#print axioms sourcePrepared_args
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
