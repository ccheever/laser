import SDscan.Split.Quote.FramePointer.Trace

/-! [inferred] A numeric certificate for the root's actual trailing-space
trimmer. The certificate retains the guards preventing decrement wraparound.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the trimmed end from the supplied bounded end.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def lower (i : Nat) : Nat :=
  if 1071 ≤ i ∧ i ≤ 1096 then 1 else
  if (1106 ≤ i ∧ i ≤ 1113) ∨ (1115 ≤ i ∧ i ≤ 1123) ∨ (1125 ≤ i ∧ i ≤ 1126) then 2 else
  if 1136 ≤ i ∧ i ≤ 1241 then 3 else 0

def alias3 (i : Nat) : Bool := i ∈ [1096,1100,1101,1102,1103,1104,1105,1126,1130,1131,1132,1133,1134,1135,1241]

def Facts (start limit : Nat) (i : Nat) (s : Arm64.State) : Prop :=
  (s.x 9).toNat = start ∧ (s.x 11).toNat ≤ limit ∧ lower i ≤ (s.x 11).toNat ∧
  (alias3 i = true → s.x 3 = s.x 11) ∧
  (i = 1101 ∨ i = 1131 → s.x 4 = s.x 9) ∧
  (i = 1102 → s.x 0 = s.x 9+2) ∧
  (i = 1132 → s.x 0 = s.x 9+3) ∧
  (i = 1103 → s.x 4 = s.x 9+2) ∧
  (i = 1133 ∨ i = 1134 → s.x 4 = s.x 9+3) ∧
  (i = 1070 → s.flags = quoteFlags (s.x 11) (s.x 9)) ∧
  (i = 1104 ∨ i = 1105 → s.flags = quoteFlags (s.x 11) (s.x 9+2)) ∧
  (i = 1135 → s.flags = quoteFlags (s.x 11) (s.x 9+3)) ∧
  (i = 1105 → s.x 4 = if Arm64.condition s.flags 3 then 0 else 1) ∧
  (i = 1114 ∨ i = 1124 → s.x 4 = 0 ∨ 2 ≤ (s.x 11).toNat)

def nextIndex (i : Nat) (s : Arm64.State) : Nat := match Dead.code i with
  | .branch _ off => (BitVec.ofNat 64 (4*i)+off).toNat/4
  | .branchCond cond off => if Arm64.condition s.flags cond then (BitVec.ofNat 64 (4*i)+off).toNat/4 else i+1
  | .compareBranch width nz r off => if (s.read width r != 0) == nz then (BitVec.ofNat 64 (4*i)+off).toNat/4 else i+1
  | .testBranch nz r bit off => if (s.readX r).getLsbD bit == nz then (BitVec.ofNat 64 (4*i)+off).toNat/4 else i+1
  | _ => i+1

end SDscan.Split.Quote.Trim
