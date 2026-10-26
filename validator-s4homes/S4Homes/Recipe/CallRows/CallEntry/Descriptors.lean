import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Activate

/-!
[observed] Reuse S3 descriptor inheritance after configured parameter setup.
-- @ref LLP 0002.003#118-s4-the-route — retain descriptor and pool provenance at recipeCall entry.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1
open Simulation.Frames (lookup_function)
open Simulation.Frames.CallEntry (PreparedDescriptors arguments_buffers_include)
set_option backward.isDefEq.respectTransparency false

theorem inherited_descriptorRel (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config) (s : FragmentV1Machine.State)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (frame : Frame) (state : State) (prepared : Prepared) (args : List CallArg)
    (arguments : prepareArgs ir.frame {callee := frame, state} fn.params args = .ok prepared)
    (ready : PreparedDescriptors a callee prepared s)
    (buffers : next.frame.buffers = prepared.callee.buffers ++ ir.frame.buffers.filter (·.role == .constant))
    (noCollision : (ir.frame.buffers.filter (·.role == .constant)).any
      (fun buffer => prepared.callee.buffers.any (·.name == buffer.name)) = false) :
    DescriptorRel a next.frame callee s := by
  have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
    (lookup_function lookup).1 function.symm
  have explicit := (arguments_buffers_include ir.frame {callee := frame, state} prepared fn.params args arguments).2
  intro buffer bm notPrivate required
  rw [buffers] at bm
  rcases List.mem_append.mp bm with parameter | pool
  · obtain ⟨home, hm, name, base, length, baseInit, lengthInit⟩ := ready buffer parameter
    exact ⟨home, hm, name, by simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using base,
      by simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using length,
      by simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using baseInit,
      by simpa only [BitVec.add_assoc, ← BitVec.ofNat_add] using lengthInit⟩
  · have constant : buffer.role = .constant := by
      have check := (List.mem_filter.mp pool).2
      cases role : buffer.role <;> first | rfl | (simp only [role] at check; cases check)
    have descriptor := required.resolve_left (not_not_intro constant)
    rw [checked.2.1] at descriptor
    obtain ⟨param, pm, specName⟩ := List.mem_filterMap.mp descriptor
    cases param with
    | value name | inout names => all_goals cases specName
    | buffer spec =>
      have same : spec.name = buffer.name := Option.some.inj specName
      obtain ⟨actual, am, actualName⟩ := explicit spec pm
      have absent := List.any_eq_false.mp noCollision buffer pool
      have absent := List.any_eq_false.mp (Bool.eq_false_iff.mpr absent) actual am
      have name : actual.name = buffer.name := actualName.trans same
      rw [name, beq_self_eq_true] at absent
      contradiction

#print axioms inherited_descriptorRel
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
