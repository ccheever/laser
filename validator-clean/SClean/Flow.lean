import SClean.Demand
import SClean.Interpretation

/-!
[inferred] Check the return-matched block graph against actual source control.
Every successor needs a block entry, and an internal source branch can be
crossed only when the symbolic checker proves its deletion untaken.
-- @ref LLP 0002.003#34-producers — bind local certificates to a closed executable control-flow graph.
-/
namespace SClean.Flow
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def starts (context index : Nat) : Bool :=
  BlockData.blocks.any (fun block => decide (block.context = context ∧ block.start = index))

def internal (index : Nat) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .compareBranch .. => !Position.kept index
  | .branch .. | .branchCond .. | .testBranch .. | .branchReg .. => false
  | _ => true

def check (block : BlockData.Block) : Bool :=
  Demand.blockDemandCheck block &&
  decide (block.context < Demand.proposal.frames.size) &&
  decide ((Demand.frame block.context).entry ≤ block.start) &&
  decide (block.start < block.stop) &&
  decide (block.stop ≤ (Demand.frame block.context).stop) &&
  block.live.all Interpretation.valid && block.out.all Interpretation.valid &&
  (Array.range block.source.size).all (fun offset =>
    if offset+1 < block.source.size then internal (block.start+offset) (block.source[offset]?.getD (.branch false 0)) else true) &&
  (Demand.rowAt block.context (block.stop-1)).successors.all (fun (context,index) => starts context index)

def initial : Bool := starts 0 0 && decide ((Demand.rowAt 0 0).live = (BlockData.blocks[0]?.getD default).live)

#eval show IO Unit from do
  let failed := (Array.range BlockData.blocks.size).filter (fun i => !check BlockData.blocks[i]!)
  IO.println s!"Block flow: {BlockData.blocks.size}; failed {failed.toList}; initial {initial}"
  IO.FS.writeFile "raw/clean/flow-result.json" (Lean.Json.mkObj [("blocks",Lean.toJson BlockData.blocks.size),("failed",Lean.toJson failed.toList),("initial",Lean.toJson initial)]).pretty

end SClean.Flow
