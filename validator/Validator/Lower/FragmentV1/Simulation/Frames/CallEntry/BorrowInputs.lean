import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Ready
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.InoutSetup

/-!
[inferred] A checked memory-only actual denotes a stable direct owner or
the direct ancestor owner already recorded by its indirect binding relation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — recover typed ancestor identity for every forwarded inout field.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem rootBindings_mapM (frame : Frame) (names : List Name) (bindings : List Binding)
    (run : rootBindings frame names = .ok bindings) : names.mapM frame.binding = .ok bindings := by
  cases guard : (names.isEmpty || !distinct names) with
  | true => simp [rootBindings, guard, bind, Except.bind] at run
  | false =>
    simp only [rootBindings, guard, Bool.false_eq_true, ite_false, bind, Except.bind] at run
    cases mapped : names.mapM frame.binding with
    | error message => simp [mapped] at run
    | ok actual =>
      simp only [mapped] at run
      cases head : actual.head?.toExcept "empty inout" with
      | error message => simp [head] at run
      | ok first =>
        simp only [head] at run
        split at run
        · have same : actual = bindings := by simpa only [pure, Except.pure, Except.ok.injEq] using run
          exact congrArg Except.ok same
        · cases run

theorem rootBindings_names_eq (frame : Frame) (names : List Name) (bindings : List Binding)
    (run : rootBindings frame names = .ok bindings) : bindings.map (·.decl.name) = names :=
  mapM_binding_names frame names bindings (rootBindings_mapM frame names bindings run)

theorem binding_lookup_of_member (frame : Frame) (unique : (frame.bindings.map (·.decl.name)).Nodup)
    (binding : Binding) (member : binding ∈ frame.bindings) : frame.binding binding.decl.name = .ok binding := by
  cases found : frame.bindings.find? (·.decl.name == binding.decl.name) with
  | none =>
    have absent := List.find?_eq_none.mp found binding member
    simp only [beq_self_eq_true] at absent
    contradiction
  | some actual =>
    have actualMember := List.mem_of_find?_eq_some found
    have actualName : actual.decl.name = binding.decl.name := by simpa using List.find?_some found
    have same := key_injective (·.decl.name) frame.bindings unique actual binding actualMember member actualName
    simp only [Frame.binding, found, Option.toExcept, same]

theorem borrowed_input (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (name : Name) (binding : Binding) (home : Home)
    (found : ir.frame.binding name = .ok binding) (homeFound : contextHome ctx name = .ok home)
    (memory : home.register = none) :
    home.ty = binding.decl.ty ∧ StableCell image a ir binding.cell home.ty (resultTarget a s ctx.frame home) := by
  have hm := Expressions.contextHome_member p image ir ctx context name home homeFound
  have bm := binding_member ir.frame name binding found
  have bn := binding_name ir.frame name binding found
  obtain ⟨pc, related⟩ := data
  obtain ⟨flag, bindings⟩ := active_bindingRel p candidate image static a ir _ related ir.frame (by simp)
    ctx.frame context.2.2.2.2.1 context.2.2.2.2.2.1
  obtain ⟨actual, am, an, aty, aliases, _⟩ := bindings binding bm
  have same := home_name_unique p candidate image static ir ir.frame related.frameShape.1 ctx.frame
    context.2.2.2.2.1 context.2.2.2.2.2.1 actual home am hm.1 (an.trans (bn.trans hm.2.symm))
  subst actual
  refine ⟨aty, ?_⟩
  cases indirect : home.indirect with
  | false =>
    refine ⟨⟨ir.frame, by simp, ctx.frame, context.2.2.2.2.1, context.2.2.2.2.2.1,
      binding, bm, rfl, home, hm.1, hm.2.trans bn.symm, rfl, indirect, ?_⟩, memory⟩
    simp only [resultTarget, indirect, Bool.false_eq_true, ite_false]
  | true =>
    obtain ⟨_, caller, older, ancestor, member, function, ah, ahm, direct, ar, typeEq, address, owner, ownerMember, ownerName, cell⟩ :=
      aliases indirect
    have active : caller.frame ∈ ir.frame :: ir.callers.map (·.frame) :=
      List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, olderCallers_mem ir ir.frame caller older, rfl⟩)
    refine ⟨⟨caller.frame, active, ancestor, member, function, owner, ownerMember, cell,
      ah, ahm, ownerName.symm, typeEq, direct, ?_⟩, ar⟩
    simpa only [resultTarget, withPC] using address

#print axioms borrowed_input
#print axioms rootBindings_mapM
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
