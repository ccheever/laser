import SClean.TargetDemand

/-!
[inferred] A shared fresh name for an unknown word load needs real equality
of any address-taken private word it may read. Check that additional fact at
the exact finite-table prefix, independently of output name equality. The
generic semantic consumer and total kernel certificate are separate modules.
-- @ref LLP 0002.003#34-producers — validate the private-read equality premise hidden by a shared fresh load name.
-/
namespace SClean.BorrowedReadCheck
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def candidate (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .memory true .x _ rn (.offset _) => rn != 6
  | _ => false

def row (source : Arm64.Instr) (target : Option Arm64.Instr) (liveOut : List Nat) (values : Symbolic.Pair) : Bool :=
  match source,target with
  | .memory true .x rt rn (.offset _),some _ =>
    if rn != 6 && liveOut.contains rt.toNat then
      Demand.proposal.taken.all (fun offset => Symbolic.same (values.source (100000+offset)) (values.target (100000+offset)))
    else true
  | _,_ => true

def execute (block : BlockData.Block) (demand : Array TargetDemand.Row) : Option Tables.State :=
  block.source.zipIdx.foldlM (fun state (instruction,offset) => do
    let values := Tables.interpret state
    let next := block.target[offset]?.getD none
    if row instruction next (demand[offset]?.getD default).out values then
      let result ← Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction next values
      return Tables.reify (Tables.keys block) result
    else none) (Tables.reify (Tables.keys block) (Symbolic.initial block.live))

def check (index : Nat) : Bool :=
  match BlockData.blocks[index]?,TargetDemand.proposal[index]? with
  | some block,some demand =>
    if block.source.any candidate then (execute block demand).isSome else true
  | _,_ => false

def chunk (index : Nat) : Bool :=
  (Array.range (min 16 (901-16*index))).all (fun offset => check (16*index+offset))

#eval show IO Unit from do
  let failed := (Array.range BlockData.blocks.size).filter (fun index => !check index)
  IO.println s!"Borrowed read equality: {BlockData.blocks.size} blocks; failures {failed.toList}"
  IO.FS.writeFile "raw/clean/borrowed-read-result.json" (Lean.Json.mkObj [("blocks",Lean.toJson BlockData.blocks.size),("failed",Lean.toJson failed.toList)]).pretty
end SClean.BorrowedReadCheck
