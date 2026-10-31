import SDscan.Split.HelperIdent.MemoryViews

/-! [inferred] Sequential copy blocks have explicit symbolic input names.
Only a store's payload and the named continuation outputs need equality;
private dead registers and homes can differ throughout the block.
-- @ref LLP 0002.003#34-producers — compose actual caller saves and reloads without expanding private heaps.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def storeInputs : Copy 3238 → List Nat | .store input _ => [input.val] | _ => []
def copyNeeds : List (Copy 3238) → List Nat → List Nat
  | [],after => after
  | op::rest,after => storeInputs op++(copyNeeds rest after).map (SPromote.Transfer.origins [op.pair])

theorem copies_pair (a : EntryInput) (source target : FragmentV1Machine.State)
    (operations : List (Copy 3238)) (after : List Nat)
    (sourceBase : source.machine.x 6 = a.frames) (targetBase : target.machine.x 6 = a.frames)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (baseSafe : ∀ op ∈ operations, op.baseSafe)
    (memory : SPromote.MemoryFrame.EqualOn (Common a) source target)
    (related : ∀ q ∈ copyNeeds operations after,
      SPromote.WordView.view 3238 a.frames source.machine q = SPromote.WordView.view 3238 a.frames target.machine q) :
    SPromote.MemoryFrame.EqualOn (Common a) (Word.execute (operations.map Copy.instruction) source) (Word.execute (operations.map Copy.instruction) target) ∧
    ∀ q ∈ after, SPromote.WordView.view 3238 a.frames (Word.execute (operations.map Copy.instruction) source).machine q =
      SPromote.WordView.view 3238 a.frames (Word.execute (operations.map Copy.instruction) target).machine q := by
  induction operations generalizing source target with
  | nil => exact ⟨memory,related⟩
  | cons op rest ih =>
    have nextRelated : ∀ q ∈ copyNeeds rest after,
        SPromote.WordView.view 3238 a.frames (Word.exec op.instruction source).machine q =
          SPromote.WordView.view 3238 a.frames (Word.exec op.instruction target).machine q := by
      intro q member
      change SPromote.WordView.view 3238 a.frames (Arm64.exec op.instruction source.machine) q = SPromote.WordView.view 3238 a.frames (Arm64.exec op.instruction target.machine) q
      rw [view_copy a.frames 3238 source.machine op sourceBase nowrap,view_copy a.frames 3238 target.machine op targetBase nowrap]
      change SPromote.Transfer.execute [op.pair] (SPromote.WordView.view 3238 a.frames source.machine) q = SPromote.Transfer.execute [op.pair] (SPromote.WordView.view 3238 a.frames target.machine) q
      rw [SPromote.Transfer.execute_origin,SPromote.Transfer.execute_origin]
      exact related _ (List.mem_append_right _ (List.mem_map.mpr ⟨q,member,rfl⟩))
    have nextMemory : SPromote.MemoryFrame.EqualOn (Common a) (Word.exec op.instruction source) (Word.exec op.instruction target) := by
      cases op with
      | store input slot =>
        have value := related input.val (List.mem_append_left _ (List.mem_singleton_self _))
        have equal : source.machine.x input = target.machine.x input := by simpa only [SPromote.WordView.register] using value
        have result := SPromote.MemoryFrame.common_store (Common a) source target .x input 6 (BitVec.ofNat 64 (8*slot.val))
          (by decide) (sourceBase.trans targetBase.symm) equal memory
        exact result
      | load output slot =>
        exact SPromote.MemoryFrame.pair_frame _ source target _ _ memory
          (SPromote.MemoryFrame.no_stores _ _ source rfl) (SPromote.MemoryFrame.no_stores _ _ target rfl)
      | move output input =>
        exact SPromote.MemoryFrame.pair_frame _ source target _ _ memory
          (SPromote.MemoryFrame.no_stores _ _ source rfl) (SPromote.MemoryFrame.no_stores _ _ target rfl)
    exact ih (Word.exec op.instruction source) (Word.exec op.instruction target)
      ((copy_base source.machine op (baseSafe op (List.mem_cons_self))).trans sourceBase)
      ((copy_base target.machine op (baseSafe op (List.mem_cons_self))).trans targetBase)
      (fun item member => baseSafe item (List.mem_cons_of_mem _ member)) nextMemory nextRelated

#print axioms copies_pair
end SDscan.Split.HelperIdent.Contextual
