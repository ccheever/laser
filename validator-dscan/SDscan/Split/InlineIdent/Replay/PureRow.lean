import SDscan.Split.InlineIdent.Replay.Pure

/-! [inferred] Instantiate unchanged scalar semantic effects from a checked replay edge.
-- @ref LLP 0002.003#34-producers — use the filtered physical demands, including actual flags.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_pure_effects (index : Nat) (instruction : Instr) (summary : SPromote.Static.Effects)
    (helper : index ≠ 1832) (inlineSite : index ≠ 3360) (actual : sourceInstruction index = instruction)
    (eligible : SPromote.PureSound.supported instruction = true)
    (raw : SPromote.Static.effects instruction = some summary) :
    replayEffects index = some (keyBits (summary.uses.filter (· < 34)),keyBits (summary.definitions.filter (· < 34))) := by
  rw [replayEffects,if_neg helper,if_neg inlineSite,actual,SShape.Split.Values.pure_hardware instruction eligible]
  simp only [STune.Checker.effects,raw,Bind.bind,Option.bind_some,Pure.pure]
  cases instruction <;> first
    | simp only [Nat.or_zero]
    | simp [SPromote.PureSound.supported] at eligible

theorem replay_pure_row (number next : Nat) (facts : ReplayFacts number)
    (member : next ∈ (replayRow number).next) (instruction : Instr) (summary : SPromote.Static.Effects)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (eligible : SPromote.PureSound.supported instruction = true)
    (raw : SPromote.Static.effects instruction = some summary)
    (source target : Arm64.State) (equal : ReplayLive (replayRow number).live source target)
    (stack : source.sp = target.sp) :
    ReplayLive (replayRow next).live (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  have computed := replay_pure_effects (replayRow number).index instruction summary helper inlineSite actual eligible raw
  have effectEq : (keyBits (summary.uses.filter (· < 34)),keyBits (summary.definitions.filter (· < 34))) =
      ((replayRow number).uses,(replayRow number).definitions) := Option.some.inj (computed.symm.trans facts.effects)
  have usesEq : keyBits (summary.uses.filter (· < 34)) = (replayRow number).uses := congrArg Prod.fst effectEq
  have defsEq : keyBits (summary.definitions.filter (· < 34)) = (replayRow number).definitions := congrArg Prod.snd effectEq
  have used (key : Nat) (small : key < 34) (input : key ∈ summary.uses) :
      (replayRow number).live.testBit key = true := by
    apply facts.input key
    rw [←usesEq,keyBits_bit]
    exact List.contains_iff_mem.mpr (List.mem_filter.mpr ⟨input,decide_eq_true small⟩)
  have inputs : SPromote.PureSound.EqualInputs summary.uses source target := by
    refine ⟨?_,?_⟩
    · intro r input
      exact replay_live_register _ source target equal r (used r.val (by have := r.isLt; omega) input)
    · intro input
      exact replay_live_flags _ source target equal (used 32 (by decide) input)
  intro key needed
  by_cases written : key ∈ summary.definitions
  · exact SPromote.ScalarFrame.output_equal 0 0 instruction summary raw eligible source target inputs stack key written
  · have unwritten : (replayRow number).definitions.testBit key = false := by
      rw [←defsEq,keyBits_bit]
      have absent : ¬ key ∈ summary.definitions.filter (· < 34) := by
        intro found
        exact written (List.mem_filter.mp found).1
      apply Bool.eq_false_iff.mpr
      intro yes
      exact absent (List.contains_iff_mem.mp yes)
    have previous := facts.carry next member key needed unwritten
    rw [SShape.Split.Values.view,SPromote.ScalarFrame.view_frame 0 0 instruction summary raw eligible source key written,
      SPromote.ScalarFrame.view_frame 0 0 instruction summary raw eligible target key written]
    exact equal key previous

#print axioms replay_pure_row
end SDscan.Split.InlineIdent
