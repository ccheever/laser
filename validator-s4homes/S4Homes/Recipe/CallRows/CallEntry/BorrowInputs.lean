import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.InoutSetup

/-!
[observed] Port of S3 stable-owner extraction uses the unchanged BindingRel alias data.
-- @ref LLP 0002.003#118-s4-the-route — identify the direct ancestor behind a borrowed field.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1
open Simulation.Frames
open Simulation.Frames.CallEntry (StableCell rootBindings_mapM rootBindings_names_eq binding_lookup_of_member)
set_option backward.isDefEq.respectTransparency false

theorem borrowed_input (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (name : Name) (binding : Binding) (home : Home)
    (found : ir.frame.binding name = .ok binding) (homeFound : contextHome ctx name = .ok home)
    (memory : home.register = none) :
    home.ty = binding.decl.ty ∧ StableCell image a ir binding.cell home.ty (resultTarget a s ctx.frame home) := by
  have hm := contextHome_member p image ir ctx context name home homeFound
  have bm := binding_member ir.frame name binding found
  have bn := binding_name ir.frame name binding found
  obtain ⟨pc, related⟩ := data
  obtain ⟨flag, bindings⟩ := active_bindingRel p candidate image static a ir _ related ir.frame (by simp)
    ctx.frame context.2.2.2.2.2.1 context.2.2.2.2.2.2.1
  obtain ⟨actual, am, an, aty, aliases, _⟩ := bindings binding bm
  have same := home_name_unique p candidate image static ir ir.frame related.frameShape.1 ctx.frame
    context.2.2.2.2.2.1 context.2.2.2.2.2.2.1 actual home am hm.1 (an.trans (bn.trans hm.2.symm))
  subst actual
  refine ⟨aty, ?_⟩
  cases indirect : home.indirect with
  | false =>
    refine ⟨⟨ir.frame, by simp, ctx.frame, context.2.2.2.2.2.1, context.2.2.2.2.2.2.1,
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
