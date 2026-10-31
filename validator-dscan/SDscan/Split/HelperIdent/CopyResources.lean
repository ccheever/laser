import SDscan.Split.HelperIdent.CopyCells

/-! [inferred] Copy-block read requirements and fresh spills are named by
literal byte offsets. Definedness follows actual stores and remains monotone.
-- @ref LLP 0002.003#34-producers — derive caller-frame initialization without assuming stale homes are defined.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def copyLoads (operations : List (Copy 3238)) : List Nat := operations.filterMap fun op => match op with | .load _ slot => some (8*slot.val) | _ => none
def copyStores (operations : List (Copy 3238)) : List Nat := operations.filterMap fun op => match op with | .store _ slot => some (8*slot.val) | _ => none

theorem copies_need (a : EntryInput) (s : FragmentV1Machine.State) (operations : List (Copy 3238))
    (initialized : ∀ offset ∈ copyLoads operations, SlotInitialized s (a.frames+BitVec.ofNat 64 offset)) :
    ∀ op ∈ operations, SPromote.CopySafety.Needs a.frames s op := by
  intro op member
  cases op with
  | store input slot => trivial
  | move output input => trivial
  | load output slot =>
    exact initialized (8*slot.val) (List.mem_filterMap.mpr ⟨.load output slot,member,rfl⟩)

theorem copies_initialized (a : EntryInput) (s : FragmentV1Machine.State) (operations : List (Copy 3238))
    (base : s.machine.x 6 = a.frames) (baseSafe : ∀ op ∈ operations, op.baseSafe) :
    ∀ offset ∈ copyStores operations, SlotInitialized (Word.execute (operations.map Copy.instruction) s) (a.frames+BitVec.ofNat 64 offset) := by
  intro offset member
  obtain ⟨op,found,equal⟩ := List.mem_filterMap.mp member
  cases op with
  | load output slot => contradiction
  | move output input => contradiction
  | store input slot =>
    have same : 8*slot.val = offset := Option.some.inj equal
    rw [←same]
    exact SPromote.CopySafety.spill_sequence_initializes a.frames s operations input slot baseSafe base found

theorem initialized_common (run : Run 0) (source target : FragmentV1Machine.State)
    (memory : SPromote.MemoryFrame.EqualOn (Common run.a) source target) (offset : Nat)
    (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904) (outside : offset ∉ ignoredSlots)
    (initialized : SlotInitialized source (run.a.frames+BitVec.ofNat 64 offset)) :
    SlotInitialized target (run.a.frames+BitVec.ofNat 64 offset) := by
  intro byte bound
  rw [←(memory _ (frame_common run offset aligned bounded outside byte bound)).2]
  exact initialized byte bound

#print axioms copies_initialized
end SDscan.Split.HelperIdent.Contextual
