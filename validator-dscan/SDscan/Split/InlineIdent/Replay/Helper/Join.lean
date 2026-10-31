import SDscan.Split.InlineIdent.Replay.Join
import SDscan.Split.InlineIdent.ScalarHelper.Loop
import SDscan.Split.InlineIdent.Helper.Scan

/-! [inferred] Locally replay the unchanged helper without importing another row lane.
-- @ref LLP 0002.003#34-producers — use its own actual clobbers and physical continuation.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_helper_join (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 1832) (member : next ∈ (replayRow number).next)
    (key : Nat) (needed : (replayRow next).live.testBit key = true) :
    key ∉ [0,1,4,8,12,13,17,30,32] := by
  have checked := replay_join_checked number bound
  rw [replayJoinCheck,if_pos site] at checked
  have mask := (Bool.and_eq_true_iff.mp (List.all_eq_true.mp checked next member)).2
  have absent := replay_zero_mask _ _ mask key needed
  rw [keyBits_bit] at absent
  intro forbidden
  have present := List.contains_iff_mem.mpr forbidden
  rw [present] at absent
  contradiction

theorem replay_helper_carry (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 1832) (member : next ∈ (replayRow number).next)
    (key : Nat) (small : key < 31) (needed : (replayRow next).live.testBit key = true)
    (cursor : key ≠ 11) : (replayRow number).live.testBit key = true := by
  have facts := replay_facts number bound
  have effects : replayEffects (replayRow number).index =
      some (keyBits [6,11,10],keyBits [0,1,4,8,11,12,13,17,30,32] ||| homeBits replayData.helperHomes) := by
    rw [site]; rfl
  have definitionEq : (replayRow number).definitions =
      keyBits [0,1,4,8,11,12,13,17,30,32] ||| homeBits replayData.helperHomes :=
    congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans effects))
  apply facts.carry next member key needed
  rw [definitionEq,Nat.testBit_or,replay_home_bits_low _ key (by omega),Bool.or_false,keyBits_bit]
  have allowed := replay_helper_join number next bound site member key needed
  apply Bool.eq_false_iff.mpr
  intro present
  have found := List.contains_iff_mem.mp present
  simp only [List.mem_cons,List.not_mem_nil,or_false] at found allowed
  omega

theorem replay_helper_live (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 1832) (member : next ∈ (replayRow number).next)
    (a : EntryInput) (base : Addr) (source target : FragmentV1Machine.State)
    (start limit finish : Nat) (scalar : ScalarHelper.ScalarLoopWitness base source finish)
    (neon : Helper.ScanWitness a base target start limit) (same : neon.result = finish)
    (incoming : ReplayLive (replayRow number).live source.machine target.machine) :
    ReplayLive (replayRow next).live (Word.execute (scalar.indices.map ScalarHelper.scalarGet) source).machine
      (Word.execute (neon.indices.map Helper.atTarget) target).machine := by
  intro key needed
  have allowed := replay_helper_join number next bound site member key needed
  simp only [List.mem_cons,List.not_mem_nil,or_false] at allowed
  by_cases physical : key < 31
  · let r : Fin 31 := ⟨key,physical⟩
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    change (Word.execute (scalar.indices.map ScalarHelper.scalarGet) source).machine.x r =
      (Word.execute (neon.indices.map Helper.atTarget) target).machine.x r
    by_cases cursor : key = 11
    · have equal : r = 11 := Fin.ext cursor
      rw [equal,scalar.cursor,neon.cursor,same]
    · have notClobbered : r.val ∉ ScalarHelper.scalarClobbers := by
        simp only [ScalarHelper.scalarClobbers,List.mem_cons,List.not_mem_nil,or_false] at allowed ⊢
        dsimp [r]
        omega
      rw [scalar.gp r notClobbered,neon.gp r (by dsimp [r]; omega) (by dsimp [r]; omega) cursor (by dsimp [r]; omega) (by dsimp [r]; omega)]
      exact replay_live_register _ source.machine target.machine incoming r
        (replay_helper_carry number next bound site member key physical needed cursor)
  · have flags : key ≠ 32 := by intro equal; subst key; simp at allowed
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,
      Nat.not_lt_zero,and_false,ite_false]

#print axioms replay_helper_live
end SDscan.Split.InlineIdent
