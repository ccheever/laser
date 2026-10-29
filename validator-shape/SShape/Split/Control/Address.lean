import SShape.Split.Control.OrdinaryFacts

/-! [inferred] Effective-address equality depends only on the actual address
registers and the common stack. LR payloads never enter ordinary addresses.
-- @ref LLP 0002.003#34-producers — interpret offset and indexed addresses from live inputs.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def addressUses (rn : Reg) (mode : Address) : List Nat := SPromote.Static.register rn ++ SPromote.Static.addressInputs mode

 theorem address_agree (inputs : List Nat) (source target : Arm64.State) (same : Agree inputs source target)
    (stack : source.sp = target.sp) (rn : Reg) (mode : Address) (plain : STune.Split.Control.plainMode mode)
    (needed : ∀ q ∈ addressUses rn mode, q ∈ inputs) :
    (Arm64.address source rn mode).1 = (Arm64.address target rn mode).1 := by
  have base : source.readX rn true = target.readX rn true := by
    have word := SPromote.PureSound.read_width inputs source target same stack .x64 rn true
      (fun q member => needed q (List.mem_append_left _ member))
    simpa only [Arm64.State.read,Arm64.Width.bits,BitVec.setWidth_eq] using word
  cases mode with
  | offset off => simp only [Arm64.address,base]
  | reg rm extend amount =>
    have index := SPromote.PureSound.read_input inputs source target same rm
      (fun q member => needed q (List.mem_append_right _ member))
    simp only [Arm64.address,base,index]
  | pre off | post off => contradiction

 theorem register_key (rn : Reg) (ordinary : rn.toNat ≠ 30) (q : Nat) (used : q ∈ SPromote.Static.register rn) : q < 30 := by
  unfold SPromote.Static.register at used
  split at used
  · rename_i bound
    have equal := List.mem_singleton.mp used
    omega
  · contradiction

 theorem address_keys (rn : Reg) (mode : Address) (ordinary : STune.Split.Control.addressData rn mode)
    (q : Nat) (used : q ∈ addressUses rn mode) : q < 30 := by
  rcases List.mem_append.mp used with base | index
  · exact register_key rn ordinary.1 q base
  · cases mode with
    | reg rm extend amount => exact register_key rm ordinary.2 q index
    | offset off | pre off | post off => cases index

 theorem memory_effect_address (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (summary : SPromote.Static.Effects) (effect : SPromote.Static.effects (.memory load size rt rn mode) = some summary)
    (q : Nat) (member : q ∈ addressUses rn mode) : q ∈ summary.uses := by
  unfold SPromote.Static.effects at effect
  dsimp only at effect
  have equal := Option.some.inj effect
  rw [←equal]
  simp only [SPromote.SummarySound.mem_normalize_uses,List.mem_append]
  exact Or.inl (Or.inl (List.mem_append.mp member))

end SShape.Split.Control
