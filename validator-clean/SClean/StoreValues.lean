import SClean.Tables
import SClean.Links

/-!
[inferred] Validate the stronger private-memory invariant available when all
stores are retained: each non-LR direct store writes an equal data value.
Saved link words retain their separate origin interpretation. Synchronizing
non-link private words is justified only under that stronger invariant; this
checker is additional evidence, not an unconditional semantic theorem.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish raw backing-word equality from demand and initialized-byte safety.
-/
namespace SClean.StoreValues
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def privateData (q : Nat) : Bool := decide (100000 ≤ q) && !Links.proposal.links.contains (q-100000)

def synchronize (state : Symbolic.Pair) : Symbolic.Pair :=
  ⟨state.source,fun q => if privateData q then state.source q else state.target q⟩

def directCheck (instruction : Instr) (state : Symbolic.Pair) : Bool :=
  match instruction with
  | .memory false .x rt 6 (.offset _) => rt.toNat == 30 || Symbolic.same (state.source rt.toNat) (state.target rt.toNat)
  | _ => true

def initial (live : List Nat) : Symbolic.Pair := synchronize (Symbolic.initial live)

def execute (block : BlockData.Block) : Option Tables.State :=
  let keys := Tables.keys block
  block.source.zipIdx.foldlM (fun state (instruction,offset) => do
    let before := Tables.interpret state
    if directCheck instruction before then
      let after ← Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction (block.target[offset]?.getD none) before
      return Tables.reify keys (synchronize after)
    else none) (Tables.reify keys (initial block.live))

def check (block : BlockData.Block) : Bool := (execute block).isSome

#eval show IO Unit from do
  let failed := (Array.range BlockData.blocks.size).filter (fun i => !check BlockData.blocks[i]!)
  IO.println s!"Private store-value invariant: {BlockData.blocks.size} blocks; failures {failed.toList}"
  IO.FS.writeFile "raw/clean/store-value-result.json" (Lean.Json.mkObj [("blocks",Lean.toJson BlockData.blocks.size),("failed",Lean.toJson failed.toList)]).pretty
  for index in failed.take 10 do
    let block := BlockData.blocks[index]!
    IO.println s!" store failure in context {block.context}, source [{block.start},{block.stop})"

end SClean.StoreValues
