import SDscan.Split.HelperIdent.CopyResources

/-! [inferred] Shared frame words and fresh private result cells provide the
specific word-view roots used by checked caller copy blocks.
-- @ref LLP 0002.003#34-producers — interpret symbolic copy roots as actual retained words.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem view_slot_at (frame : Addr) (s : Arm64.State) (offset : Nat)
    (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904) :
    SPromote.WordView.view 3238 frame s (100000+offset) = s.mem.readLE (frame+BitVec.ofNat 64 offset) 8 := by
  let slot : Fin 3238 := ⟨offset/8,by omega⟩
  have equal : 8*slot.val = offset := by dsimp only [slot]; omega
  have value := SPromote.WordView.slot 3238 frame s slot
  rw [equal] at value
  exact value

theorem common_word (run : Run 0) (source target : FragmentV1Machine.State)
    (memory : SPromote.MemoryFrame.EqualOn (Common run.a) source target) (offset : Nat)
    (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904) (outside : offset ∉ ignoredSlots) :
    SPromote.WordView.view 3238 run.a.frames source.machine (100000+offset) = SPromote.WordView.view 3238 run.a.frames target.machine (100000+offset) := by
  rw [view_slot_at run.a.frames source.machine offset aligned bounded,view_slot_at run.a.frames target.machine offset aligned bounded]
  apply Lower.readLE_congr
  intro byte bound
  exact (memory _ (frame_common run offset aligned bounded outside byte bound)).1

theorem cell_word (a : EntryInput) (source target : FragmentV1Machine.State) (offset : Nat)
    (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904) (cell : CellPair a offset source target) :
    SPromote.WordView.view 3238 a.frames source.machine (100000+offset) = SPromote.WordView.view 3238 a.frames target.machine (100000+offset) := by
  rw [view_slot_at a.frames source.machine offset aligned bounded,view_slot_at a.frames target.machine offset aligned bounded]
  exact cell.1

#print axioms common_word
end SDscan.Split.HelperIdent.Contextual
