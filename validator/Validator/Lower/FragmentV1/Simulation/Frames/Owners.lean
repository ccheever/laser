import Validator.Lower.FragmentV1.Simulation.Frames.Fresh
import Validator.Lower.FragmentV1.Simulation.Frames.CallGraph

/-!
[inferred] Inout preparation rewrites formal aliases only. The new frame's
direct owners retain their fresh allocation identities, hence stay distinct
from every preexisting owner in the active stack.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve unique cell ownership when pushing a frame.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem binding_name (frame : Frame) (name : Name) (binding : Binding)
    (h : frame.binding name = .ok binding) : binding.decl.name = name := by
  unfold Frame.binding at h
  cases found : frame.bindings.find? (·.decl.name == name) with
  | none => simp [found, Option.toExcept] at h
  | some actual =>
    have same : actual = binding := by simpa [found, Option.toExcept] using h
    subst actual
    simpa using List.find?_some found

theorem rootBindings_names (frame : Frame) (names : List Name) (bindings : List Binding)
    (h : rootBindings frame names = .ok bindings) (binding : Binding)
    (member : binding ∈ bindings) : binding.decl.name ∈ names := by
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
          obtain ⟨name, member, lookup⟩ := mapM_member frame.binding names sources mapped binding member
          exact binding_name frame name binding lookup ▸ member
        · contradiction

def owns (fn : Function) (binding : Binding) : Bool := !inoutFormal fn binding.decl.name

theorem inoutFormal_mem (fn : Function) (names : List Name) (name : Name)
    (param : Param.inout names ∈ fn.params) (member : name ∈ names) : inoutFormal fn name = true := by
  apply List.any_eq_true.mpr
  refine ⟨.inout names, param, ?_⟩
  simpa using member

private def forwarded (pairs : List (Binding × Binding)) (binding : Binding) : Binding :=
  match pairs.find? (fun pair => pair.1.decl.name == binding.decl.name) with
  | none => binding
  | some (_, source) => {binding with cell := source.cell, root := source.root}

private theorem forwarded_decl (pairs : List (Binding × Binding)) (binding : Binding) :
    (forwarded pairs binding).decl = binding.decl := by
  unfold forwarded
  split
  · rfl
  · rename_i pair _
    cases pair
    rfl

private theorem forwarded_owners (fn : Function) (names : List Name)
    (targets sources bindings : List Binding)
    (param : Param.inout names ∈ fn.params)
    (targetNames : ∀ b ∈ targets, b.decl.name ∈ names) :
    (bindings.map (forwarded (targets.zip sources))).filter (owns fn) = bindings.filter (owns fn) := by
  have fixed (binding : Binding) (owned : owns fn binding = true) :
      forwarded (targets.zip sources) binding = binding := by
    cases selected : (targets.zip sources).find? (fun pair => pair.1.decl.name == binding.decl.name) with
    | none => simp [forwarded, selected]
    | some pair =>
      have member := List.mem_of_find?_eq_some selected
      have same : pair.1.decl.name = binding.decl.name := by simpa using List.find?_some selected
      have formal := inoutFormal_mem fn names pair.1.decl.name param
        (targetNames pair.1 (List.of_mem_zip member).1)
      rw [same] at formal
      simp [owns, formal] at owned
  induction bindings with
  | nil => rfl
  | cons binding bindings ih =>
    have same : owns fn (forwarded (targets.zip sources) binding) = owns fn binding := by
      simp only [owns, forwarded_decl]
    cases owned : owns fn binding with
    | false => simp [List.map_cons, same, owned, ih]
    | true => simp [List.map_cons, owned, fixed binding owned, ih]

theorem prepareArg_owners (fn : Function) (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg) (member : param ∈ fn.params)
    (h : prepareArg caller before param arg = .ok after) :
    after.callee.bindings.filter (owns fn) = before.callee.bindings.filter (owns fn) := by
  cases param <;> cases arg <;> simp only [prepareArg] at h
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
              rfl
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
                  exact forwarded_owners fn dsts targets srcs before.callee.bindings member
                    (rootBindings_names before.callee dsts targets targetEq)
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
            rfl

theorem prepareArgs_owners (fn : Function) (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg) (members : ∀ param ∈ params, param ∈ fn.params)
    (h : prepareArgs caller before params args = .ok after) :
    after.callee.bindings.filter (owns fn) = before.callee.bindings.filter (owns fn) := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; rfl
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
        exact (ih middle args (fun q hq => members q (by simp [hq])) last).trans
          (prepareArg_owners fn caller before middle param arg (members param (by simp)) first)

theorem ownedBindings_member (p : Program) (frame : Frame) (binding : Binding)
    (member : binding ∈ ControlContext.ownedBindings p frame) : binding ∈ frame.bindings := by
  cases lookup : p.function frame.function with
  | error message => simp [ControlContext.ownedBindings, lookup] at member
  | ok fn =>
    have filtered : binding ∈ frame.bindings.filter (fun binding => !inoutFormal fn binding.decl.name) := by
      simpa only [ControlContext.ownedBindings, lookup] using member
    exact (List.mem_filter.mp filtered).1

theorem prepareCall_cellShape (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next)
    (shape : ControlContext.CellShape p ir) : ControlContext.CellShape p next := by
  have bounds := prepareCall_cell_bounds p ir next destinations callee args h shape
  refine ⟨bounds.1, bounds.2, ?_⟩
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, nextEq⟩ :=
    prepareCall_effect p ir next destinations callee args h
  have fnName := (function_lookup p callee fn lookup).2
  obtain ⟨frameName, _, _, _⟩ := allocateFrame_effect fn ir.state frame state allocated
  have name := ((prepareArgs_preserves ir.frame _ prepared fn.params args arguments).2.2.2.2.1).trans frameName
  have fnLookup : p.function fn.name = .ok fn := by simpa only [fnName] using lookup
  have owners := prepareArgs_owners fn ir.frame _ prepared fn.params args (fun _ h => h) arguments
  have newOwners : ControlContext.ownedBindings p next.frame = frame.bindings.filter (owns fn) := by
    rw [nextEq]
    simp only [ControlContext.ownedBindings, name, fnLookup]
    change prepared.callee.bindings.filter (owns fn) = frame.bindings.filter (owns fn)
    exact owners
  have newNodup : ((frame.bindings.filter (owns fn)).map (·.cell)).Nodup :=
    (List.filter_sublist.map (fun b : Binding => b.cell)).nodup
      (allocateFrame_cells_nodup fn ir.state state frame allocated)
  have oldNodup := shape.2.2
  have stack : next.callers.map (·.frame) = ir.frame :: ir.callers.map (·.frame) := by
    rw [nextEq]
    rfl
  rw [List.flatMap_cons, stack, List.map_append, newOwners]
  apply List.nodup_append.mpr
  refine ⟨newNodup, oldNodup, ?_⟩
  intro left leftMember right rightMember same
  obtain ⟨fresh, freshMember, freshCell⟩ := List.mem_map.mp leftMember
  have lower := (allocateFrame_cell_bounds fn ir.state state frame allocated fresh
    (List.mem_filter.mp freshMember).1).1
  obtain ⟨old, oldMember, oldCell⟩ := List.mem_map.mp rightMember
  obtain ⟨oldFrame, frameMember, bindingMember⟩ := List.mem_flatMap.mp oldMember
  have upper := shape.1 oldFrame frameMember old (ownedBindings_member p oldFrame old bindingMember)
  omega

#print axioms prepareArgs_owners
#print axioms prepareCall_cellShape

end Validator.Lower.FragmentV1.Simulation.Frames
