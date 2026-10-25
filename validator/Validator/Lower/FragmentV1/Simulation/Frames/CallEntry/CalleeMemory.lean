import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ParameterLoop

/-!
[inferred] Prepared storage gives the complete inactive callee binding
relation. Forwarded cells point to stable direct ancestor homes; fresh
unsupplied locals remain undefined and carry initialized canonical zero slots.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — relate every prepared callee binding before register activation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem inout_parameterHome (fn : Function) (home : Home) (indirect : inoutFormal fn home.name = true) :
    parameterHome fn home = true := by
  obtain ⟨param, pm, present⟩ := List.any_eq_true.mp indirect
  apply List.any_eq_true.mpr
  refine ⟨param, pm, ?_⟩
  cases param with
  | value name | buffer spec => all_goals cases present
  | inout names => exact present

theorem prepared_all_bindings (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (prepared : Prepared) (source : SourcePrepared fn ir.state.nextCell ir.frame ir.state prepared)
    (ready : PreparedBindings image a ir callee prepared s) (storage : CanonicalHomes a callee s)
    (supplied : ∀ name, name ∈ prepared.supplied ↔ name ∈ fn.params.flatMap parameterNames) :
    ∀ binding ∈ prepared.callee.bindings, ReadyBinding image a ir callee prepared.state s binding := by
  intro binding bm
  by_cases present : binding.decl.name ∈ prepared.supplied
  · exact ready binding bm present
  obtain ⟨home, hm, name, ty⟩ := formal_home_exists p candidate image static fn (lookup_function lookup).1
    callee member function prepared.callee source.declarations source.names binding bm
  have nonparam : parameterHome fn home = false := by
    cases hp : parameterHome fn home with
    | false => rfl
    | true =>
      have inParams := (parameterHome_iff fn home).mp hp
      rw [name] at inParams
      exact False.elim (present ((supplied binding.decl.name).mpr inParams))
  have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
    (lookup_function lookup).1 function.symm
  have direct : home.indirect = false := by
    cases hi : home.indirect with
    | false => rfl
    | true =>
      have indirect : inoutFormal fn home.name = true := (checked.2.2.1 home hm).1.symm.trans hi
      have hp := inout_parameterHome fn home indirect
      rw [nonparam] at hp
      contradiction
  refine ⟨home, hm, name, ty, (storage home hm).1, home_scalar p candidate image static callee member home hm, ?_⟩
  simp only [direct, Bool.false_eq_true, ite_false]
  refine ⟨(storage home hm).2 direct, ?_⟩
  intro value found
  rw [source.undefined binding bm present] at found
  cases found

theorem prepared_binding_memory (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (fn : Function) (callee : FunctionFrame)
    (prepared : Prepared) (source : SourcePrepared fn ir.state.nextCell ir.frame ir.state prepared)
    (ready : ∀ binding ∈ prepared.callee.bindings, ReadyBinding image a ir callee prepared.state s binding)
    (state : next.state = prepared.state) (bindings : next.frame.bindings = prepared.callee.bindings)
    (tail : List Task) (destinations : List Name)
    (callers : next.callers = ⟨ir.frame, tail, destinations⟩ :: ir.callers) :
    BindingRel image a next s next.frame callee false := by
  obtain ⟨ghostPC, related⟩ := data
  intro binding bm
  rw [bindings] at bm
  obtain ⟨home, hm, name, ty, initialized, scalar, stored⟩ := ready binding bm
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · intro indirect
    simp only [indirect, ite_true] at stored
    obtain ⟨_, addr, stable, bits⟩ := stored
    obtain ⟨owner, memory⟩ := stable
    have ownerCaller : ∃ caller ∈ next.callers, caller.frame = owner.frame := by
      rw [callers]
      rcases List.mem_cons.mp owner.active with same | older
      · exact ⟨⟨ir.frame, tail, destinations⟩, by simp, same.symm⟩
      · obtain ⟨caller, cm, same⟩ := List.mem_map.mp older
        exact ⟨caller, List.mem_cons_of_mem _ cm, same⟩
    obtain ⟨caller, cm, frameEq⟩ := ownerCaller
    refine ⟨initialized, caller, ?_, owner.layout, owner.member, ?_, owner.home, owner.homeMember,
      owner.direct, memory, owner.scalarType, ?_, owner.binding, ?_, owner.name.symm, owner.sameCell⟩
    · simpa only [olderCallers, ite_true] using cm
    · exact owner.function.trans (congrArg Frame.function frameEq.symm)
    · simp only [indirect, ite_true]
      exact bits.trans owner.address
    · simpa only [frameEq] using owner.bound
  · intro value found
    rw [state] at found
    cases indirect : home.indirect with
    | false =>
      simp only [indirect, Bool.false_eq_true, ite_false] at stored
      obtain ⟨typed, initialized, bits⟩ := stored.2 value found
      have read := scalar_read_of_bits home.ty value s.machine.mem (homeAddress a callee home) scalar (ty.symm ▸ typed) bits
      simpa only [Bool.false_and, Bool.false_eq_true, ite_false, indirect, ← ty] using
        (show home.ty.accepts value = true ∧ SlotInitialized s (homeAddress a callee home) ∧
          home.ty.read s.machine.mem (homeAddress a callee home) = value ∧
          s.machine.mem.readLE (homeAddress a callee home) 8 = valueBits value from ⟨ty.symm ▸ typed, initialized, read, bits⟩)
    | true =>
      simp only [indirect, ite_true] at stored
      obtain ⟨_, addr, stable, bits⟩ := stored
      obtain ⟨owner, memory⟩ := stable
      have bound := related.cellShape.1 owner.frame owner.active owner.binding owner.bound
      have old : prepared.state.cells binding.cell = ir.state.cells binding.cell :=
        source.oldCells binding.cell (owner.sameCell ▸ bound)
      have foundOld : ir.state.cells binding.cell = some value := old ▸ found
      have valueAt := stableCell_value p candidate image static a ir s ⟨ghostPC, related⟩ binding.cell home.ty addr
        ⟨owner, memory⟩ value foundOld
      simpa only [Bool.false_and, Bool.false_eq_true, ite_false, ite_true, indirect, bits, ← ty] using valueAt

#print axioms prepared_all_bindings
#print axioms prepared_binding_memory
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
