import Validator.Lower.FragmentV1.Simulation.Frames.Storage
import Validator.Lower.FragmentV1.Simulation.Frames.Reload
import Validator.Lower.FragmentV1.SlotValues
import Validator.Lower.FragmentV1.LinearPaths

/-!
[inferred] Exact encoded argument stores, including forwarded inout addresses.
Safety follows from checked slots and the related caller's initialization;
only the syntactic instruction slice and its entry PC are additional inputs.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — forward ancestor addresses and fill full callee parameter slots.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem homePointer_recipe (layout : FunctionFrame) (home : Home) :
    ActionCode (Certificate.homePointer layout home 0) (compactHomePointer layout home) := by
  unfold Certificate.homePointer compactHomePointer
  split
  · exact action_memoryAt true .x 0 6 _
  · exact action_sequence _ _ _ _ (action_constant 0 _)
      (action_instruction (add 0 6 0))

theorem homePointer_mem (layout : FunctionFrame) (home : Home) (s : Arm64.State) :
    (Lower.execList (compactHomePointer layout home) s).mem = s.mem := by
  unfold compactHomePointer
  split <;> simp [compactMemoryAt_load_mem, compactAddress_mem]

theorem homePointer_base (layout : FunctionFrame) (home : Home) (s : Arm64.State) :
    (Lower.execList (compactHomePointer layout home) s).x 6 = s.x 6 := by
  unfold compactHomePointer
  split <;> simp [compactMemoryAt_load_other, compactAddress_other]

theorem homePointer_linear (layout : FunctionFrame) (home : Home) :
    linear (compactHomePointer layout home) = true := by
  unfold compactHomePointer
  split <;> simp [compactMemoryAt_linear, compactAddress, add, sequential]

theorem homePointer_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (layout : FunctionFrame) (home : Home)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (bound : layout.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (homeAddress a layout home)) :
    Word.Safe (compactHomePointer layout home) s := by
  unfold compactHomePointer
  split
  · exact compactSlot_safe p a s 0 _ true base region noWrap bound (fun _ => initialized)
  · exact compactAddress_safe 0 6 _ s

def forwardAddress (source : FunctionFrame) (home : Home) (callee : FunctionFrame) (offset : Nat) :
    List Arm64.Instr :=
  compactHomePointer source home ++ compactMemoryAt false .x 0 6 (callee.offset + offset)

theorem forwardAddress_recipe (source : FunctionFrame) (home : Home) (callee : FunctionFrame) (offset : Nat) :
    ActionCode (do Certificate.homePointer source home 0; Certificate.slot false 0 callee offset)
      (forwardAddress source home callee offset) :=
  action_sequence _ _ _ _ (homePointer_recipe source home) (action_memoryAt false .x 0 6 _)

theorem forwardAddress_mem (source : FunctionFrame) (home : Home) (callee : FunctionFrame)
    (offset : Nat) (s : Arm64.State) :
    (Lower.execList (forwardAddress source home callee offset) s).mem =
      s.mem.writeLE (s.x 6 + BitVec.ofNat 64 (callee.offset + offset)) 8
        (if home.indirect then s.mem.readLE (s.x 6 + BitVec.ofNat 64 (source.offset + home.offset)) 8
          else s.x 6 + BitVec.ofNat 64 (source.offset + home.offset)) := by
  simp [forwardAddress, compactMemoryAt_store, homePointer_mem, homePointer_base,
    compactHomePointer_value, Arm64.Size.bytes]

theorem forwardAddress_value (source : FunctionFrame) (home : Home) (callee : FunctionFrame)
    (offset : Nat) (s : Arm64.State) :
    (Lower.execList (forwardAddress source home callee offset) s).mem.readLE
      (s.x 6 + BitVec.ofNat 64 (callee.offset + offset)) 8 =
        (if home.indirect then s.mem.readLE (s.x 6 + BitVec.ofNat 64 (source.offset + home.offset)) 8
          else s.x 6 + BitVec.ofNat 64 (source.offset + home.offset)) := by
  rw [forwardAddress_mem]
  exact readLE_writeLE _ _ 8 _ (by decide)

theorem forwardAddress_initialized (source : FunctionFrame) (home : Home) (callee : FunctionFrame)
    (offset : Nat) (s : FragmentV1Machine.State) :
    SlotInitialized (Word.execute (forwardAddress source home callee offset) s)
      (s.machine.x 6 + BitVec.ofNat 64 (callee.offset + offset)) := by
  rw [forwardAddress, Word.execute_append]
  have initialized := compactMemoryAt_initializes (Word.execute (compactHomePointer source home) s)
    0 6 (callee.offset + offset) (by decide)
  simpa only [Word.execute_machine, homePointer_base] using initialized

theorem forwardAddress_linear (source : FunctionFrame) (home : Home) (callee : FunctionFrame) (offset : Nat) :
    linear (forwardAddress source home callee offset) = true := by
  simp only [forwardAddress, linear_append, homePointer_linear, compactMemoryAt_linear, Bool.and_self]

theorem forwardAddress_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (source : FunctionFrame) (home : Home) (callee : FunctionFrame) (offset : Nat)
    (base : s.machine.x 6 = a.frames) (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (sourceBound : source.offset + home.offset + 8 ≤ p.entry.frameBytes)
    (targetBound : callee.offset + offset + 8 ≤ p.entry.frameBytes)
    (initialized : SlotInitialized s (homeAddress a source home)) :
    Word.Safe (forwardAddress source home callee offset) s := by
  apply (Word.safe_append _ _ s).mpr
  refine ⟨homePointer_safe p a s source home base region noWrap sourceBound initialized,
    compactSlot_safe p a _ 0 _ false ?_ ?_ noWrap targetBound (by simp)⟩
  · rw [Word.execute_machine]
    exact (homePointer_base source home s.machine).trans base
  · simpa only [Word.execute_entry] using region

theorem located_linear_append (image : Image) (s : FragmentV1Machine.State)
    (before code after : List Arm64.Instr) (linear : Recipe.linear code = true)
    (instructions : image.intentions = before ++ code ++ after)
    (pc : s.machine.pc = s.entry.input.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    Word.Located image code s := by
  apply Word.located_of_linear_slice image code s before.length linear
  · intro j hj
    have remaining : image.intentions.drop before.length = code ++ after := by
      rw [instructions, List.append_assoc, List.drop_append_length]
    have index : (image.intentions.drop before.length)[j]? = code[j]? := by
      rw [remaining, List.getElem?_append_left hj]
    simpa only [List.getElem?_drop] using index
  · exact pc

theorem encoded_forwardAddress (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s)
    (source callee : FunctionFrame) (home : Home) (offset : Nat)
    (sourceMember : source ∈ image.allocation.frames) (sourceFunction : source.function = ir.frame.function)
    (homeMember : home ∈ source.homes) (calleeMember : callee ∈ image.allocation.frames)
    (offsetMember : offset ∈ callee.slots) (before after : List Arm64.Instr)
    (instructions : image.intentions = before ++ forwardAddress source home callee offset ++ after)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 (4 * before.length)) :
    ∃ t, Word.Segment image s t ∧
      t.machine.mem.readLE (homeAddress a callee {home with offset}) 8 =
        (if home.indirect then s.machine.mem.readLE (homeAddress a source home) 8
          else homeAddress a source home) ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + offset)) := by
  refine ⟨Word.execute (forwardAddress source home callee offset) s,
    ⟨_, rfl, ?_, ?_⟩, ?_, ?_⟩
  · apply located_linear_append image s before _ after (forwardAddress_linear source home callee offset) instructions
    simpa only [related.snapshot.1] using pc
  · have initialized := (related.homeStorage ir.frame (by simp) source sourceMember sourceFunction home homeMember).1
    apply forwardAddress_safe p a s source home callee offset related.frameBase ?_ related.artifactEntry.frameNoWrap
      (allocation_slot_bound p image.allocation static.allocation source sourceMember home.offset
        (home_is_slot source home homeMember))
      (allocation_slot_bound p image.allocation static.allocation callee calleeMember offset offsetMember) initialized
    rw [related.snapshot.2]
    exact privateFrameRegion_mem p a
  · rw [Word.execute_machine]
    simpa only [homeAddress, related.frameBase] using forwardAddress_value source home callee offset s.machine
  · simpa only [related.frameBase] using forwardAddress_initialized source home callee offset s

#print axioms forwardAddress_recipe
#print axioms encoded_forwardAddress

end Validator.Lower.FragmentV1.Simulation.Frames
