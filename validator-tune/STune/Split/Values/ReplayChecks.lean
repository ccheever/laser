import STune.Split.Values.Stability
import STune.Split.Values.Guards

/-!
[inferred] Supplement the frozen checks with actual call/return demands and
freshness at every block prefix. The predicates concern finite expression
syntax and instruction forms; their machine interpretation is separate.
-- @ref LLP 0002.003#34-producers — recheck the exact local invariant consumed by replay.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def ranPrefix (block : Block) (count : Nat) : Option Symbolic.Pair :=
  (List.range count).foldlM (fun values offset => Symbolic.step (block.start+offset) values) (initial block)

def directNext (index : Nat) (instruction : Arm64.Instr) : List Nat :=
  let destination := fun offset : Addr => (BitVec.ofNat 64 (4*index)+offset).toNat/4
  match instruction with
  | .branch _ offset => [destination offset]
  | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset => [index+1,destination offset]
  | .branchReg .. => []
  | _ => if index+1 < 6027 then [index+1] else []

def branchOffset : Arm64.Instr → Option Addr
  | .branch _ offset | .branchCond _ offset | .compareBranch _ _ _ offset | .testBranch _ _ _ offset => some offset
  | _ => none

def isConditional : Arm64.Instr → Bool
  | .branchCond .. | .compareBranch .. | .testBranch .. => true
  | _ => false

def kindShape (index : Nat) : Bool :=
  match source index with
  | .branch link _ => match selected index with
    | some (.branch other _) => decide (link = other)
    | _ => false
  | .branchCond .. | .compareBranch .. | .testBranch .. =>
    (selected index).isSome && (selected index).toList.all isConditional
  | .branchReg .. => decide (selected index = some (.branchReg 30 true))
  | _ => (selected index).toList.all Checker.internal

def relativeShape (index : Nat) : Bool :=
  match branchOffset (source index),selected index with
  | some offset,some instruction => match branchOffset instruction with
    | some proposed => decide (proposed = Certificate.displacement index offset)
    | none => false
  | some _,none => false
  | none,_ => true

def edgeEquality (index : Nat) : Bool :=
  match source index with
  | .branchReg .. => true
  | instruction => decide (nexts index = directNext index instruction)

def alignment (index : Nat) : Bool :=
  match branchOffset (source index) with
  | some offset => decide ((BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0)
  | none => true

def flowShape (index : Nat) : Bool :=
  kindShape index && relativeShape index && (nexts index).all (fun next => decide (next < 6027)) &&
    edgeEquality index && alignment index

def linkParity (old : Arm64.Instr) (next : Option Arm64.Instr) : Bool :=
  match old,next with
  | .memory _ _ rt _ _,some (.memory _ _ dst _ _) => decide ((rt = 30) = (dst = 30))
  | _,_ => true

def rowGuardSafe (index : Nat) (values : Symbolic.Pair) : Bool :=
  guardSafe (source index) values.source && (selected index).toList.all (fun instruction => guardSafe instruction values.target)

def prerequisites (block : Block) (values : Symbolic.Pair) (offset : Nat) : Bool :=
  let index := block.start+offset
  freshValues index values.source && freshValues index values.target && extraSite index &&
    rowGuardSafe index values && flowShape index && linkParity (source index) (selected index)

def checkedStep (block : Block) (values : Symbolic.Pair) (offset : Nat) : Option Symbolic.Pair :=
  if prerequisites block values offset then Symbolic.step (block.start+offset) values else none

def checkedExecute (block : Block) : Option Symbolic.Pair :=
  (List.range (block.stop-block.start)).foldlM (checkedStep block) (initial block)

def exitNeeded (block : Block) : List Nat :=
  let last := block.stop-1
  let successors := actualNext last
  33 :: (if successors.isEmpty then (if last < 1251 then Checker.exitLive.filter (· != 30) else [])
    else successors.flatMap common)

def incomingSafe (block : Block) (values : Symbolic.Pair) : Bool :=
  block.claims.all (fun claim => guardSafe (.compareBranch .x64 false (BitVec.ofNat 5 claim.1) 0) values.source)

def checkedBoundary (block : Block) (values : Symbolic.Pair) : Bool :=
  boundaryCheck block values &&
    (exitNeeded block).all (fun q => decide (values.source q = values.target q)) &&
    (actualNext (block.stop-1)).all (fun index => match proposal.blocks.find? (fun b => b.start == index) with
      | none => false
      | some next => incomingSafe next values)

def replayBlock (number : Nat) : Bool :=
  let block := proposal.blocks[number]?.getD default
  block.claims.all (fun claim => decide (claim.1 < 31 ∧ claim.1 ≠ 30 ∧ claim.2 < 14)) &&
    (common block.start).all (fun q => decide (q < 31 ∨ q = 32 ∨ q = 33)) &&
    match checkedExecute block with
    | none => false
    | some values => checkedBoundary block values

def replayChunk (number : Nat) : Bool :=
  (Array.range (min 16 (964-16*number))).all (fun offset => replayBlock (16*number+offset))

#eval show IO Unit from do
  let failures := (Array.range 964).filter (fun n => !replayBlock n)
  IO.println s!"Values checked replay: 964 blocks; failures {failures.toList}"

end STune.Split.Values
