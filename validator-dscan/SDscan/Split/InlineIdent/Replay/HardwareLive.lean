import SDscan.Split.InlineIdent.Replay.Hardware
import SDscan.Split.InlineIdent.Origins.Hardware

/-! [inferred] Unchanged hardware steps preserve demanded values once their actual defined outputs agree.
-- @ref LLP 0002.003#34-producers — use the ISA frame theorem for every unwritten physical demand.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_hardware_live (number next : Nat) (facts : ReplayFacts number)
    (member : next ∈ (replayRow number).next) (instruction : Instr) (uses definitions : List Nat)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (form : originHardwareForm instruction = true) (source target : Arm64.State)
    (incoming : ReplayLive (replayRow number).live source target)
    (outputs : ∀ key ∈ definitions, SShape.Split.Values.view (Arm64.exec instruction source) key =
      SShape.Split.Values.view (Arm64.exec instruction target) key) :
    ReplayLive (replayRow next).live (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  intro key needed
  by_cases written : key ∈ definitions
  · exact outputs key written
  · by_cases physical : key < 31
    · let r : Fin 31 := ⟨key,physical⟩
      have carried := facts.carry next member key needed
        (replay_hardware_unwritten number facts instruction uses definitions helper inlineSite actual raw key (by omega) written)
      have absent : r.val ∉ ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2 := by
        simpa only [raw,Option.getD_some] using written
      simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,↓reduceDIte]
      rw [origin_hardware_register_frame instruction form source r absent,origin_hardware_register_frame instruction form target r absent]
      exact replay_live_register _ source target incoming r carried
    · by_cases flags : key = 32
      · subst key
        have carried := facts.carry next member 32 needed
          (replay_hardware_unwritten number facts instruction uses definitions helper inlineSite actual raw 32 (by decide) written)
        have absent : 32 ∉ ((SShape.Split.Values.hardwareEffects instruction).getD ([],[])).2 := by simpa only [raw,Option.getD_some] using written
        have same := replay_live_flags _ source target incoming carried
        simp only [SShape.Split.Values.view,SPromote.WordView.view,show ¬32 < 31 from by decide,↓reduceDIte,ite_true]
        rw [origin_hardware_flags_frame instruction form source absent,origin_hardware_flags_frame instruction form target absent,same]
      · simp only [SShape.Split.Values.view,SPromote.WordView.view,physical,flags,↓reduceDIte,
          Nat.not_lt_zero,and_false,ite_false]

#print axioms replay_hardware_live
end SDscan.Split.InlineIdent
