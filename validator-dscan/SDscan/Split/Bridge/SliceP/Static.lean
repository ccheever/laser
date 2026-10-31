import SDscan.Split.Bridge.Statements

/-! [observed] This finite check covers only constructor and frame-offset
shapes. Dynamic read provenance and store scope come from the existing monitors.
-- @ref LLP 0002.003#34-producers — use the frozen image for static operand facts.
-/
namespace SDscan.Split.Bridge.SliceP
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def frameForm : Instr → Bool
  | .memory _ size _ rn mode => if rn == 6 then
      match mode with
      | .offset offset => decide (offset.toNat+size.bytes ≤ 25904)
      | _ => false
    else true
  | .pair .. | .literal .. => false
  | _ => true

theorem frame_forms : SShape.shapedImage.intentions.all frameForm = true := by
  decide +kernel

theorem direct_frame_form (load : Bool) (size : Size) (rt : Reg) (mode : Address)
    (checked : frameForm (.memory load size rt 6 mode) = true) :
    ∃ offset, mode = .offset offset ∧ offset.toNat+size.bytes ≤ 25904 := by
  cases mode <;> simp_all [frameForm]

#print axioms frame_forms
end SDscan.Split.Bridge.SliceP
