import SDscan.Split.InlineIdent.Replay.Memory
import SDscan.Reference
import SClean.Split.Control.PoolTail

/-! [inferred] The immutable literal tail is identical in all five frozen images.
-- @ref LLP 0002.003#34-producers — compare pool bytes from actual placed words.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem replay_pool_tail : ∀ stage : Fin 5, (imageAt stage).words.drop 6027 = (imageAt 0).words.drop 6027 := by decide +kernel

theorem replay_pool_word (stage : Fin 5) (index : Nat) (bound : index < 78) :
    (imageAt stage).words[6027+index]'(by rw [word_count]; omega) =
      (imageAt 0).words[6027+index]'(by rw [word_count]; omega) := by
  have same := congrArg (fun words : List (BitVec 32) => words[index]?) (replay_pool_tail stage)
  simpa only [List.getElem?_drop,List.getElem?_eq_getElem (show 6027+index < (imageAt stage).words.length by rw [word_count]; omega),
    List.getElem?_eq_getElem (show 6027+index < (imageAt 0).words.length by rw [word_count]; omega),Option.some.injEq] using same

theorem replay_pool_placed (stage : Fin 5) (base : Addr) (source target : Mem)
    (sourcePlaced : Placed (imageAt 0).words base source) (targetPlaced : Placed (imageAt stage).words base target) :
    ∀ byte, byte < 312 → source (base+24108+BitVec.ofNat 64 byte) = target (base+24108+BitVec.ofNat 64 byte) := by
  intro byte bound
  have last : byte%4 < 4 := Nat.mod_lt _ (by decide)
  have left := SClean.Split.Control.placed_byte (imageAt 0).words base source sourcePlaced (6027+byte/4)
    (by rw [word_count]; omega) (byte%4) last
  have right := SClean.Split.Control.placed_byte (imageAt stage).words base target targetPlaced (6027+byte/4)
    (by rw [word_count]; omega) (byte%4) last
  rw [replay_pool_word stage (byte/4) (by omega)] at right
  have address : base+BitVec.ofNat 64 (4*(6027+byte/4))+BitVec.ofNat 64 (byte%4) = base+24108+BitVec.ofNat 64 byte := by
    have arithmetic : 4*(6027+byte/4)+byte%4 = 24108+byte := by omega
    rw [BitVec.add_assoc,←BitVec.ofNat_add,arithmetic,BitVec.ofNat_add,←BitVec.add_assoc]
    rfl
  rw [address] at left right
  exact left.trans right.symm

#print axioms replay_pool_placed
end SDscan.Split.InlineIdent
