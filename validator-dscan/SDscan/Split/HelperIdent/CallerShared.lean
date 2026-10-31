import SDscan.Split.HelperIdent.CallerCopyTransfer
import SDscan.Split.HelperIdent.CommonWords

/-! [observed] Shared vendor save homes are outside both private callee frames.
-- @ref LLP 0002.003#34-producers — frame the vendor's live saved values.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SPromote.CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def callerSharedOffsets : List Nat := [8976,8984,8992,9000,9008,9016,9024,9032,9040,9048,9056,9064,9072,9080,9088,10768,10784,11048,11056]
def callerSharedNames : List Nat := callerSharedOffsets.map (100000+·)

 theorem caller_shared_bounds : ∀ offset ∈ callerSharedOffsets,
    offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ ignoredSlots := by decide +kernel

 theorem caller_shared_word (run : Run 0) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (q : Nat) (member : q ∈ callerSharedNames) :
    SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q := by
  obtain ⟨offset,found,rfl⟩ := List.mem_map.mp member
  have bounds := caller_shared_bounds offset found
  exact common_word run source target paired.memory offset bounds.1 bounds.2.1 bounds.2.2

 theorem caller_shared_ghost (run : Run 0) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (offset : Nat) (member : offset ∈ callerSharedOffsets) :
    ∀ j, j < 8 → source.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 j) =
      target.initialized (run.a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 j) := by
  have bounds := caller_shared_bounds offset member
  intro j jb
  exact (paired.memory _ (frame_common run offset bounds.1 bounds.2.1 bounds.2.2 j jb)).2

 theorem caller_copy_related (run : Run 0) (source target : FragmentV1Machine.State)
    (paired : GateMeta run source target) (roots : RootsEqual run.a source target)
    (scratch : ∀ q ∈ ([3,4] : List Nat), SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q)
    (ops : List (Copy 3238)) (outputs : List Nat)
    (checked : ∀ q ∈ copyNeeds ops outputs, q ∈ callerRoots++[3,4]++callerSharedNames) :
    ∀ q ∈ copyNeeds ops outputs,
      SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q := by
  intro q member
  have selected := checked q member
  simp only [List.mem_append] at selected
  rcases selected with (root | temp) | shared
  · exact roots_view run.a source target roots q root
  · exact scratch q temp
  · exact caller_shared_word run source target paired q shared

#print axioms caller_copy_related
end SDscan.Split.HelperIdent.Contextual
