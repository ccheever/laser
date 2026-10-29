import SClean.Split.Safety.TwinLiveSound
import SClean.RegisterControl

/-!
[inferred] The checked relocation form has four semantic cases.
-- @ref LLP 0002.003#34-producers — expose exhaustive local source execution cases.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency true

inductive TwinKind (instruction : Arm64.Instr) : Prop
  | call (offset : Addr) (actual : instruction = .branch true offset)
  | control (eligible : RegisterControl.supported instruction = true)
  | memory (load : Bool) (size : Arm64.Size) (rt rn : Arm64.Reg) (offset : Addr)
      (actual : instruction = .memory load size rt rn (.offset offset))
  | pure (eligible : SPromote.PureSound.supported instruction = true)
      (effects : SPromote.Static.Effects) (found : SPromote.Static.effects instruction = some effects)

theorem twin_kind (index : Nat) (instruction : Arm64.Instr)
    (form : twinInstructionForm index instruction = true) : TwinKind instruction := by
  cases instruction with
  | branch link offset =>
    cases link with
    | false => exact .control rfl
    | true => exact .call offset rfl
  | branchCond condition offset => exact .control rfl
  | compareBranch width nonzero register offset => exact .control rfl
  | testBranch nonzero register bit offset => exact .control rfl
  | branchReg register returned => exact .control rfl
  | memory load size rt rn mode =>
    cases mode with
    | offset offset => exact .memory load size rt rn offset rfl
    | _ => simp only [twinInstructionForm,SPromote.PureSound.supported,Bool.false_and] at form; contradiction
  | _ =>
    all_goals
      simp only [twinInstructionForm,Bool.and_eq_true] at form
      obtain ⟨eligible,effectsForm⟩ := form
      split at effectsForm
      · contradiction
      · rename_i effects found
        exact .pure eligible effects found

end SClean.Split.Safety
