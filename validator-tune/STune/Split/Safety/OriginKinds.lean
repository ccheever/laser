import STune.Split.Safety.Local

/-! [observed] The prior layer retains call/return and saved-link instruction
kinds. [inferred] Recheck this small projection interface locally so pointer
semantics can use the actual original tag coordinate without inversely
reasoning through the earlier layer's full symbolic dispatcher.
-- @ref LLP 0002.003#34-producers — bind retained pointer operations to original graph tags.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

namespace OriginKinds

def check (index : Nat) : Bool :=
  match Local.sourceOption index with
  | some (.branch true _) => match SClean.Position.source index with | .branch true _ => true | _ => false
  | some (.branchReg 30 true) => decide (SClean.Position.source index = .branchReg 30 true)
  | some (.memory load .x 30 6 (.offset offset)) => decide (SClean.Position.source index = .memory load .x 30 6 (.offset offset))
  | _ => true

def chunk (number : Nat) : Bool :=
  (Array.range (min 64 (8985-64*number))).all (fun offset => check (64*number+offset))

#eval show IO Unit from do
  IO.println s!"Original pointer-operation kind failures: {((Array.range 141).filter (fun number => !chunk number)).toList}"

end OriginKinds
end STune.Split.Safety
