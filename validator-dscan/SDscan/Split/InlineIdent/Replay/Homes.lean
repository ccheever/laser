import SDscan.Split.InlineIdent.Replay.Bits
import SDscan.Split.InlineIdent.Origins.FrameClass

/-! [inferred] All omitted scalar homes are aligned, bounded and unborrowed.
-- @ref LLP 0002.003#34-producers — interpret the exact candidate-home list, not all private memory.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem replay_homes_valid : ∀ offset ∈ replayData.homes,
    offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SPromote.Context.proposal.taken := by decide +kernel

theorem replay_classified_outside (a : EntryInput) (address : Addr) (width : Nat)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (classified : FrameClass a.frames address width) :
    SPromote.Scope.Outside a.frames replayData.homes address width := by
  intro byte byteBound offset member k kBound
  obtain ⟨aligned,bounded,notTaken⟩ := replay_homes_valid offset member
  let slot : Fin 3238 := ⟨offset/8,by omega⟩
  have position : 8*slot.val = offset := by dsimp [slot]; omega
  have outside := frame_class_outside a.frames nowrap slot (by rw [position]; exact notTaken) address width classified
  rw [position] at outside
  exact outside byte byteBound offset (List.mem_singleton_self offset) k kBound

#print axioms replay_classified_outside
end SDscan.Split.InlineIdent
