import SPromote.TargetCheck
import SPromote.Transfer

/-!
[inferred] Context-sensitive value demand avoids relating dead register spills
and prevents a return from jumping to an unrelated caller's continuation.
These annotations only validate the fixed allocation; they produce no code.
-- @ref LLP 0002.003#118-s4-the-route — match private-home placement to the actual suspended call frames.
-/
namespace SPromote.Context
open Validator Showcase.FragmentV1 Lower.FragmentV1 Static Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Frame where
  entry : Nat
  stop : Nat
  base : Nat
  bytes : Nat
  first : Nat
  parent : Option (Nat × Nat)
  deriving Repr, DecidableEq, BEq, Inhabited

structure Row where
  context : Nat
  index : Nat
  live : List Nat
  out : List Nat
  uses : List Nat
  definitions : List Nat
  successors : List (Nat × Nat)
  deriving Repr, DecidableEq, BEq, Inhabited

structure Block where
  first : Nat
  rows : Array Row
  code : Array Arm64.Instr
  deriving Repr

deriving instance ToExpr for Frame
deriving instance ToExpr for Row
deriving instance ToExpr for Block

structure Proposal where
  frames : Array Frame
  blocks : Array Block
  taken : List Nat
  links : List Nat

deriving instance ToExpr for Proposal

syntax (name := contextSnapshot) "promotion_context%" : term
open Meta Elab Term in
@[term_elab contextSnapshot] unsafe def elabContextSnapshot : TermElab := fun _ _ => do
  let data ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/promote/context.json"))
  let cert ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/promote/certificate.json"))
  let refined ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/promote/refined.json"))
  let functions ← IO.ofExcept (cert.getObjValAs? (Array Json) "functions")
  let contexts ← IO.ofExcept (data.getObjValAs? (Array Json) "contexts")
  let mut frames := #[]
  let mut first := 0
  for context in contexts do
    let start ← IO.ofExcept (context.getObjValAs? Nat "function")
    let some fn := functions.find? (fun fn => (fn.getObjValAs? Nat "start").toOption == some start)
      | throwError "missing proposed function"
    let stop ← IO.ofExcept (fn.getObjValAs? Nat "end")
    let base ← IO.ofExcept (fn.getObjValAs? Nat "frame")
    let bytes ← IO.ofExcept (fn.getObjValAs? Nat "bytes")
    let stack ← IO.ofExcept (context.getObjValAs? (List (Nat × Nat)) "stack")
    let parent := stack.getLast?.map (fun pair => (pair.1,pair.2/4))
    frames := frames.push ⟨start/4,stop/4,base,bytes,first,parent⟩
    first := first+(stop-start)/4
  let proposed ← IO.ofExcept (data.getObjValAs? (Array Json) "rows")
  let rows ← proposed.mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? Nat "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "out"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "uses"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "definitions"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "successors"))
  let code ← evalExpr (Array Arm64.Instr) (mkApp (mkConst ``Array [0]) (mkConst ``Arm64.Instr))
    (mkConst ``Static.sourceCode)
  let blocks := (Array.range ((rows.size+63)/64)).map fun block =>
    let part := rows.extract (64*block) (64*(block+1))
    Block.mk (64*block) part (part.map fun row => code[row.index]?.getD (.branch false 0))
  let taken ← IO.ofExcept (refined.getObjValAs? (List Nat) "taken")
  let links ← functions.toList.mapM (fun fn => IO.ofExcept (fn.getObjValAs? Nat "link"))
  return toExpr (Proposal.mk frames blocks taken links)

def proposal : Proposal := promotion_context%
def frames : Array Frame := proposal.frames
def blocks : Array Block := proposal.blocks
def taken : List Nat := proposal.taken.map (100000+·)
def links : List Nat := proposal.links

def frame (context : Nat) : Frame := frames[context]?.getD default
def rowAt (context index : Nat) : Row :=
  let owner := frame context
  let position := owner.first+index-owner.entry
  (blocks[position/64]?.map (·.rows) |>.getD #[])[position%64]?.getD default

def sourceInstruction (index : Nat) : Arm64.Instr :=
  (Static.blocks[index/64]?.map (·.code) |>.getD #[])[index%64]?.getD (.branch false 0)

def plan (context location : Nat) : Nat :=
  if location < 100000 then location else
  let owner := frame context
  let offset := location-100000
  if owner.base ≤ offset && offset < owner.base+owner.bytes then Static.plan location else location

def liveOut (row : Row) (destination : Nat) : Bool := row.out.contains destination
def dataRegister (r : Arm64.Reg) : List Nat := (register r).filter (· != 30)

def demandEffects (row : Row) (instruction : Arm64.Instr) : Option Effects := do
  match instruction with
  | .branch true _ | .branchReg 30 true => return ⟨[6],[]⟩
  | .memory load .x rt 6 (.offset offset) =>
    if rt.toNat = 30 then return ⟨[6],[]⟩
    let slot := 100000+offset.toNat
    if load then
      return normalize ⟨[6] ++ (if liveOut row rt.toNat then [slot] else []),dataRegister rt⟩
    else
      return normalize ⟨[6] ++ (if liveOut row slot then dataRegister rt else []),[slot]⟩
  | .memory load size rt rn address =>
    let inputs := register rn ++ addressInputs address
    if load then
      return normalize ⟨inputs ++ (if size == .x && liveOut row rt.toNat then taken else []),dataRegister rt⟩
    else return normalize ⟨inputs ++ dataRegister rt,[]⟩
  | _ =>
    let summary ← effects instruction
    let outputs := summary.definitions.filter (· != 30)
    let needed := if outputs.isEmpty || outputs.any (liveOut row) then
      summary.uses.filter (· != 30) else []
    return ⟨needed,outputs⟩

def child (context index : Nat) : Option Nat :=
  (frames.toList.zipIdx.find? (fun pair => pair.1.parent == some (context,index))).map (·.2)

def successors (row : Row) (instruction : Arm64.Instr) : List (Nat × Nat) :=
  match instruction with
  | .branch true offset =>
    match child row.context row.index with
    | some context => [(context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    | none => []
  | .branchReg 30 true =>
    match (frame row.context).parent with
    | some (context,index) => [(context,index+1)]
    | none => []
  | _ =>
    let old : Static.Row := ⟨row.index,[],[],[],successorIndices row.index instruction,[],false⟩
    (Abstract.selected (Abstract.atIndex row.index) old instruction).map (row.context,·)

def saves (index : Nat) : List (Nat × Nat) :=
  (Target.callAt index).map (fun location => (location,Static.plan location))
def reloads (index : Nat) : List (Nat × Nat) :=
  (Target.callAt index).map (fun location => (Static.plan location,location))

def switchCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branch true _ =>
    match child row.context row.index with
    | some next => Transfer.check (plan row.context) (plan next) row.out (saves row.index)
    | none => false
  | .branchReg 30 true =>
    match (frame row.context).parent with
    | some (parent,index) => Transfer.check (plan row.context) (plan parent) row.out (reloads index)
    | none => true
  | _ => true

def exitCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  match instruction with
  | .branchReg 30 true =>
    if (frame row.context).parent.isNone then
      [0,1,2,6,19,20,21,22,23,24,25,26,27,28].all row.out.contains
    else true
  | _ => true

def placementCheck (row : Row) : Bool :=
  row.uses.all row.live.contains &&
    row.out.all (fun q => row.definitions.contains q || row.live.contains q) &&
    row.definitions.all (fun d => row.out.all (fun q =>
      decide (q = d) || decide (plan row.context q ≠ plan row.context d)))

def edgeCheck (row : Row) : Bool := row.successors.all (fun (context,index) =>
  decide (context < frames.size) && decide ((frame context).entry ≤ index) &&
    decide (index < (frame context).stop) &&
    (rowAt context index).live.all row.out.contains)

def rewriteFrame (row : Row) : Arm64.Instr → Bool
  | .memory _ .x rt 6 (.offset offset) =>
    if rt.toNat = 30 then decide (Static.plan (100000+offset.toNat) = 100000+offset.toNat)
    else decide (plan row.context (100000+offset.toNat) = Static.plan (100000+offset.toNat))
  | _ => true

def validName (location : Nat) : Bool :=
  decide (location < 30) || location == 32 ||
    (decide (100000 ≤ location) && decide ((location-100000)%8 = 0) &&
      decide (location-100000+8 ≤ 25904) && !links.contains (location-100000))

def privateForm : Arm64.Instr → Bool
  | .memory _ size rt 6 (.offset offset) =>
    decide (size = .x) && decide (offset.toNat % 8 = 0) && decide (offset.toNat+8 ≤ 25904) &&
      decide ((rt.toNat = 30) = (offset.toNat ∈ links))
  | _ => true

def poolAddress (row : Row) : Arm64.Instr → Bool
  | .adr false _ offset =>
    decide (4*8967 ≤ (BitVec.ofNat 64 (4*row.index)+offset).toNat) &&
      decide ((BitVec.ofNat 64 (4*row.index)+offset).toNat < 4*9045)
  | .adr true .. => false
  | _ => true

def constantsReset (row : Row) : Arm64.Instr → Bool
  | .branch true _ | .branchReg 30 true => row.successors.all (fun (_,next) =>
      (Abstract.atIndex next).reachable && decide ((Abstract.atIndex next).constants = []))
  | _ => true

def rowCheck (position : Nat) (row : Row) (instruction : Arm64.Instr) : Bool :=
  decide (row.context < frames.size) && decide ((frame row.context).entry ≤ row.index) &&
  decide (row.index < (frame row.context).stop) &&
  decide ((frame row.context).first+row.index-(frame row.context).entry = position) &&
  decide (instruction = sourceInstruction row.index) &&
  demandEffects row instruction == some ⟨row.uses,row.definitions⟩ &&
  decide (row.successors = successors row instruction) &&
  placementCheck row && edgeCheck row && switchCheck row instruction &&
  rewriteFrame row instruction && exitCheck row instruction &&
  (row.live++row.out++row.uses++row.definitions).all validName &&
  privateForm instruction && poolAddress row instruction && constantsReset row instruction

def blockCheck (index : Nat) : Bool :=
  match blocks[index]? with
  | none => false
  | some block => decide (block.first = 64*index) && decide (block.rows.size = block.code.size) &&
    block.rows.zipIdx.all (fun (row,offset) =>
      match block.code[offset]? with
      | none => false
      | some instruction => rowCheck (block.first+offset) row instruction)

def framesCheck : Bool := frames.toList.zipIdx.all (fun (owner,index) =>
  decide (owner.entry < owner.stop) && decide (owner.stop ≤ sourceCode.size) &&
  decide (owner.base % 8 = 0) && decide (owner.bytes % 8 = 0) &&
  decide (owner.base+owner.bytes ≤ 25904) &&
  match owner.parent with
  | none => decide (index = 0) && decide (owner.entry = 0) && decide (owner.first = 0)
  | some (parent,call) => decide (parent < index) &&
      (match sourceInstruction call with
       | .branch true offset => decide ((BitVec.ofNat 64 (4*call)+offset).toNat/4 = owner.entry)
       | _ => false))

def frameCheck : Bool := framesCheck && proposal.taken.all (fun offset =>
  decide (offset % 8 = 0) && decide (offset+8 ≤ 25904) &&
    decide (Static.plan (100000+offset) = 100000+offset) && !links.contains offset) &&
  links.all (fun offset => decide (offset % 8 = 0) && decide (offset+8 ≤ 25904) &&
    decide (Static.plan (100000+offset) = 100000+offset))

#eval show IO Unit from do
  let bad := (Array.range blocks.size).filter (fun index => !blockCheck index)
  IO.println s!"Context proposal: {frames.size} contexts, {blocks.size} blocks; failures {bad.toList}; frames {frameCheck}"
  for index in bad.take 2 do
    let block := blocks[index]?.getD ⟨0,#[],#[]⟩
    for (row,offset) in block.rows.zipIdx do
      let instruction := block.code[offset]?.getD (.branch false 0)
      unless rowCheck (block.first+offset) row instruction do
        IO.println s!"context {row.context} pc {4*row.index}: effects {demandEffects row instruction == some ⟨row.uses,row.definitions⟩}, edge {edgeCheck row}, switch {switchCheck row instruction}, placement {placementCheck row}, frame {rewriteFrame row instruction}"
  unless bad.isEmpty && frameCheck do throw (IO.userError "context proposal failed")

end SPromote.Context
