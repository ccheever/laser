import SDscan.Split.InlineIdent.Replay.FreshHomes
import SDscan.Split.InlineIdent.Replay.PC
import SDscan.Split.InlineIdent.Replay.MemoryFrame

/-! [inferred] Every demanded private home is carried through a non-storing ordinary instruction.
-- @ref LLP 0002.003#34-producers — physical definition bits cannot silently kill initialized home demands.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_hardware_definitions_small (instruction : Instr) (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions)) :
    ∀ key ∈ definitions, key < 34 := by
  by_cases call : scalarIsCall instruction = true
  · cases instruction <;> simp only [scalarIsCall] at call <;> try contradiction
    rename_i link offset
    cases link <;> simp only at call <;> try contradiction
    have equal : [30] = definitions := congrArg Prod.snd (Option.some.inj raw)
    rw [←equal]
    intro key member
    have same := List.mem_singleton.mp member
    omega
  · have notcall : scalarIsCall instruction = false := by simpa using call
    rw [replay_notcall_hardware instruction notcall,STune.Checker.effects] at raw
    cases found : SPromote.Static.effects instruction with
    | none => simp [found] at raw
    | some summary =>
      have shape : some (summary.uses.filter (· < 34),summary.definitions.filter (· < 34)) = some (uses,definitions) := by
        simpa only [found,Bind.bind,Option.bind_some,Pure.pure] using raw
      have equal : summary.definitions.filter (· < 34) = definitions := congrArg Prod.snd (Option.some.inj shape)
      rw [←equal]
      intro key member
      exact of_decide_eq_true (List.mem_filter.mp member).2

theorem replay_nonstoring_home_carry (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (instruction : Instr) (uses definitions : List Nat)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (nonstoring : SShape.Split.Control.nonStoring instruction = true) :
    ∀ offset ∈ replayData.homes, ReplayHomeLive (replayRow next).live offset → ReplayHomeLive (replayRow number).live offset := by
  intro offset member needed
  let key := 64+replayData.homes.findIdx (· == offset)
  have absent : key ∉ definitions := by
    intro written
    have small := replay_hardware_definitions_small instruction uses definitions raw key written
    dsimp only [key] at small
    omega
  have computed := replay_hardware_effects _ instruction uses definitions helper inlineSite actual raw
  have definitionEq : (replayRow number).definitions = keyBits definitions ||| (replayMemoryExtra instruction).2 :=
    congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans computed))
  have noGP : (keyBits definitions).testBit key = false := by
    rw [keyBits_bit]
    apply Bool.eq_false_iff.mpr
    intro yes
    exact absent (List.contains_iff_mem.mp yes)
  have noStore : (replayMemoryExtra instruction).2.testBit key = false := by
    apply Bool.eq_false_iff.mpr
    intro written
    obtain ⟨rt,off,actualStore,_⟩ := replay_extra_store_home instruction offset member written
    rw [actualStore] at nonstoring
    contradiction
  apply facts.carry next edge key needed
  rw [definitionEq,Nat.testBit_or,noGP,noStore]
  rfl

#print axioms replay_nonstoring_home_carry
end SDscan.Split.InlineIdent
