import SDscan.Split.InlineIdent.Replay.Join
import SDscan.Split.InlineIdent.Replay.Memory

/-! [inferred] Dirty inline spill homes are dead at each checked continuation.
-- @ref LLP 0002.003#34-producers — carry only demanded private words across the replacement.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_home_bit_member (homes : List Nat) (offset : Nat) (member : offset ∈ homes) :
    (homeBits homes).testBit (64+replayData.homes.findIdx (· == offset)) = true := by
  rw [homeBits,keyBits_bit]
  exact List.contains_iff_mem.mpr (List.mem_map.mpr ⟨offset,member,rfl⟩)

theorem replay_inline_home_dead (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 3360) (member : next ∈ (replayRow number).next)
    (offset : Nat) (needed : ReplayHomeLive (replayRow next).live offset) :
    offset ∉ replayData.inlineHomes := by
  have checked := replay_join_checked number bound
  rw [replayJoinCheck,if_neg (by omega),if_pos site] at checked
  have mask := (Bool.and_eq_true_iff.mp (List.all_eq_true.mp checked next member)).1
  have absent := replay_zero_mask _ _ mask _ needed
  intro dirty
  rw [replay_home_bit_member _ offset dirty] at absent
  contradiction

theorem replay_inline_home_carry (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 3360) (member : next ∈ (replayRow number).next)
    (offset : Nat) (needed : ReplayHomeLive (replayRow next).live offset) :
    ReplayHomeLive (replayRow number).live offset := by
  have facts := replay_facts number bound
  have effects : replayEffects (replayRow number).index =
      some (keyBits [6,5,7],keyBits [0,1,4,5,8,17,30,32] ||| homeBits replayData.inlineHomes) := by
    rw [site]; rfl
  have definitionEq : (replayRow number).definitions =
      keyBits [0,1,4,5,8,17,30,32] ||| homeBits replayData.inlineHomes :=
    congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans effects))
  apply facts.carry next member _ needed
  have checked := replay_join_checked number bound
  rw [replayJoinCheck,if_neg (by omega),if_pos site] at checked
  have mask := (Bool.and_eq_true_iff.mp (List.all_eq_true.mp checked next member)).1
  have absent := replay_zero_mask _ _ mask _ needed
  rw [definitionEq,Nat.testBit_or,absent,Bool.or_false,keyBits_bit]
  apply Bool.eq_false_iff.mpr
  intro present
  have found := List.contains_iff_mem.mp present
  simp only [List.mem_cons,List.not_mem_nil,or_false] at found
  omega

theorem replay_inline_homes_subset : ∀ offset ∈ replayData.inlineHomes, offset ∈ replayData.homes := by decide +kernel

#print axioms replay_inline_home_dead
#print axioms replay_inline_home_carry
end SDscan.Split.InlineIdent
