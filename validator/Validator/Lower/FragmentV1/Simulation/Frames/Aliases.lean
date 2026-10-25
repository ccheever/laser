import Validator.Lower.FragmentV1.Simulation.Frames.Roots

/-!
[inferred] Prepared aliases retain their caller owner and reservation. A
later inout argument has a different reserved root; a later value argument
cannot write through an already supplied alias into the caller.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — snapshots and exclusive roots survive left-to-right preparation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def Borrowed (limit : Nat) (caller : Frame) (prepared : Prepared) : Prop :=
  ∀ binding ∈ prepared.callee.bindings, binding.cell < limit →
    ∃ owner ∈ caller.bindings, binding.cell = owner.cell ∧
      prepared.reserved.contains (.scalar owner.root) = true ∧
      prepared.supplied.contains binding.decl.name = true

private def forwardOne (targets sources : List Binding) (binding : Binding) : Binding :=
  match (targets.zip sources).find? (fun pair => pair.1.decl.name == binding.decl.name) with
  | none => binding
  | some (_, source) => {binding with cell := source.cell, root := source.root}

private theorem forwardBindings_map (bindings targets sources : List Binding) :
    forwardBindings bindings targets sources = bindings.map (forwardOne targets sources) := rfl

theorem prepareArg_borrowed (limit : Nat) (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg) (h : prepareArg caller before param arg = .ok after)
    (names : (caller.bindings.map (·.decl.name)).Nodup)
    (borrowed : Borrowed limit caller before) : Borrowed limit caller after := by
  cases argumentTransfer caller before after param arg h with
  | value name expr value state unsupplied evaluated written =>
    intro binding member bound
    obtain ⟨owner, hm, cell, reserved, supplied⟩ := borrowed binding member bound
    refine ⟨owner, hm, cell, reserved, ?_⟩
    simpa only [List.contains_cons] using Bool.or_eq_true_iff.mpr (Or.inr supplied)
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    intro binding member bound
    obtain ⟨owner, hm, cell, reserved, supplied⟩ := borrowed binding member bound
    refine ⟨owner, hm, cell, ?_, supplied⟩
    cases mode : spec.writable
    · exact reserved
    · change (Root.region buffer.region :: before.reserved).contains (.scalar owner.root) = true
      rw [List.contains_cons]
      exact Bool.or_eq_true_iff.mpr (Or.inr reserved)
  | inout dsts actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    intro binding member bound
    rw [forwardBindings_map] at member
    obtain ⟨original, originalMember, same⟩ := List.mem_map.mp member
    subst binding
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == original.decl.name) with
    | none =>
      have bound : original.cell < limit := by simpa only [forwardOne, selected] using bound
      obtain ⟨owner, hm, cell, reserved, supplied⟩ := borrowed original originalMember bound
      refine ⟨owner, hm, ?_, ?_, ?_⟩
      · simpa only [forwardOne, selected] using cell
      · simpa only [List.contains_cons] using Bool.or_eq_true_iff.mpr (Or.inr reserved)
      · simpa only [forwardOne, selected, List.contains_append] using Bool.or_eq_true_iff.mpr (Or.inr supplied)
    | some pair =>
      rcases pair with ⟨destination, owner⟩
      have pairMember := List.mem_of_find?_eq_some selected
      have sourceMember := (List.of_mem_zip pairMember).2
      have destinationMember := (List.of_mem_zip pairMember).1
      have root := rootBindings_roots caller actuals sources first names source head owner sourceMember
      have name : destination.decl.name = original.decl.name := by simpa using List.find?_some selected
      have suppliedName : original.decl.name ∈ dsts :=
        name ▸ rootBindings_names before.callee dsts targets target destination destinationMember
      refine ⟨owner, rootBindings_member caller actuals sources source owner sourceMember, ?_, ?_, ?_⟩
      · simp only [forwardOne, selected]
      · simp only [List.contains_cons]
        rw [root]
        change (first.root == first.root || _) = true
        simp
      · simp only [forwardOne, selected, List.contains_append, Bool.or_eq_true_iff]
        exact Or.inl (by simpa using suppliedName)

theorem prepareArg_old_cells (limit : Nat) (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg) (h : prepareArg caller before param arg = .ok after)
    (borrowed : Borrowed limit caller before) :
    ∀ cell, cell < limit → after.state.cells cell = before.state.cells cell := by
  cases argumentTransfer caller before after param arg h with
  | value name expr value state unsupplied evaluated written =>
    obtain ⟨binding, _, member, nameEq, _, stateEq⟩ :=
      write_effect before.callee before.state state name value written
    have fresh : limit ≤ binding.cell := by
      apply Nat.le_of_not_lt
      intro small
      obtain ⟨_, _, _, _, supplied⟩ := borrowed binding member small
      rw [nameEq, unsupplied] at supplied
      contradiction
    intro cell old
    rw [stateEq]
    change (if cell = binding.cell then _ else _) = _
    exact ite_eq_right (by omega)
  | inout => intro cell old; rfl
  | buffer => intro cell old; rfl

private theorem source_ne_old (limit : Nat) (caller : Frame) (before : Prepared)
    (actuals : List Name) (sources : List Binding) (first : Binding)
    (names : (caller.bindings.map (·.decl.name)).Nodup)
    (cells : (caller.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ b ∈ caller.bindings, b.cell < limit)
    (source : rootBindings caller actuals = .ok sources)
    (head : sources.head?.toExcept "empty inout" = .ok first)
    (unreserved : before.reserved.contains (.scalar first.root) = false)
    (borrowed : Borrowed limit caller before)
    (owner : Binding) (ho : owner ∈ sources) (binding : Binding) (hb : binding ∈ before.callee.bindings) :
    owner.cell ≠ binding.cell := by
  intro same
  have callerMember := rootBindings_member caller actuals sources source owner ho
  have small : binding.cell < limit := same ▸ callerBound owner callerMember
  obtain ⟨previous, previousMember, oldCell, reserved, _⟩ := borrowed binding hb small
  have equal := key_injective (·.cell) caller.bindings cells owner previous callerMember previousMember
    (same.trans oldCell)
  subst previous
  have root := rootBindings_roots caller actuals sources first names source head owner ho
  rw [root, unreserved] at reserved
  contradiction

theorem forwardBindings_cells_nodup (limit : Nat) (caller : Frame) (before : Prepared)
    (dsts actuals : List Name) (targets sources : List Binding) (first : Binding)
    (names : (caller.bindings.map (·.decl.name)).Nodup)
    (cells : (caller.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ b ∈ caller.bindings, b.cell < limit)
    (calleeNames : (before.callee.bindings.map (·.decl.name)).Nodup)
    (calleeCells : (before.callee.bindings.map (·.cell)).Nodup)
    (source : rootBindings caller actuals = .ok sources)
    (_target : rootBindings before.callee dsts = .ok targets)
    (arity : sources.length = targets.length)
    (head : sources.head?.toExcept "empty inout" = .ok first)
    (unreserved : before.reserved.contains (.scalar first.root) = false)
    (borrowed : Borrowed limit caller before) :
    ((forwardBindings before.callee.bindings targets sources).map (·.cell)).Nodup := by
  have sourceCells := rootBindings_cells_nodup caller actuals sources first names cells source head
  have pairCells : ((targets.zip sources).map (fun pair => pair.2.cell)).Nodup := by
    have projected := congrArg (List.map Binding.cell) (List.map_snd_zip (Nat.le_of_eq arity))
    have same : ((targets.zip sources).map (fun pair => pair.2.cell)) = sources.map (·.cell) := by
      simpa only [List.map_map, Function.comp_def] using projected
    rw [same]
    exact sourceCells
  rw [forwardBindings_map, List.map_map]
  apply List.pairwise_map.mpr
  apply (List.pairwise_map.mp calleeCells).imp_of_mem
  intro left right leftMember rightMember different
  cases lhs : (targets.zip sources).find? (fun pair => pair.1.decl.name == left.decl.name) with
  | none =>
    cases rhs : (targets.zip sources).find? (fun pair => pair.1.decl.name == right.decl.name) with
    | none => simpa only [Function.comp_def, forwardOne, lhs, rhs] using different
    | some pair =>
      rcases pair with ⟨destination, owner⟩
      have hm := (List.of_mem_zip (List.mem_of_find?_eq_some rhs)).2
      have different := source_ne_old limit caller before actuals sources first names cells callerBound
        source head unreserved borrowed owner hm left leftMember
      simpa only [Function.comp_def, forwardOne, lhs, rhs] using different.symm
  | some pair =>
    rcases pair with ⟨destination, owner⟩
    have lhsMember := List.mem_of_find?_eq_some lhs
    cases rhs : (targets.zip sources).find? (fun pair => pair.1.decl.name == right.decl.name) with
    | none =>
      have different := source_ne_old limit caller before actuals sources first names cells callerBound
        source head unreserved borrowed owner (List.of_mem_zip lhsMember).2 right rightMember
      simpa only [Function.comp_def, forwardOne, lhs, rhs] using different
    | some pair =>
      rcases pair with ⟨otherDestination, otherOwner⟩
      intro equal
      have sameCell : owner.cell = otherOwner.cell := by
        simpa only [Function.comp_def, forwardOne, lhs, rhs] using equal
      have rhsMember := List.mem_of_find?_eq_some rhs
      have pairEq := key_injective (fun pair : Binding × Binding => pair.2.cell) (targets.zip sources)
        pairCells _ _ lhsMember rhsMember sameCell
      have destinationEq : destination = otherDestination := congrArg Prod.fst pairEq
      have leftName : destination.decl.name = left.decl.name := by simpa using List.find?_some lhs
      have rightName : otherDestination.decl.name = right.decl.name := by simpa using List.find?_some rhs
      have nameEq : left.decl.name = right.decl.name :=
        leftName.symm.trans ((congrArg (fun b : Binding => b.decl.name) destinationEq).trans rightName)
      have bindingEq := key_injective (·.decl.name) before.callee.bindings calleeNames left right
        leftMember rightMember nameEq
      exact different (congrArg Binding.cell bindingEq)

theorem prepareArg_names (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (h : prepareArg caller before param arg = .ok after) :
    after.callee.bindings.map (·.decl.name) = before.callee.bindings.map (·.decl.name) := by
  have names := congrArg (List.map Local.name) (argument_declarations caller before after param arg h)
  simpa only [List.map_map, Function.comp_def] using names

theorem prepareArg_cells_nodup (limit : Nat) (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg) (h : prepareArg caller before param arg = .ok after)
    (names : (caller.bindings.map (·.decl.name)).Nodup)
    (cells : (caller.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ b ∈ caller.bindings, b.cell < limit)
    (calleeNames : (before.callee.bindings.map (·.decl.name)).Nodup)
    (calleeCells : (before.callee.bindings.map (·.cell)).Nodup)
    (borrowed : Borrowed limit caller before) : (after.callee.bindings.map (·.cell)).Nodup := by
  cases argumentTransfer caller before after param arg h with
  | value => exact calleeCells
  | buffer => exact calleeCells
  | inout dsts actuals targets sources first source target arity head unreserved unshared unsupplied typed =>
    exact forwardBindings_cells_nodup limit caller before dsts actuals targets sources first names cells
      callerBound calleeNames calleeCells source target arity head unreserved borrowed

theorem prepareArgs_aliases (limit : Nat) (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg)
    (h : prepareArgs caller before params args = .ok after)
    (names : (caller.bindings.map (·.decl.name)).Nodup)
    (cells : (caller.bindings.map (·.cell)).Nodup)
    (callerBound : ∀ b ∈ caller.bindings, b.cell < limit)
    (calleeNames : (before.callee.bindings.map (·.decl.name)).Nodup)
    (calleeCells : (before.callee.bindings.map (·.cell)).Nodup)
    (borrowed : Borrowed limit caller before) :
    (after.callee.bindings.map (·.decl.name)).Nodup ∧
    (after.callee.bindings.map (·.cell)).Nodup ∧ Borrowed limit caller after ∧
      ∀ cell, cell < limit → after.state.cells cell = before.state.cells cell := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact ⟨calleeNames, calleeCells, borrowed, fun _ _ => rfl⟩
    | cons arg args => simp [prepareArgs] at h
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at h
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs, first, bind, Except.bind] at h
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa [prepareArgs, first, bind, Except.bind] using h
        have middleNames : (middle.callee.bindings.map (·.decl.name)).Nodup := by
          rw [prepareArg_names caller before middle param arg first]
          exact calleeNames
        have middleCells := prepareArg_cells_nodup limit caller before middle param arg first names cells
          callerBound calleeNames calleeCells borrowed
        have middleBorrowed := prepareArg_borrowed limit caller before middle param arg first names borrowed
        have tail := ih middle args last middleNames middleCells middleBorrowed
        exact ⟨tail.1, tail.2.1, tail.2.2.1, fun cell old => (tail.2.2.2 cell old).trans
          (prepareArg_old_cells limit caller before middle param arg first borrowed cell old)⟩

#print axioms prepareArg_borrowed
#print axioms prepareArg_old_cells
#print axioms forwardBindings_cells_nodup
#print axioms prepareArgs_aliases

end Validator.Lower.FragmentV1.Simulation.Frames
