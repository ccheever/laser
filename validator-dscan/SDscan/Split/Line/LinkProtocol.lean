import SDscan.Split.Line.LinkData

-- @ref LLP 0002.003#34-producers — recover exact LR slot and call forms from the source protocol check.
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def isLinkSpill : Instr → Bool
  | .memory false .x 30 6 (.offset _) => true
  | _ => false

inductive LinkForm : Instr → Prop
  | call (off : Addr) : LinkForm (.branch true off)
  | slot (load : Bool) (slot : Fin 3238) (member : 8*slot.val ∈ SPromote.Context.links) :
      LinkForm (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))
  | frame (instruction : Instr) (absent : 30 ∉ (effects instruction).2)
      (ordinary : isLinkSpill instruction = false) : LinkForm instruction

theorem link_form (instruction : Instr) (checked : linkClass instruction = true) : LinkForm instruction := by
  unfold linkClass at checked
  split at checked
  case h_1 =>
    rename_i load off
    have facts := of_decide_eq_true checked
    let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
    have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
    have encoded : BitVec.ofNat 64 (8*slot.val) = off := by
      rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [←encoded]
    exact .slot load slot (by rw [numeric]; exact facts.2.2)
  case h_2 =>
    rename_i off
    exact .call off
  case h_3 =>
    rename_i noMemory noCall
    refine .frame instruction (of_decide_eq_true checked) ?_
    unfold isLinkSpill
    split
    · rename_i off
      exact False.elim (noMemory false off rfl)
    · rfl

#print axioms link_form
end SDscan.Split.Line
