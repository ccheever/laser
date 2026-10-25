import Validator.Lower.FragmentV1.Simulation.Frames.Setup

/-!
[inferred] Arbitrary related body states have no prefilled unallocated cells.
Call preparation preserves that property while forwarding bounded ancestor
cells; the new allocation counter bounds all resulting callee bindings.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — allocation and argument preparation cannot revive stale cells.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem binding_member (frame : Frame) (name : Name) (binding : Binding)
    (h : frame.binding name = .ok binding) : binding ∈ frame.bindings := by
  unfold Frame.binding at h
  cases found : frame.bindings.find? (·.decl.name == name) with
  | none => simp [found, Option.toExcept] at h
  | some actual =>
    have same : actual = binding := by simpa [found, Option.toExcept] using h
    exact same ▸ List.mem_of_find?_eq_some found

theorem mapM_member (f : α → Except ε β) (xs : List α) (ys : List β)
    (h : xs.mapM f = .ok ys) (y : β) (member : y ∈ ys) :
    ∃ x ∈ xs, f x = .ok y := by
  induction xs generalizing ys with
  | nil =>
    have empty : ys = [] := by simpa [pure, Except.pure] using h.symm
    simp [empty] at member
  | cons x xs ih =>
    cases first : f x with
    | error message => simp [List.mapM_cons, first, bind, Except.bind] at h
    | ok value =>
      cases last : xs.mapM f with
      | error message => simp [List.mapM_cons, first, last, bind, Except.bind] at h
      | ok tail =>
        have same : ys = value :: tail := by
          simpa [List.mapM_cons, first, last, bind, Except.bind, pure, Except.pure] using h.symm
        rw [same] at member
        rcases List.mem_cons.mp member with rfl | hm
        · exact ⟨x, by simp, first⟩
        · obtain ⟨z, hz, he⟩ := ih tail last hm
          exact ⟨z, by simp [hz], he⟩

theorem rootBindings_member (frame : Frame) (names : List Name) (bindings : List Binding)
    (h : rootBindings frame names = .ok bindings) (binding : Binding)
    (member : binding ∈ bindings) : binding ∈ frame.bindings := by
  cases checked : (names.isEmpty || !distinct names) with
  | true => simp [rootBindings, checked, bind, Except.bind] at h
  | false =>
    simp only [rootBindings, checked, Bool.false_eq_true, ite_false, bind, Except.bind] at h
    cases mapped : names.mapM frame.binding with
    | error message => simp [mapped] at h
    | ok sources =>
      simp only [mapped] at h
      cases first : sources.head?.toExcept "empty inout" with
      | error message => simp [first] at h
      | ok first =>
        simp only [first] at h
        split at h
        · have same : bindings = sources := by simpa [pure, Except.pure] using h.symm
          rw [same] at member
          obtain ⟨name, _, lookup⟩ := mapM_member frame.binding names sources mapped binding member
          exact binding_member frame name binding lookup
        · contradiction

private def bindingStep (counter : Nat) (bindings : List Binding) (entry : Local × Nat) : List Binding :=
  let root := match bindings.find? (fun b => b.decl.root == entry.1.root) with
    | some b => b.root
    | none => counter + entry.2
  bindings ++ [⟨entry.1, counter + entry.2, root⟩]

private theorem bindingStep_projection (counter : Nat) (entries : List (Local × Nat))
    (initial : List Binding) :
    ((entries.foldl (bindingStep counter) initial).map (·.decl) =
      initial.map (·.decl) ++ entries.map (·.1)) ∧
    ((entries.foldl (bindingStep counter) initial).map (·.cell) =
      initial.map (·.cell) ++ entries.map (fun entry => counter + entry.2)) := by
  induction entries generalizing initial with
  | nil => simp
  | cons entry entries ih =>
    simpa [List.foldl_cons, bindingStep, List.map_append, List.append_assoc] using
      ih (bindingStep counter initial entry)

theorem allocateFrame_bindings (fn : Function) (s t : State) (frame : Frame)
    (h : allocateFrame fn s = .ok (frame, t)) :
    frame.bindings = fn.locals.zipIdx.foldl (bindingStep s.nextCell) [] := by
  simp only [allocateFrame, bind, Except.bind, pure, Except.pure] at h
  split at h <;> split at h <;> try contradiction
  obtain ⟨same, _⟩ := Prod.mk.inj (Except.ok.inj h)
  exact congrArg Frame.bindings same.symm

theorem allocateFrame_declarations (fn : Function) (s t : State) (frame : Frame)
    (h : allocateFrame fn s = .ok (frame, t)) : frame.bindings.map (·.decl) = fn.locals := by
  rw [allocateFrame_bindings fn s t frame h]
  simpa using (bindingStep_projection s.nextCell fn.locals.zipIdx []).1

theorem allocateFrame_cell_bounds (fn : Function) (s t : State) (frame : Frame)
    (h : allocateFrame fn s = .ok (frame, t)) :
    ∀ binding ∈ frame.bindings, s.nextCell ≤ binding.cell ∧
      binding.cell < s.nextCell + fn.locals.length := by
  intro binding member
  have mapped : binding.cell ∈ frame.bindings.map (·.cell) := List.mem_map.mpr ⟨binding, member, rfl⟩
  rw [allocateFrame_bindings fn s t frame h,
    (bindingStep_projection s.nextCell fn.locals.zipIdx []).2] at mapped
  obtain ⟨entry, hm, he⟩ := List.mem_map.mp mapped
  have bound := List.snd_lt_of_mem_zipIdx hm
  simp only [Nat.add_zero] at bound
  omega

theorem allocateFrame_cells_nodup (fn : Function) (s t : State) (frame : Frame)
    (h : allocateFrame fn s = .ok (frame, t)) : (frame.bindings.map (·.cell)).Nodup := by
  rw [allocateFrame_bindings fn s t frame h,
    (bindingStep_projection s.nextCell fn.locals.zipIdx []).2]
  simp only [List.map_nil, List.nil_append]
  have mapped : fn.locals.zipIdx.map (fun entry => s.nextCell + entry.2) =
      (fn.locals.zipIdx.map (·.2)).map (fun i => s.nextCell + i) := by rw [List.map_map]; rfl
  rw [mapped, List.zipIdx_map_snd]
  apply List.pairwise_map.mpr
  exact (List.nodup_range' _).imp (fun different same => different (Nat.add_left_cancel same))

def BoundedPrepared (limit : Nat) (prepared : Prepared) : Prop :=
  (∀ binding ∈ prepared.callee.bindings, binding.cell < limit) ∧
    ∀ cell, limit ≤ cell → prepared.state.cells cell = none

theorem prepareArg_bounded (limit : Nat) (caller : Frame) (before after : Prepared)
    (params : Param) (arg : CallArg)
    (h : prepareArg caller before params arg = .ok after)
    (callerBound : ∀ b ∈ caller.bindings, b.cell < limit)
    (bound : BoundedPrepared limit before) : BoundedPrepared limit after := by
  cases params <;> cases arg <;> simp only [prepareArg] at h
  all_goals try contradiction
  case value.value dst expr =>
    cases read : reads caller expr with
    | error message => simp [read, bind, Except.bind] at h
    | ok roots =>
      simp only [read, bind, Except.bind] at h
      split at h
      · contradiction
      · split at h
        · contradiction
        · cases evaluated : Showcase.FragmentV1.eval caller before.state expr with
          | error message => simp [evaluated] at h
          | ok value =>
            simp only [evaluated] at h
            cases written : before.callee.write before.state dst value with
            | error message => simp [written] at h
            | ok state =>
              have same : after = {before with state, supplied := dst :: before.supplied} := by
                simpa [written, pure, Except.pure] using h.symm
              subst after
              obtain ⟨binding, _, member, _, _, stateEq⟩ :=
                write_effect before.callee before.state state dst value written
              refine ⟨bound.1, ?_⟩
              intro cell high
              rw [stateEq]
              change (if cell = binding.cell then _ else _) = none
              rw [ite_eq_right (by have := bound.1 binding member; omega)]
              exact bound.2 cell high
  case inout.inout dsts names =>
    cases sources : rootBindings caller names with
    | error message => simp [sources, bind, Except.bind] at h
    | ok srcs =>
      simp only [sources, bind, Except.bind] at h
      cases targetEq : rootBindings before.callee dsts with
      | error message => simp [targetEq] at h
      | ok targets =>
        simp only [targetEq] at h
        split at h
        · contradiction
        · cases first : srcs.head?.toExcept "empty inout" with
          | error message => simp [first] at h
          | ok first =>
            simp only [first] at h
            split at h
            · contradiction
            · split at h
              · contradiction
              · split at h
                · contradiction
                · cases h
                  refine ⟨?_, bound.2⟩
                  intro binding member
                  obtain ⟨original, originalMember, rfl⟩ := List.mem_map.mp member
                  cases selected : (targets.zip srcs).find? (fun pair => pair.1.decl.name == original.decl.name) with
                  | none => simpa only [selected] using bound.1 original originalMember
                  | some pair =>
                    rcases pair with ⟨target, src⟩
                    have borrowed : (target, src) ∈ targets.zip srcs := List.mem_of_find?_eq_some selected
                    simpa only [selected] using callerBound src
                      (rootBindings_member caller names srcs sources src (List.of_mem_zip borrowed).2)
  case buffer.buffer spec name =>
    cases buffer : caller.buffer name with
    | error message => simp [buffer, bind, Except.bind] at h
    | ok buffer =>
      simp only [buffer, bind, Except.bind] at h
      split at h
      · contradiction
      · split at h
        · contradiction
        · split at h
          · contradiction
          · cases h
            exact bound

theorem prepareArgs_bounded (limit : Nat) (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg)
    (h : prepareArgs caller before params args = .ok after)
    (callerBound : ∀ b ∈ caller.bindings, b.cell < limit)
    (bound : BoundedPrepared limit before) : BoundedPrepared limit after := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact bound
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
        exact ih middle args last (prepareArg_bounded limit caller before middle param arg first callerBound bound)

theorem prepareCall_cell_bounds (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next)
    (shape : ControlContext.CellShape p ir) :
    (∀ frame ∈ next.frame :: next.callers.map (·.frame), ∀ binding ∈ frame.bindings,
      binding.cell < next.state.nextCell) ∧
    (∀ cell, next.state.nextCell ≤ cell → next.state.cells cell = none) := by
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, rfl⟩ :=
    prepareCall_effect p ir next destinations callee args h
  obtain ⟨_, _, _, stateEq⟩ := allocateFrame_effect fn ir.state frame state allocated
  have initial : BoundedPrepared (ir.state.nextCell + fn.locals.length) {callee := frame, state} := by
    refine ⟨fun b hb => (allocateFrame_cell_bounds fn ir.state state frame allocated b hb).2, ?_⟩
    intro cell high
    rw [stateEq]
    exact shape.2.1 cell (by omega)
  have preparedBound := prepareArgs_bounded _ ir.frame _ prepared fn.params args arguments
    (fun b hb => Nat.lt_of_lt_of_le (shape.1 ir.frame (by simp) b hb) (Nat.le_add_right _ _)) initial
  have counter := (prepareArgs_preserves ir.frame _ prepared fn.params args arguments).2.2.2.1
  rw [stateEq] at counter
  refine ⟨?_, ?_⟩
  · intro active member binding hb
    rw [counter]
    rcases List.mem_cons.mp member with rfl | older
    · exact preparedBound.1 binding hb
    · simp only [List.map_cons, List.mem_cons] at older
      rcases older with rfl | older
      · exact Nat.lt_of_lt_of_le (shape.1 ir.frame (by simp) binding hb) (Nat.le_add_right _ _)
      · exact Nat.lt_of_lt_of_le (shape.1 active (List.mem_cons_of_mem _ older) binding hb)
          (Nat.le_add_right _ _)
  · intro cell high
    exact preparedBound.2 cell (by simpa only [counter] using high)

#print axioms allocateFrame_declarations
#print axioms allocateFrame_cell_bounds
#print axioms prepareCall_cell_bounds

end Validator.Lower.FragmentV1.Simulation.Frames
