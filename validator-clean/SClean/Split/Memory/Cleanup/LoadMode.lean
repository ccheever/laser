import SClean.TargetDemand

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] The finite check distinguishes the sole relocated pool read from
common-address unknown reads. It asserts symbolic address shape only; actual
read equality is supplied by source provenance and the machine invariant.
-- @ref LLP 0002.003#34-producers — identify each retained load mode at its checked table prefix.
-/
namespace SClean.Split.Memory.Cleanup.LoadMode
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def candidate (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .memory true _ _ rn (.offset _) => rn != 6
  | _ => false

def row (index : Nat) (source : Arm64.Instr) (target : Option Arm64.Instr) (_liveOut : List Nat) (values : Symbolic.Pair) : Bool :=
  match source,target with
  | .memory true size _ rn (.offset offset),some _ =>
    if rn != 6 then
      if index = 4996 then decide (size = .b ∧ offset = 0) && Symbolic.poolAddress (values.source rn.toNat) (values.target rn.toNat)
      else Symbolic.same (values.source rn.toNat) (values.target rn.toNat)
    else true
  | _,_ => true

def execute (block : BlockData.Block) (demand : Array TargetDemand.Row) : Option Tables.State :=
  block.source.zipIdx.foldlM (fun state (instruction,offset) => do
    let values := Tables.interpret state
    let next := block.target[offset]?.getD none
    if row (block.start+offset) instruction next (demand[offset]?.getD default).out values then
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

end SClean.Split.Memory.Cleanup.LoadMode
