import SDscan.Split.InlineIdent.Replay.ControlValues

/-! [inferred] A root return carries all observation and ABI register demands.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — the final demand comes from the checked exit row, not a separate fuel or final state.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_exit_carry (number : Nat) (bound : number < 4669) (empty : (replayRow number).next = [])
    (key : Nat) (needed : replayExit.testBit key = true) (unwritten : (replayRow number).definitions.testBit key = false) :
    (replayRow number).live.testBit key = true := by
  have checked := replay_checked number bound
  simp only [replayCheck,Bool.and_eq_true] at checked
  have exitCheck := checked.1.2
  simp only [empty,List.isEmpty_nil,ite_true] at exitCheck
  exact carryBits_sound _ _ _ key exitCheck needed unwritten

theorem replay_return_exit_live (number : Nat) (bound : number < 4669) (facts : ReplayFacts number)
    (empty : (replayRow number).next = []) (helper : (replayRow number).index ≠ 1832)
    (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .branchReg 30 true)
    (source target : Arm64.State) (incoming : ReplayLive (replayRow number).live source target) :
    ReplayLive replayExit (Arm64.exec (.branchReg 30 true) source) (Arm64.exec (.branchReg 30 true) target) := by
  have computed := replay_hardware_effects _ (.branchReg 30 true) [30] [] helper inlineSite actual rfl
  have definitions : (replayRow number).definitions = 0 := congrArg Prod.snd (Option.some.inj (facts.effects.symm.trans computed))
  intro key needed
  have unwritten : (replayRow number).definitions.testBit key = false := by rw [definitions,Nat.zero_testBit]
  rw [SShape.Split.Values.control_view _ rfl source key,SShape.Split.Values.control_view _ rfl target key]
  exact incoming key (replay_exit_carry number bound empty key needed unwritten)

#print axioms replay_return_exit_live
end SDscan.Split.InlineIdent
