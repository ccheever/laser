import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.IngressPrefix

/-!
[inferred] Supplied formals retain canonical initialized slots; every other
home was zeroed by the actual ingress prefix. Together these establish the
callee's complete HomeStorage before register activation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — account for undefined locals as well as supplied parameters.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem parameterHome_iff (fn : Function) (home : Home) :
    parameterHome fn home = true ↔ home.name ∈ fn.params.flatMap parameterNames := by
  constructor
  · intro present
    obtain ⟨param, member, contains⟩ := List.any_eq_true.mp present
    apply List.mem_flatMap.mpr
    refine ⟨param, member, ?_⟩
    cases param with
    | value name =>
      have same : name = home.name := by simpa using contains
      exact List.mem_singleton.mpr same.symm
    | inout names => simpa [parameterNames] using contains
    | buffer spec => cases contains
  · exact parameterHome_of_supplied fn home

theorem zero_slot_canonical (ty : Ty) (scalar : ty ≠ .lane128) (mem : Mem) (addr : Addr)
    (zero : mem.readLE addr 8 = 0) : valueBits (ty.read mem addr) = 0 := by
  let empty : Mem := fun _ => 0
  have emptyRead : empty.readLE addr 8 = 0 := by simp [empty, Mem.readLE]
  have same := scalar_read_full_congr ty mem empty addr scalar (zero.trans emptyRead.symm)
  rw [same]
  cases ty with
  | lane128 => exact False.elim (scalar rfl)
  | bool => simp [empty, Ty.read, valueBits]
  | int width sign kind => cases width <;> simp [empty, Ty.read, valueBits, Width.bits, Mem.readLE]

theorem prepared_storage (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (prepared : Prepared) (source : SourcePrepared fn ir.state.nextCell ir.frame ir.state prepared)
    (ready : PreparedBindings image a ir callee prepared s)
    (supplied : ∀ name, name ∈ prepared.supplied ↔ name ∈ fn.params.flatMap parameterNames)
    (cleared : ∀ home ∈ callee.homes, parameterHome fn home = false →
      s.machine.mem.readLE (homeAddress a callee home) 8 = 0 ∧ SlotInitialized s (homeAddress a callee home)) :
    ∀ home ∈ callee.homes, SlotInitialized s (homeAddress a callee home) ∧
      (home.indirect = false → s.machine.mem.readLE (homeAddress a callee home) 8 =
        valueBits (home.ty.read s.machine.mem (homeAddress a callee home))) := by
  have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
    (lookup_function lookup).1 function.symm
  have bindingNames : prepared.callee.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
    rw [← source.declarations, List.map_map]
    rfl
  have names : (callee.homes.map (·.name)).Nodup := by rw [checked.1, ← bindingNames]; exact source.names
  intro home hm
  cases parameter : parameterHome fn home with
  | false =>
    obtain ⟨zero, initialized⟩ := cleared home hm parameter
    refine ⟨initialized, ?_⟩
    intro direct
    exact zero.trans (zero_slot_canonical home.ty (home_scalar p candidate image static callee member home hm)
      s.machine.mem _ zero).symm
  | true =>
    have suppliedName := (supplied home.name).mpr ((parameterHome_iff fn home).mp parameter)
    obtain ⟨decl, declMember, homeName, _⟩ := (checked.2.2.1 home hm).2.1
    have declared : decl ∈ prepared.callee.bindings.map (·.decl) := source.declarations ▸ declMember
    obtain ⟨binding, bm, bindingDecl⟩ := List.mem_map.mp declared
    have bindingName : home.name = binding.decl.name := homeName.trans (congrArg Local.name bindingDecl.symm)
    obtain ⟨actual, am, actualName, _, initialized, _, stored⟩ := ready binding bm (bindingName ▸ suppliedName)
    have same := key_injective Home.name callee.homes names actual home am hm (actualName.trans bindingName.symm)
    subst actual
    refine ⟨initialized, ?_⟩
    intro direct
    simp only [direct, Bool.false_eq_true, ite_false] at stored
    exact stored.1

#print axioms prepared_storage
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
