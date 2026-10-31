import SDscan.Split.HelperIdent.FrameScope
import SClean.Split.Memory.Cleanup.Path

/-! [inferred] Additional finite constructor checks for source access origins.
The checks say nothing about dynamic addresses; the cursor supplies those.
-- @ref LLP 0002.003#34-producers — retain source memory operations under scalar cleanup.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def sameMemoryShape (source target : Instr) : Bool :=
  match target with
  | .memory _ _ _ rn (.offset _) => rn == 6 || decide (source = target)
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

def cleanCheck (chunk : Nat) : Bool := (List.range (min 64 (8985-64*chunk))).all fun offset =>
  let index := 64*chunk+offset
  !SClean.Position.kept index || sameMemoryShape (SClean.Position.source index)
    (SClean.Position.target (SClean.Position.point index))

#eval IO.println s!"Cleanup frame-scope shape failures: {((List.range 141).filter (fun chunk => !cleanCheck chunk))}"

end SDscan.Split.HelperIdent.FrameScope
