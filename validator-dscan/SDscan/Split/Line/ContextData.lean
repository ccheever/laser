import SDscan.Split.Line.GPFrame
import SDscan.Split.Line.ControlContext
import SDscan.Split.Line.NeonContext

/-! [inferred] Every actual unchanged word has a semantic replay form.
-- @ref LLP 0002.003#34-producers — check the actual source's scalar, memory, control and NEON context.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def contextClass : Instr → Bool
  | .memory _ _ _ _ mode => plainMode mode
  | .adr .. => true
  | other => (SPromote.PureSound.supported other && (SPromote.Static.effects other).isSome) ||
      (controlOnly other || pureNeon other)

def branchGrid (index : Nat) : Instr → Bool
  | .branch _ off | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
      decide ((BitVec.ofNat 64 (4*index)+off).toNat%4 = 0)
  | _ => true

def contextCheck (index : Nat) : Bool := match codeAt index with
  | none => true
  | some instruction => (gpFrameEligible instruction && contextClass instruction) && branchGrid index instruction

def contextChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => contextCheck (64*chunk+offset)

end SDscan.Split.Line
