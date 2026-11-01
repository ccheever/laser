import Layout.Dscan.Slices
import Layout.Dscan.SlicePR.ReturnGuard
import SDscan.Split.Line.WordGet

/-! [inferred] Small chunk checks of the exact final image, including opaque holes.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — kernel-check word facts without reducing the whole image at once.
-/
namespace Layout.Dscan.SlicePR.Static
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Line
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000

def shapeCheck (index : Nat) : Instr → Bool
  | .adr page rd off => decide (index = 2337 ∧ page = false ∧ rd = 1 ∧ off = 14760)
  | .literal .. => false
  | .memory true _ rt rn mode => decide (rt.toNat = 30 → directFrame (.memory true .x rt rn mode) = true)
  | _ => true

def edgeCheck (index next : Nat) : Bool := decide
  (next ≤ 4423 ∧ (next = 2336 → index = 2335) ∧
    (next = 2337 → index = 2336) ∧ (next = 2338 → index = 2337))

def wordCheck (index : Nat) (raw : BitVec 32) : Bool :=
  match decode raw with
  | none => true
  | some i => shapeCheck index i && decide (index = 2338 → i = poolInstruction) &&
      branchGrid index i && (successors demandData.calls index i).all (edgeCheck index)

def chunkCheck (chunk : Nat) : Bool := (List.range 64).all fun offset =>
  if 64*chunk+offset < 4423 then wordCheck (64*chunk+offset) (WordTransport.wordAt 4 (64*chunk+offset)) else true

end Layout.Dscan.SlicePR.Static
