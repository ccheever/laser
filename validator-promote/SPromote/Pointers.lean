import SPromote.ControlFrame
import SPromote.LinksSound
import SPromote.CopyMachine

/-!
[inferred] Proposed frame-address origins on the fixed source graph. All
instructions, transfers, constants, edges and borrowed origins are checked.
The executable image and allocation are unchanged.
-- @ref LLP 0002.003#118-s4-the-route — check private pointer origins independently of value demand.
-/
namespace SPromote.Pointers
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Facts where
  context : Nat
  index : Nat
  reachable : Bool
  known : List (Nat × Nat)
  deriving Repr, DecidableEq, BEq, Inhabited

deriving instance ToExpr for Facts

syntax (name := pointersSnapshot) "promotion_pointers%" : term
open Meta Elab Term in
@[term_elab pointersSnapshot] unsafe def elabPointersSnapshot : TermElab := fun _ _ => do
  let data ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/promote/pointers.json"))
  let proposed ← IO.ofExcept (data.getObjValAs? (Array Json) "rows")
  let rows ← proposed.mapM fun row => do
    return Facts.mk (← IO.ofExcept (row.getObjValAs? Nat "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? Bool "reachable"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "known"))
  return toExpr ((Array.range ((rows.size+63)/64)).map fun block => rows.extract (64*block) (64*(block+1)))

def blocks : Array (Array Facts) := promotion_pointers%

def atRow (context index : Nat) : Facts :=
  let owner := Context.frame context
  let position := owner.first+index-owner.entry
  (blocks[position/64]?.getD #[])[position%64]?.getD default

inductive Rule where
  | copy (operation : CopyMachine.Copy 3238)
  | generate (destination : Fin 31) (input : Fin 31) (literal : Nat)
  | pure (effects : Static.Effects)
  | control
  | adr (destination : Fin 31) (offset : Addr)
  | load (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
  | store (size : Arm64.Size) (input base : Fin 31) (offset : Addr)

def fallback (instruction : Arm64.Instr) : Option Rule :=
  if ControlFrame.supported instruction then some .control
  else if PureSound.supported instruction then (Static.effects instruction).map Rule.pure
  else none

def classify (facts : Abstract.Facts) (instruction : Arm64.Instr) : Option Rule :=
  match instruction with
  | .memory load size rt rn (.offset offset) =>
    if hr : rt.toNat < 31 then
      if hb : rn.toNat < 31 then
        if size = .x ∧ rn.toNat = 6 then
          if off : offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904 then
            let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
            some (.copy (if load then .load ⟨rt.toNat,hr⟩ slot else .store ⟨rt.toNat,hr⟩ slot))
          else none
        else some (if load then .load size ⟨rt.toNat,hr⟩ ⟨rn.toNat,hb⟩ offset
          else .store size ⟨rt.toNat,hr⟩ ⟨rn.toNat,hb⟩ offset)
      else none
    else none
  | .logical .x64 .orr false destination 31 (.shifted input .lsl 0) =>
    if hd : destination.toNat < 31 then
      if hi : input.toNat < 31 then some (.copy (.move ⟨destination.toNat,hd⟩ ⟨input.toNat,hi⟩))
      else fallback instruction
    else fallback instruction
  | .addSub .x64 false false destination 6 (.shifted input .lsl 0) =>
    if hd : destination.toNat < 31 then
      if hi : input.toNat < 31 then
        match Abstract.constant facts input with
        | some value => some (.generate ⟨destination.toNat,hd⟩ ⟨input.toNat,hi⟩ value.toNat)
        | none => fallback instruction
      else fallback instruction
    else fallback instruction
  | .adr false destination offset =>
    if hd : destination.toNat < 31 then some (.adr ⟨destination.toNat,hd⟩ offset) else none
  | _ => fallback instruction

def Rule.check (rule : Rule) (facts : Abstract.Facts) (instruction : Arm64.Instr) : Bool :=
  match rule with
  | .copy operation => decide (instruction = operation.instruction)
  | .generate destination input literal =>
    decide (instruction = Recipe.add destination 6 input) &&
      (Abstract.constant facts (Recipe.reg input) == some (BitVec.ofNat 64 literal))
  | .pure effects => PureSound.supported instruction && (Static.effects instruction == some effects)
  | .control => ControlFrame.supported instruction
  | .adr destination offset => decide (instruction = .adr false (Recipe.reg destination) offset)
  | .load size destination base offset => decide (size ≠ .q) &&
    decide (instruction = .memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset))
  | .store size input base offset => decide (size ≠ .q) && decide (base.val ≠ 6) &&
    decide (instruction = .memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset))

def Rule.after (rule : Rule) (facts : Facts) (location : Nat) : Option Nat :=
  let known := fun q => Abstract.lookup q facts.known
  match rule with
  | .copy operation => if location = operation.pair.1 then known operation.pair.2 else known location
  | .generate destination _ literal => if location = destination.val then some literal else known location
  | .pure effects => if location ∈ effects.definitions then none else known location
  | .control => if location = 30 then none else known location
  | .adr destination _ | .load _ destination .. => if location = destination.val then none else known location
  | .store .. => known location

def allowed (location : Nat) : Bool := decide (location < 31) ||
  (decide (100000 ≤ location) && decide ((location-100000)%8 = 0) &&
    decide (location-100000+8 ≤ 25904) && !Context.proposal.taken.contains (location-100000))

def borrowedCheck (facts : Facts) : Arm64.Instr → Bool
  | .memory _ size _ 16 (.offset offset) => decide (size = .x) && decide (offset = 0) &&
    ((Abstract.lookup 16 facts.known).any Context.proposal.taken.contains)
  | _ => true

def edgeCheck (facts : Facts) (row : Context.Row) (rule : Rule) : Bool :=
  row.successors.all (fun (context,index) =>
    let next := atRow context index
    next.reachable && next.known.all (fun pair => rule.after facts pair.1 == some pair.2))

def rowCheck (facts : Facts) (row : Context.Row) (instruction : Arm64.Instr) : Bool :=
  decide (facts.context = row.context) && decide (facts.index = row.index) &&
  facts.known.all (fun pair => allowed pair.1) &&
  if facts.reachable then
    match classify (Abstract.atIndex row.index) instruction with
    | none => false
    | some rule => rule.check (Abstract.atIndex row.index) instruction && edgeCheck facts row rule && borrowedCheck facts instruction
  else true

def blockCheck (index : Nat) : Bool :=
  match blocks[index]?,Context.blocks[index]? with
  | some facts,some source => decide (facts.size = source.rows.size) &&
    source.rows.zipIdx.all (fun (row,offset) =>
      match facts[offset]?,source.code[offset]? with
      | some fact,some instruction => rowCheck fact row instruction
      | _,_ => false)
  | _,_ => false

def initialCheck : Bool := (atRow 0 0).reachable && (atRow 0 0).known.all (fun pair => decide (pair = (6,0)))

def Holds (frame : Addr) (facts : Facts) (state : Arm64.State) : Prop :=
  LinksSound.Describes (fun offset => frame+BitVec.ofNat 64 offset)
    (fun location => Abstract.lookup location facts.known) (WordView.view 3238 frame state)

#eval show IO Unit from do
  let bad := (Array.range blocks.size).filter (fun index => !blockCheck index)
  IO.println s!"Frame-pointer proposal: {blocks.size} blocks; failing blocks {bad.toList}; entry {initialCheck}"
  for index in bad.take 2 do
    let facts := blocks[index]?.getD #[]
    let source := Context.blocks[index]?.getD ⟨0,#[],#[]⟩
    for (row,offset) in source.rows.zipIdx do
      let fact := facts[offset]?.getD default
      let instruction := source.code[offset]?.getD (.branch false 0)
      unless rowCheck fact row instruction do IO.println s!"bad pointer row {row.context}/{row.index}: {repr instruction}; facts {repr fact.known}"
  unless bad.isEmpty && initialCheck do throw (IO.userError "frame-pointer certificate mismatch")

end SPromote.Pointers
