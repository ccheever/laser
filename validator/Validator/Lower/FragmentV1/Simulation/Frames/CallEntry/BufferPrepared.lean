import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.BufferSetup
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Ready
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.FormalHomes

/-!
[inferred] Extending the source buffer list installs the corresponding two
machine slots. Distinct descriptor names protect old descriptors, and the
scalar/descriptor slot partition protects every prepared scalar binding.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — extend prepared storage with forwarded buffer descriptors.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem buffer_prepared (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (ctx : Context) (context : ContextAt p image ir ctx)
    (data : DataRel p image a ir s) (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (before after : Prepared) (spec : BufferParam) (actual : Name)
    (source : prepareArg ir.frame before (.buffer spec) (.buffer actual) = .ok after)
    (ready : PreparedBindings image a ir callee before s)
    (descriptors : PreparedDescriptors a callee before s) (start finish : Nat)
    (window : Window whole (prepareArgument ctx callee (.buffer spec) (.buffer actual)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      PreparedBindings image a ir callee after t ∧ PreparedDescriptors a callee after t ∧
      LiveSlotsSame image a ir s t := by
  cases argumentTransfer ir.frame before after (.buffer spec) (.buffer actual) source with
  | buffer _ _ buffer sourceBuffer layout writable unreserved unshared unsupplied =>
    obtain ⟨home, t, homeFound, segment, tData, tPC, base, length, baseInit, lengthInit, preserved, live⟩ :=
      buffer_setup p candidate image static a ir s ctx context data whole labels all bytes gathered pools resolved
        callee member fresh spec actual buffer sourceBuffer start finish window pc
    have homeFacts := descriptor_lookup callee spec.name home homeFound
    refine ⟨t, segment, tData, tPC, ?_, ?_, live⟩
    · intro binding bindingMember supplied
      apply ReadyBinding.transport image a ir callee before.state before.state s t binding
        (ready binding bindingMember supplied) rfl
      intro scalar scalarMember name
      have different := home_descriptor_ne p image.allocation static.allocation callee member scalar scalarMember home homeFacts.1
      exact preserved scalar.offset (home_is_slot callee scalar scalarMember) different.1 different.2
    · intro actualBuffer bufferMember
      rcases List.mem_append.mp bufferMember with previous | added
      · have differentName : actualBuffer.name ≠ spec.name := by
          intro equal
          have absent := List.any_eq_false.mp unsupplied actualBuffer previous
          apply absent
          simp only [equal, beq_self_eq_true]
        apply ReadyDescriptor.transport a callee s t actualBuffer (descriptors actualBuffer previous)
        intro older olderMember olderName
        have different : older.name ≠ home.name := by rw [olderName, homeFacts.2]; exact differentName
        constructor
        · apply preserved older.baseOffset (live_is_slot callee _ (live_descriptor callee older olderMember).1)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
        · apply preserved older.lengthOffset (live_is_slot callee _ (live_descriptor callee older olderMember).2)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
          · exact descriptor_slots_ne p image.allocation static.allocation callee member older home olderMember homeFacts.1
              different _ _ (by simp) (by simp)
      · have equal := List.mem_singleton.mp added
        subst actualBuffer
        exact ⟨home, homeFacts.1, homeFacts.2, base, length, baseInit, lengthInit⟩

#print axioms buffer_prepared
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
