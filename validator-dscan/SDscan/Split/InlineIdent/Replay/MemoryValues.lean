import SDscan.Split.InlineIdent.Replay.MemoryDefinitions

/-! [inferred] The ordinary scalar memory step carries the checked physical live demands.
-- @ref LLP 0002.003#34-producers — separate actual loaded bytes from dead physical outputs and private home bits.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_memory_live (number next : Nat) (facts : ReplayFacts number)
    (member : next ∈ (replayRow number).next) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (mode : Address)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory load size (Recipe.reg rt) (Recipe.reg rn) mode)
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) = some (uses,definitions))
    (plain : STune.Split.Control.plainMode mode) (scalar : size ≠ .q)
    (source target : FragmentV1Machine.State) (equal : ReplayLive (replayRow number).live source.machine target.machine)
    (loaded : load = true → source.machine.mem.readLE (Arm64.address source.machine (Recipe.reg rn) mode).1 size.bytes =
      target.machine.mem.readLE (Arm64.address target.machine (Recipe.reg rn) mode).1 size.bytes) :
    ReplayLive (replayRow next).live
      (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source).machine
      (Word.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) target).machine := by
  have saved (key : Nat) (small : key < 64) (needed : (replayRow next).live.testBit key = true)
      (absent : key ∉ definitions) : (replayRow number).live.testBit key = true :=
    facts.carry next member key needed (replay_hardware_unwritten number facts _ uses definitions helper inlineSite actual raw key small absent)
  have notOutput (key : Nat) (different : key ≠ rt.val) : key ∉ definitions := by
    intro present
    exact different (replay_memory_definitions load size rt rn mode uses definitions raw key present).2
  intro key needed
  by_cases physical : key < 31
  · let r : Fin 31 := ⟨key,physical⟩
    simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
    change (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).x r =
      (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).x r
    cases load with
    | true =>
      rw [SShape.Split.Control.load_register source.machine size rt rn mode plain scalar r,
        SShape.Split.Control.load_register target.machine size rt rn mode plain scalar r]
      by_cases written : key = rt.val
      · rw [if_pos written,if_pos written,loaded rfl]
      · rw [if_neg written,if_neg written]
        exact replay_live_register _ source.machine target.machine equal r (saved key (by omega) needed (notOutput key written))
    | false =>
      rw [SShape.Split.Control.store_register source.machine size rt rn mode plain scalar r,
        SShape.Split.Control.store_register target.machine size rt rn mode plain scalar r]
      have absent : key ∉ definitions := by
        intro present
        have impossible := (replay_memory_definitions false size rt rn mode uses definitions raw key present).1
        contradiction
      exact replay_live_register _ source.machine target.machine equal r (saved key (by omega) needed absent)
  · by_cases flags : key = 32
    · subst key
      have different : 32 ≠ rt.val := by have := rt.isLt; omega
      have incoming := replay_live_flags _ source.machine target.machine equal (saved 32 (by decide) needed (notOutput 32 different))
      simp only [SShape.Split.Values.view,SPromote.WordView.view,show ¬32 < 31 from by decide,↓reduceDIte,ite_true]
      change SPromote.WordView.flagsWord (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) source.machine).flags =
        SPromote.WordView.flagsWord (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) mode) target.machine).flags
      rw [SShape.Split.Control.memory_flags source.machine load size rt rn mode plain,
        SShape.Split.Control.memory_flags target.machine load size rt rn mode plain,incoming]
    · simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,
        Nat.not_lt_zero,and_false,ite_false]

#print axioms replay_memory_live
end SDscan.Split.InlineIdent
