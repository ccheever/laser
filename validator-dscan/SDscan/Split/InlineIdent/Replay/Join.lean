import SDscan.Split.InlineIdent.Replay.PureRow
import SDscan.Split.InlineIdent.Scalar.Loop
import SDscan.Split.InlineIdent.Scan

/-! [inferred] The checked inline continuation observes the common cursor and framed registers.
-- @ref LLP 0002.003#34-producers — consume actual liveness rather than equating dead scalar temporaries.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_home_bits_low (homes : List Nat) (key : Nat) (small : key < 64) :
    (homeBits homes).testBit key = false := by
  rw [homeBits,keyBits_bit]
  apply Bool.eq_false_iff.mpr
  intro present
  obtain ⟨offset,_,equal⟩ := List.mem_map.mp (List.contains_iff_mem.mp present)
  omega

theorem replay_join_checked (number : Nat) (bound : number < 4669) :
    replayJoinCheck (replayRow number) = true := by
  have checked := replay_checked number bound
  simp only [replayCheck,Bool.and_eq_true] at checked
  exact checked.2

theorem replay_zero_mask (bits mask : Nat) (checked : subsetBits (bits &&& mask) 0 = true)
    (key : Nat) (needed : bits.testBit key = true) : mask.testBit key = false := by
  apply Bool.eq_false_iff.mpr
  intro member
  have impossible := subsetBits_sound _ _ checked key (by simp only [Nat.testBit_and,needed,member,Bool.true_and])
  simpa only [Nat.zero_testBit,Bool.false_eq_true] using impossible

theorem replay_inline_join (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 3360) (member : next ∈ (replayRow number).next)
    (key : Nat) (needed : (replayRow next).live.testBit key = true) :
    key ∉ [0,1,4,8,17,30,32] := by
  have checked := replay_join_checked number bound
  rw [replayJoinCheck,if_neg (by omega),if_pos site] at checked
  have mask := (Bool.and_eq_true_iff.mp (List.all_eq_true.mp checked next member)).2
  have absent := replay_zero_mask _ _ mask key needed
  rw [keyBits_bit] at absent
  intro forbidden
  have present := List.contains_iff_mem.mpr forbidden
  rw [present] at absent
  contradiction

theorem replay_inline_carry (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 3360) (member : next ∈ (replayRow number).next)
    (key : Nat) (small : key < 31) (needed : (replayRow next).live.testBit key = true)
    (cursor : key ≠ 5) : (replayRow number).live.testBit key = true := by
  have facts := replay_facts number bound
  have effects : replayEffects (replayRow number).index =
      some (keyBits [6,5,7],keyBits [0,1,4,5,8,17,30,32] ||| homeBits replayData.inlineHomes) := by
    rw [site]; rfl
  have definitionEq : (replayRow number).definitions =
      keyBits [0,1,4,5,8,17,30,32] ||| homeBits replayData.inlineHomes :=
    congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans effects))
  apply facts.carry next member key needed
  rw [definitionEq,Nat.testBit_or,replay_home_bits_low _ key (by omega),Bool.or_false,keyBits_bit]
  have allowed := replay_inline_join number next bound site member key needed
  apply Bool.eq_false_iff.mpr
  intro present
  have found := List.contains_iff_mem.mp present
  simp only [List.mem_cons,List.not_mem_nil,or_false] at found allowed
  omega

theorem replay_inline_live (number next : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 3360) (member : next ∈ (replayRow number).next)
    (a : EntryInput) (base : Addr) (source target : FragmentV1Machine.State)
    (start limit finish : Nat) (scalar : ScalarLoopWitness base source finish)
    (neon : ScanWitness a base target start limit) (same : neon.result = finish)
    (incoming : ReplayLive (replayRow number).live source.machine target.machine) :
    ReplayLive (replayRow next).live (Word.execute (scalar.indices.map scalarGet) source).machine
      (Word.execute (neon.indices.map atTarget) target).machine := by
  intro key needed
  have allowed := replay_inline_join number next bound site member key needed
  simp only [List.mem_cons,List.not_mem_nil,or_false] at allowed
  by_cases physical : key < 31
  · let r : Fin 31 := ⟨key,physical⟩
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    change (Word.execute (scalar.indices.map scalarGet) source).machine.x r =
      (Word.execute (neon.indices.map atTarget) target).machine.x r
    by_cases cursor : key = 5
    · have equal : r = 5 := Fin.ext cursor
      rw [equal,scalar.cursor,neon.cursor,same]
    · have notClobbered : r.val ∉ scalarClobbers := by
        simp only [scalarClobbers,List.mem_cons,List.not_mem_nil,or_false] at allowed ⊢
        dsimp [r]
        omega
      rw [scalar.gp r notClobbered,neon.gp r (by dsimp [r]; omega) (by dsimp [r]; omega) cursor (by dsimp [r]; omega) (by dsimp [r]; omega)]
      exact replay_live_register _ source.machine target.machine incoming r
        (replay_inline_carry number next bound site member key physical needed cursor)
  · have flags : key ≠ 32 := by intro equal; subst key; simp at allowed
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,
      Nat.not_lt_zero,and_false,ite_false]

#print axioms replay_inline_live
end SDscan.Split.InlineIdent
