import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.ValueSetup

/-!
[inferred] Argument stores touch a fresh static frame. These byte frames
retain spilled caller homes even where DataRel's active register alternative
would permit the hidden home bytes to vary.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain caller spills across every setup substream.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Recipe

theorem liveSlotsSame_trans (image : Image) (a : EntryInput) (ir : Config)
    (s m t : FragmentV1Machine.State) (first : LiveSlotsSame image a ir s m)
    (last : LiveSlotsSame image a ir m t) : LiveSlotsSame image a ir s t := by
  intro frame active layout member function offset slot
  exact slotSame_trans s m t _ (first frame active layout member function offset slot)
    (last frame active layout member function offset slot)

theorem liveSlotsSame_readOnly (image : Image) (a : EntryInput) (ir : Config)
    (s t : FragmentV1Machine.State) (memory : t.machine.mem = s.machine.mem)
    (initialized : t.initialized = s.initialized) : LiveSlotsSame image a ir s t := by
  intro frame active layout member function offset slot
  exact ⟨congrArg (fun mem : Mem => mem.readLE _ 8) memory, fun j hj => congrFun initialized _⟩

theorem argument_store_liveSlotsSame (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (offset : Nat) (slot : offset ∈ callee.slots) (rt : Fin 31) (scratch : rt ≠ 17) :
    LiveSlotsSame image a ir s (Word.execute (compactMemoryAt false .x rt 6 (callee.offset + offset)) s) := by
  obtain ⟨_, related⟩ := data
  intro frame active layout lm function protectedOffset protectedSlot
  apply store_slotSame a s rt _ _ related.frameBase scratch
  apply allocation_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
    layout callee lm member ?_ protectedOffset offset (live_is_slot layout protectedOffset protectedSlot) slot
  intro equal
  exact fresh frame active ((congrArg FunctionFrame.function equal.symm).trans function)

end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
