import STune.Certificate

/-!
[inferred] Check the extra interprocedural entry equalities explicitly. BL's
summary effect is not its actual machine transition.
-- @ref LLP 0002.003#34-producers — certify real call edges and continuation demands locally.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def starts (index : Nat) : Bool := proposal.blocks.any (fun block => block.start == index)

def destination (index : Nat) (offset : Addr) : Nat := (BitVec.ofNat 64 (4*index)+offset).toNat/4

end STune.Split.Control
