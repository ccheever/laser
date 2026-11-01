import Layout.Dscan.Slices
import SDscan.Split.Line.GPFrame
import SDscan.Split.Line.WordGet

/-! [inferred] Check the final image through its bounded chunk getter.
The direct-access check excludes every byte of ordinary accesses from LR slots.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — connect finite operand facts to the exact placed words.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def frameSpec : FrameSpec := ⟨25904, SPromote.Context.links⟩

def directCheck : Instr → Bool
  | .memory _ size rt 6 (.offset off) =>
    decide (size = .x) &&
      if rt == 30 then decide (off.toNat ∈ SPromote.Context.links)
      else frameSpec.access off.toNat 8
  | _ => true

def noPool6 : Instr → Bool
  | .adr _ rd _ | .addSub _ _ _ rd _ _ => decide (rd ≠ 6)
  | _ => true

def instructionCheck (i : Instr) : Bool :=
  (SDscan.Split.Line.gpFrameEligible i && decide (6 ∉ (SDscan.Split.Line.effects i).2)) &&
  (noPool6 i && directCheck i)

def cell (index : Nat) : Bool :=
  match decode (SDscan.WordTransport.wordAt 4 index) with
  | none => true
  | some i => instructionCheck i

def chunk (index : Nat) : Bool :=
  (List.range (min 64 (4423-64*index))).all fun j => cell (64*index+j)

theorem frameSpec_checked : frameSpec.check = true := by decide +kernel

end Layout.Dscan.SlicePF
