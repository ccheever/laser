import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.CalleeMemory

/-!
[inferred] Only defined value formals need register values at callee entry.
Undefined locals do not impose register values, and inout homes cannot own
registers. This turns the proved memory relation into the active relation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — activate the new current frame after typed parameter loads.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames (lookup_function)
open Simulation.Frames.CallEntry (SourcePrepared parameterNames parameterHome_of_supplied)
set_option backward.isDefEq.respectTransparency false

theorem value_formal_of_direct (fn : Function) (home : Home)
    (parameter : parameterHome fn home = true) (notInout : inoutFormal fn home.name = false) :
    Param.value home.name ∈ fn.params := by
  obtain ⟨param, pm, present⟩ := List.any_eq_true.mp parameter
  cases param with
  | value name =>
    have same : name = home.name := by simpa using present
    exact same ▸ pm
  | buffer spec => cases present
  | inout names =>
    have isInout : inoutFormal fn home.name = true := List.any_eq_true.mpr ⟨.inout names, pm, present⟩
    rw [notInout] at isInout
    contradiction

theorem activate_callee (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s t : FragmentV1Machine.State) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (prepared : Prepared) (source : SourcePrepared fn ir.state.nextCell ir.frame ir.state prepared)
    (state : next.state = prepared.state) (bindings : next.frame.bindings = prepared.callee.bindings)
    (supplied : ∀ name, name ∈ prepared.supplied ↔ name ∈ fn.params.flatMap parameterNames)
    (before : BindingRel image a next s next.frame callee false)
    (memory : t.machine.mem = s.machine.mem) (initialized : t.initialized = s.initialized)
    (loaded : ∀ home ∈ callee.homes, ∀ r, home.register = some r → Param.value home.name ∈ fn.params →
      t.machine.x r = s.machine.mem.readLE (homeAddress a callee home) 8) :
    BindingRel image a next t next.frame callee true := by
  have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
    (lookup_function lookup).1 function.symm
  intro binding bm
  obtain ⟨home, hm, name, ty, aliases, values⟩ := before binding bm
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · simpa only [memory, initialized, SlotInitialized] using aliases
  · intro value found
    obtain ⟨typed, stored⟩ := values value found
    simp only [Bool.false_and, Bool.false_eq_true, ite_false] at stored
    refine ⟨typed, ?_⟩
    cases indirect : home.indirect with
    | true => simpa only [indirect, Bool.not_true, Bool.and_false, Bool.false_eq_true, ite_false, ite_true,
        memory, initialized, SlotInitialized] using stored
    | false =>
      cases register : home.register with
      | none => simpa only [indirect, register, Option.isSome_none, Bool.and_false, Bool.false_and, Bool.false_eq_true,
          ite_false, memory, initialized, SlotInitialized] using stored
      | some r =>
        have bm' : binding ∈ prepared.callee.bindings := bindings ▸ bm
        have suppliedName : binding.decl.name ∈ prepared.supplied := by
          by_cases hs : binding.decl.name ∈ prepared.supplied
          · exact hs
          · have absent := source.undefined binding bm' hs
            rw [state, absent] at found
            cases found
        have param := parameterHome_of_supplied fn home (by rw [name]; exact (supplied binding.decl.name).mp suppliedName)
        have notInout : inoutFormal fn home.name = false := (checked.2.2.1 home hm).1.symm.trans indirect
        have formal := value_formal_of_direct fn home param notInout
        have bits : s.machine.mem.readLE (homeAddress a callee home) 8 = valueBits value := by
          simpa only [indirect, Bool.false_eq_true, ite_false] using stored.2.2
        simpa only [indirect, register, Option.isSome_some, Option.getD_some, Bool.not_false,
          Bool.true_and, Bool.and_true, ite_true] using (loaded home hm r register formal).trans bits

#print axioms activate_callee
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
