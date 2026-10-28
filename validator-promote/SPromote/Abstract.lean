import SPromote.Static
import SPromote.Defined

/-!
[inferred] Check proof-only must-defined and physical-constant facts. The
executable image is unchanged. Constant facts justify excluding only impossible
source compare-branch edges; they do not introduce a layout transformation.
-- @ref LLP 0002.003#118-s4-the-route — admit repeated function entries without requiring stale private bytes in promoted registers.
-/
namespace SPromote.Abstract
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Facts where
  reachable : Bool
  defined : Nat
  constants : List (Nat × Nat)
  deriving Repr, DecidableEq, BEq, Inhabited

structure FactBlock where
  start : Nat
  facts : Array Facts
  deriving Repr, Inhabited

deriving instance ToExpr for Facts
deriving instance ToExpr for FactBlock

private def proposed : IO Json := do
  IO.ofExcept (Json.parse (← IO.FS.readFile "raw/promote/definedness.json"))

syntax (name := factsSnapshot) "promotion_facts%" : term
open Meta Elab Term in
@[term_elab factsSnapshot] unsafe def elabFactsSnapshot : TermElab := fun _ _ => do
  let data ← proposed
  let rows ← IO.ofExcept (data.getObjValAs? (Array Json) "rows")
  let facts ← rows.mapM fun row => do
    return Facts.mk (← IO.ofExcept (row.getObjValAs? Bool "reachable"))
      (← IO.ofExcept (row.getObjValAs? Nat "defined"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "constants"))
  return toExpr ((Array.range ((facts.size+63)/64)).map fun block =>
    FactBlock.mk (64*block) (facts.extract (64*block) (64*(block+1))))

syntax (name := entriesSnapshot) "promotion_entries%" : term
open Meta Elab Term in
@[term_elab entriesSnapshot] unsafe def elabEntriesSnapshot : TermElab := fun _ _ => do
  let data ← proposed
  let entries ← IO.ofExcept (data.getObjValAs? (List Nat) "entries")
  return toExpr entries

def factBlocks : Array FactBlock := promotion_facts%
def entries : List Nat := promotion_entries%

def atIndex (index : Nat) : Facts :=
  (factBlocks[index/64]?.getD default).facts[index%64]?.getD default

def lookup (register : Nat) : List (Nat × Nat) → Option Nat
  | [] => none
  | (key,value) :: tail => if register = key then some value else lookup register tail

def constant (facts : Facts) (register : Arm64.Reg) : Option (BitVec 64) :=
  if register.toNat = 31 then some 0
  else (lookup register.toNat facts.constants).map (BitVec.ofNat 64)

def assigned (location : Nat) : Bool := decide (100000 ≤ location) && decide (plan location ≠ location)
def slotBit (location : Nat) : Nat := (location-100000)/8
def isDefined (facts : Facts) (location : Nat) : Bool := decide ((facts.defined >>> slotBit location) % 2 = 1)

def definedAfter (facts : Facts) (row : Row) : Nat :=
  row.definitions.foldl (fun mask location =>
    if assigned location then mask ||| (1 <<< slotBit location) else mask) facts.defined

def operandConstant (facts : Facts) (width : Arm64.Width) : Arm64.Operand → Option (BitVec width.bits)
  | .imm value => some (value.setWidth width.bits)
  | .shifted input .lsl 0 => (constant facts input).map (fun value => value.setWidth width.bits)
  | _ => none

def newConstant (facts : Facts) : Arm64.Instr → Option (Nat × Nat)
  | .moveWide width .movz destination immediate amount =>
    if destination.toNat < 31 then
      some (destination.toNat, ((immediate.setWidth width.bits <<< amount).setWidth 64).toNat)
    else none
  | .moveWide width .movn destination immediate amount =>
    if destination.toNat < 31 then
      some (destination.toNat, ((~~~(immediate.setWidth width.bits <<< amount)).setWidth 64).toNat)
    else none
  | .logical width .orr false destination left rhs =>
    if destination.toNat < 31 ∧ left.toNat = 31 then
      (operandConstant facts width rhs).map (fun value => (destination.toNat, (value.setWidth 64).toNat))
    else none
  | _ => none

def constantAfter (facts : Facts) (row : Row) (instruction : Arm64.Instr) (register : Nat) : Option Nat :=
  match newConstant facts instruction with
  | some (destination,value) =>
    if register = destination then some value
    else if register ∈ row.definitions then none else lookup register facts.constants
  | none => if register ∈ row.definitions then none else lookup register facts.constants

def selected (facts : Facts) (row : Row) (instruction : Arm64.Instr) : List Nat :=
  match instruction with
  | .compareBranch width nonzero register offset =>
    match constant facts register with
    | some value =>
      let taken := ((value.setWidth width.bits != 0) == nonzero)
      [if taken then (BitVec.ofNat 64 (4*row.index)+offset).toNat/4 else row.index+1]
    | none => row.successors
  | _ => row.successors

def edgeCheck (facts : Facts) (row : Row) (instruction : Arm64.Instr) (next : Nat) : Bool :=
  let after := atIndex next
  decide (next < sourceCode.size) && after.reachable &&
    decide ((after.defined &&& definedAfter facts row) = after.defined) &&
    after.constants.all (fun pair => decide (pair.1 < 31) &&
      constantAfter facts row instruction pair.1 == some pair.2)

def rowCheck (facts : Facts) (row : Row) (instruction : Arm64.Instr) : Bool :=
  if facts.reachable then
    row.uses.all (fun location => !assigned location || isDefined facts location) &&
    facts.constants.all (fun pair => decide (pair.1 < 31) && decide (pair.2 < 2^64)) &&
    (selected facts row instruction).all (edgeCheck facts row instruction)
  else true

def blockCheck (index : Nat) : Bool :=
  match blocks[index]?, factBlocks[index]? with
  | some block, some facts =>
    block.start == facts.start && block.rows.size == facts.facts.size &&
      block.rows.zipIdx.all (fun pair =>
        match block.code[pair.2]?, facts.facts[pair.2]? with
        | some instruction, some context => rowCheck context pair.1 instruction
        | _, _ => false)
  | _, _ => false

def entryCheck : Bool := entries.all (fun index =>
  decide (index < sourceCode.size) && (atIndex index).reachable &&
    (atIndex index).defined == 0 && (atIndex index).constants == [])

def callEntryCheck : Bool := entries.contains 0 && blocks.all (fun block =>
  block.code.zipIdx.all (fun pair => match pair.1 with
    | .branch true offset => entries.contains ((BitVec.ofNat 64 (4*(block.start+pair.2))+offset).toNat/4)
    | _ => true))

#eval show IO Unit from do
  let bad := (Array.range blocks.size).filter (fun index => !blockCheck index)
  IO.println s!"Definedness proposal: {factBlocks.size} blocks; failing blocks {bad.toList}; entry facts {entryCheck}; call targets {callEntryCheck}"
  for index in bad.take 4 do
    let block := blocks[index]?.getD ⟨0,#[],#[]⟩
    let facts := factBlocks[index]!
    for pair in block.rows.zipIdx do
      let instruction := block.code[pair.2]?.getD (.branch false 0)
      let context := facts.facts[pair.2]!
      unless rowCheck context pair.1 instruction do
        IO.println s!"bad definedness row {pair.1.index}: {repr instruction}; constants {context.constants}"
  unless bad.isEmpty && entryCheck && callEntryCheck do throw (IO.userError "definedness certificate mismatch")

end SPromote.Abstract
