import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.ParameterLoop

/-!
[observed] Port of S3's defined prepared bindings give the inactive callee relation.
Unsupplied locals stay undefined, so their direct homes need no initialization.
-- @ref LLP 0002.003#118-s4-the-route — establish callee bindings without a zero loop.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames
open Simulation.Frames.CallEntry (SourcePrepared PreparedBindings ReadyBinding parameterNames)
set_option backward.isDefEq.respectTransparency false

theorem prepared_binding_memory (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (prepared : Prepared) (source : SourcePrepared fn ir.state.nextCell ir.frame ir.state prepared)
    (ready : PreparedBindings image a ir callee prepared s)
    (supplied : ∀ name, name ∈ prepared.supplied ↔ name ∈ fn.params.flatMap parameterNames)
    (state : next.state = prepared.state) (bindings : next.frame.bindings = prepared.callee.bindings)
    (tail : List Task) (destinations : List Name)
    (callers : next.callers = ⟨ir.frame, tail, destinations⟩ :: ir.callers) :
    BindingRel image a next s next.frame callee false := by
  obtain ⟨ghostPC, related⟩ := data
  intro binding bm
  rw [bindings] at bm
  by_cases present : binding.decl.name ∈ prepared.supplied
  ·
    obtain ⟨home, hm, name, ty, initialized, scalar, stored⟩ := ready binding bm present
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
  · obtain ⟨home, hm, name, ty⟩ := formal_home_exists p candidate image static fn (lookup_function lookup).1
      callee member function prepared.callee source.declarations source.names binding bm
    have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
      (lookup_function lookup).1 function.symm
    have direct : home.indirect = false := by
      cases indirect : home.indirect with
      | false => rfl
      | true =>
        have isInout : inoutFormal fn home.name = true := (checked.2.2.1 home hm).1.symm.trans indirect
        have param := Simulation.Frames.CallEntry.inout_parameterHome fn home isInout
        have paramName := (Simulation.Frames.CallEntry.parameterHome_iff fn home).mp param
        rw [name] at paramName
        exact False.elim (present ((supplied binding.decl.name).mpr paramName))
    refine ⟨home, hm, name, ty, ?_, ?_⟩
    · intro indirect
      rw [direct] at indirect
      cases indirect
    · intro value found
      rw [state, source.undefined binding bm present] at found
      cases found

#print axioms prepared_binding_memory
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
