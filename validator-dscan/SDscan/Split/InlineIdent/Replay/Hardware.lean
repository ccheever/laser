import SDscan.Split.InlineIdent.Replay.Join

/-! [inferred] Read demands and carried physical values follow from checked actual hardware effects.
-- @ref LLP 0002.003#34-producers — private home bits cannot stand in for physical register definitions.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def replayMemoryExtra (instruction : Instr) : Nat × Nat := match instruction with
  | .memory load .x _ 6 (.offset off) =>
      if replayData.homes.contains off.toNat then
        if load then (homeBits [off.toNat],0) else (0,homeBits [off.toNat])
      else (0,0)
  | _ => (0,0)

theorem replay_extra_low (instruction : Instr) (key : Nat) (small : key < 64) :
    (replayMemoryExtra instruction).1.testBit key = false ∧ (replayMemoryExtra instruction).2.testBit key = false := by
  unfold replayMemoryExtra
  split
  · split
    · split <;> simp only [Prod.fst,Prod.snd,replay_home_bits_low _ key small,Nat.zero_testBit,and_self]
    · simp only [Prod.fst,Prod.snd,Nat.zero_testBit,and_self]
  · simp only [Prod.fst,Prod.snd,Nat.zero_testBit,and_self]

theorem replay_hardware_effects (index : Nat) (instruction : Instr) (uses definitions : List Nat)
    (helper : index ≠ 1832) (inlineSite : index ≠ 3360) (actual : sourceInstruction index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions)) :
    replayEffects index = some (keyBits uses ||| (replayMemoryExtra instruction).1,
      keyBits definitions ||| (replayMemoryExtra instruction).2) := by
  simp only [replayEffects,if_neg helper,if_neg inlineSite,actual,raw,Bind.bind,Option.bind_some,
    Pure.pure,replayMemoryExtra]
  rfl

theorem replay_hardware_input (number : Nat) (facts : ReplayFacts number) (instruction : Instr)
    (uses definitions : List Nat) (helper : (replayRow number).index ≠ 1832)
    (inlineSite : (replayRow number).index ≠ 3360) (actual : sourceInstruction (replayRow number).index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (key : Nat) (member : key ∈ uses) : (replayRow number).live.testBit key = true := by
  have computed := replay_hardware_effects _ instruction uses definitions helper inlineSite actual raw
  have useEq : (replayRow number).uses = keyBits uses ||| (replayMemoryExtra instruction).1 :=
    congrArg Prod.fst (Option.some.inj (facts.effects.symm.trans computed))
  apply facts.input key
  rw [useEq,Nat.testBit_or,keyBits_bit,List.contains_iff_mem.mpr member,Bool.true_or]

theorem replay_hardware_unwritten (number : Nat) (facts : ReplayFacts number) (instruction : Instr)
    (uses definitions : List Nat) (helper : (replayRow number).index ≠ 1832)
    (inlineSite : (replayRow number).index ≠ 3360) (actual : sourceInstruction (replayRow number).index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (key : Nat) (small : key < 64) (absent : key ∉ definitions) :
    (replayRow number).definitions.testBit key = false := by
  have computed := replay_hardware_effects _ instruction uses definitions helper inlineSite actual raw
  have defEq : (replayRow number).definitions = keyBits definitions ||| (replayMemoryExtra instruction).2 :=
    congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans computed))
  rw [defEq,Nat.testBit_or,(replay_extra_low instruction key small).2,Bool.or_false,keyBits_bit]
  apply Bool.eq_false_iff.mpr
  intro present
  exact absent (List.contains_iff_mem.mp present)

#print axioms replay_hardware_input
#print axioms replay_hardware_unwritten
end SDscan.Split.InlineIdent
