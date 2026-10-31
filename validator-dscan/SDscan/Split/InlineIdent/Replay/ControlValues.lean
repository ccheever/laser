import SDscan.Split.InlineIdent.Replay.FreeStep
import SShape.Split.Values.ControlValues

/-! [inferred] Non-link branches preserve all hardware values; BL writes the common return PC.
-- @ref LLP 0002.003#34-producers — distinguish the actual LR write from abstract call clobbers.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_control_definitions (instruction : Instr) (eligible : SClean.RegisterControl.supported instruction = true)
    (uses definitions : List Nat) (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions)) : definitions = [] := by
  cases instruction <;> simp only [SClean.RegisterControl.supported] at eligible <;> try contradiction
  case branch link offset =>
    cases link <;> simp only at eligible <;> try contradiction
    exact (congrArg Prod.snd (Option.some.inj raw)).symm
  all_goals exact (congrArg Prod.snd (Option.some.inj raw)).symm

theorem replay_control_live (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (instruction : Instr) (uses definitions : List Nat)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = instruction)
    (raw : SShape.Split.Values.hardwareEffects instruction = some (uses,definitions))
    (form : originHardwareForm instruction = true) (eligible : SClean.RegisterControl.supported instruction = true)
    (source target : Arm64.State) (live : ReplayLive (replayRow number).live source target) :
    ReplayLive (replayRow next).live (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  apply replay_hardware_live number next facts edge instruction uses definitions helper inlineSite actual raw form source target live
  intro key member
  rw [replay_control_definitions instruction eligible uses definitions raw] at member
  contradiction

theorem replay_link_live (number next : Nat) (facts : ReplayFacts number)
    (edge : next ∈ (replayRow number).next) (offset : Addr)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .branch true offset)
    (source target : Arm64.State) (live : ReplayLive (replayRow number).live source target)
    (pc : source.pc = target.pc) :
    ReplayLive (replayRow next).live (Arm64.exec (.branch true offset) source) (Arm64.exec (.branch true offset) target) := by
  apply replay_hardware_live number next facts edge (.branch true offset) [] [30] helper inlineSite actual rfl rfl source target live
  intro key member
  have same : key = 30 := List.mem_singleton.mp member
  subst key
  simp [SShape.Split.Values.view,SPromote.WordView.view,Arm64.exec,Arm64.State.writeX,pc,
    show (30 : Reg).toNat = 30 from rfl,show (30 : Fin 31).val = 30 from rfl]

#print axioms replay_control_live
#print axioms replay_link_live
end SDscan.Split.InlineIdent
