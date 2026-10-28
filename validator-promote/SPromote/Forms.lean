import SPromote.SourceLookup
import SPromote.PureSound

/-!
[inferred] The execution dispatcher accepts only scalar forms already emitted
in the source image. Branch displacement alignment is checked on actual typed
instructions, not on assembly text.
-- @ref LLP 0002.003#118-s4-the-route — validate the finite machine-form and branch-alignment boundary.
-/
namespace SPromote.Forms
open Validator Showcase.FragmentV1 Lower.FragmentV1

def check : Arm64.Instr → Bool
  | .branch _ offset | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset =>
    decide (offset.toNat%4 = 0)
  | .branchReg register returned => decide (register.toNat = 30) && returned
  | .memory _ size rt rn (.offset _) => decide (size ≠ .q) && decide (rt.toNat < 31) && decide (rn.toNat < 31) &&
    (decide (rn.toNat = 6) || decide (rt.toNat ≠ 30))
  | .adr false rd _ => decide (rd.toNat < 31)
  | instruction => PureSound.supported instruction

def blockCheck (index : Nat) : Bool := match Static.blocks[index]? with
  | some block => block.code.all check
  | none => false

end SPromote.Forms
