import SClean.Split.Safety.CleanupTable

/-!
[inferred] The pool-shaped symbolic read is the guarded source site 4996.
This certificate identifies the site; its numerical bound is supplied by the
independent actual-source guard proof, never by this Boolean check.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bind the symbolic pool case to the actual guarded instruction.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def poolCandidate : Arm64.Instr → Bool
  | .memory true .b _ base (.offset offset) => decide (base ≠ 6 ∧ offset = 0)
  | _ => false

def poolPolicy (index : Nat) (instruction : Arm64.Instr) (values : Symbolic.Pair) : Bool :=
  match instruction with
  | .memory true .b _ base (.offset offset) =>
    if base ≠ 6 ∧ offset = 0 then
      if index = 4996 then Symbolic.poolAddress (values.source base.toNat) (values.target base.toNat)
      else !Symbolic.poolAddress (values.source base.toNat) (values.target base.toNat)
    else true
  | _ => true

def policyAdvance (block : BlockData.Block) (before : Tables.State) (item : TableFold.Row) : Option Tables.State :=
  if poolPolicy (block.start+item.2) item.1 (Tables.interpret before) then TableFold.rowStep block before item else none

def poolPolicyCheck (index : Nat) : Bool :=
  match BlockData.blocks[index]? with
  | none => false
  | some block =>
    if block.source.any poolCandidate then
      ((tableRows block).foldlM (policyAdvance block) (tableInitial block)).isSome
    else true

def poolPolicyChunk (chunk : Nat) : Bool :=
  (Array.range (min 16 (901-16*chunk))).all (fun offset => poolPolicyCheck (16*chunk+offset))

#eval (Array.range 901).filter (fun index =>
  ((BlockData.blocks[index]?.getD default).source.any poolCandidate))

end SClean.Split.Safety
