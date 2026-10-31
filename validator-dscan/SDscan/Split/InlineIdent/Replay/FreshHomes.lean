import SDscan.Split.InlineIdent.Replay.Hardware
import SDscan.Split.InlineIdent.Replay.Memory

/-! [inferred] A defined home bit identifies the exact full-word frame store.
-- @ref LLP 0002.003#34-producers — fresh equality is justified by the actual overwritten word, not old uninitialized bytes.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_home_key_injective : ∀ left ∈ replayData.homes, ∀ right ∈ replayData.homes,
    replayData.homes.findIdx (· == left) = replayData.homes.findIdx (· == right) → left = right := by decide +kernel

theorem replay_extra_store_home (instruction : Instr) (offset : Nat) (member : offset ∈ replayData.homes)
    (written : (replayMemoryExtra instruction).2.testBit (64+replayData.homes.findIdx (· == offset)) = true) :
    ∃ rt off, instruction = .memory false .x rt (6#5) (.offset off) ∧ off.toNat ∈ replayData.homes ∧ off.toNat = offset := by
  unfold replayMemoryExtra at written
  split at written
  · rename_i _ load rt off
    split at written
    · rename_i candidate
      cases load with
      | true => simp only [ite_true,Prod.snd,Nat.zero_testBit,Bool.false_eq_true] at written
      | false =>
        have home : off.toNat ∈ replayData.homes := List.contains_iff_mem.mp candidate
        refine ⟨rt,off,rfl,home,?_⟩
        have bits := written
        simp only [Bool.false_eq_true,ite_false,Prod.snd,homeBits,List.map_cons,List.map_nil,keyBits_bit,
          List.contains_cons,List.contains_nil,Bool.or_false,beq_iff_eq] at bits
        exact replay_home_key_injective off.toNat home offset member (by omega)
    · simp only [Prod.snd,Nat.zero_testBit,Bool.false_eq_true] at written
  · simp only [Prod.snd,Nat.zero_testBit,Bool.false_eq_true] at written

#print axioms replay_extra_store_home
end SDscan.Split.InlineIdent
