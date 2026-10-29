import SClean.BlockData
import SPromote.Context

/-!
[inferred] Return-matched source demand is a certificate, not an optimizer.
Every effect, edge, frame interval and successor demand is checked in Lean.
-- @ref LLP 0002.003#34-producers — dead values may be omitted only after checked backwards demand closure.
-/
namespace SClean.Demand
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure Frame where
  entry : Nat
  stop : Nat
  first : Nat
  parent : Option (Nat × Nat)
  deriving Repr, DecidableEq, Inhabited

structure Row where
  context : Nat
  index : Nat
  live : List Nat
  out : List Nat
  uses : List Nat
  definitions : List Nat
  successors : List (Nat × Nat)
  deriving Repr, DecidableEq, Inhabited

structure Proposal where
  frames : Array Frame
  rows : Array (Array Row)
  taken : List Nat
  deriving Repr

deriving instance ToExpr for Frame
deriving instance ToExpr for Row
deriving instance ToExpr for Proposal

syntax (name := demandSnapshot) "clean_demand%" : term
open Meta Elab Term in
@[term_elab demandSnapshot] unsafe def elabDemandSnapshot : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/clean/analysis.json"))
  let contexts ← IO.ofExcept (json.getObjValAs? (Array Json) "contexts")
  let frames ← contexts.mapM fun frame => do
    return Frame.mk (← IO.ofExcept (frame.getObjValAs? Nat "entry"))
      (← IO.ofExcept (frame.getObjValAs? Nat "stop"))
      (← IO.ofExcept (frame.getObjValAs? Nat "first"))
      (← IO.ofExcept (frame.getObjValAs? (Option (Nat × Nat)) "parent"))
  let nodes ← IO.ofExcept (json.getObjValAs? (Array Json) "rows")
  let rows ← nodes.mapM fun row => do
    return Row.mk (← IO.ofExcept (row.getObjValAs? Nat "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "out"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "uses"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "definitions"))
      (← IO.ofExcept (row.getObjValAs? (List (Nat × Nat)) "successors"))
  let taken ← IO.ofExcept (json.getObjValAs? (List Nat) "taken")
  return toExpr (Proposal.mk frames
    ((Array.range ((rows.size+63)/64)).map fun b => rows.extract (64*b) (64*(b+1))) taken)

def proposal : Proposal := clean_demand%

def frame (context : Nat) : Frame := proposal.frames[context]?.getD default

def rowAt (context index : Nat) : Row :=
  let owner := frame context
  let position := owner.first+index-owner.entry
  (proposal.rows[position/64]?.getD #[])[position%64]?.getD default

def child (context index : Nat) : Option Nat :=
  (proposal.frames.toList.zipIdx.find? (fun (frame,_) => frame.parent == some (context,index))).map Prod.snd

def dataRegister (r : Arm64.Reg) : List Nat :=
  (SPromote.Static.register r).filter (· != 30)

def effects (row : Row) (instruction : Arm64.Instr) : Option SPromote.Static.Effects := do
  let live := fun q => row.out.contains q
  match instruction with
  | .branch true _ | .branchReg 30 true => return ⟨[6],[]⟩
  | .memory load .x rt 6 (.offset offset) =>
    if rt.toNat = 30 then return ⟨[6],[]⟩
    let slot := 100000+offset.toNat
    return SPromote.Static.normalize (if load then
      ⟨[6] ++ (if live rt.toNat then [slot] else []),dataRegister rt⟩
      else ⟨[6] ++ (if live slot then dataRegister rt else []),[slot]⟩)
  | .memory load size rt rn address =>
    let base := SPromote.Static.register rn ++ SPromote.Static.addressInputs address
    return SPromote.Static.normalize (if load then
      ⟨base ++ (if size = .x ∧ live rt.toNat then proposal.taken.map (100000+·) else []),dataRegister rt⟩
      else ⟨base ++ dataRegister rt,[]⟩)
  | _ =>
    let raw ← SPromote.Static.effects instruction
    let definitions := raw.definitions.filter (· != 30)
    let uses := if definitions.isEmpty || definitions.any live then raw.uses.filter (· != 30) else []
    return ⟨uses,definitions⟩

def successorIndices (index : Nat) (instruction : Arm64.Instr) : List Nat :=
  let target := fun offset : Addr => (BitVec.ofNat 64 (4*index)+offset).toNat/4
  match instruction with
  | .branch false offset => [target offset]
  | .branchCond _ offset | .testBranch _ _ _ offset => [index+1,target offset]
  | .compareBranch _ _ _ offset => if Position.kept index then [index+1,target offset] else [index+1]
  | .branchReg .. => []
  | _ => [index+1]

def successors (row : Row) (instruction : Arm64.Instr) : List (Nat × Nat) :=
  match instruction with
  | .branch true offset =>
    match child row.context row.index with
    | some child => [(child,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    | none => []
  | .branchReg 30 true =>
    match (frame row.context).parent with
    | some (context,index) => [(context,index+1)]
    | none => []
  | _ => (successorIndices row.index instruction).map (row.context,·)

def valid (context index : Nat) : Bool := decide (context < proposal.frames.size) &&
  decide ((frame context).entry ≤ index) && decide (index < (frame context).stop) &&
  decide ((rowAt context index).context = context) && decide ((rowAt context index).index = index)

def edgeCheck (row : Row) : Bool :=
  row.successors.all (fun (context,index) => valid context index &&
    (rowAt context index).live.all row.out.contains)

def terminalCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  match instruction,(frame row.context).parent with
  | .branchReg 30 true,none => [0,1,2,6,19,20,21,22,23,24,25,26,27,28].all row.out.contains
  | _,_ => true

def rowCheck (row : Row) (instruction : Arm64.Instr) : Bool :=
  valid row.context row.index &&
  decide (effects row instruction = some ⟨row.uses,row.definitions⟩) &&
  row.uses.all row.live.contains &&
  row.out.all (fun q => row.definitions.contains q || row.live.contains q) &&
  decide (row.successors = successors row instruction) && edgeCheck row && terminalCheck row instruction

def blockCheck (block : Nat) : Bool :=
  match proposal.rows[block]? with
  | some rows => rows.all (fun row => rowCheck row (Position.source row.index))
  | none => false

def mappedFrame (context : Nat) : Frame :=
  let source := SPromote.Context.frame context
  { entry := SPromote.Target.point source.entry
    stop := SPromote.Target.point source.stop
    first := (List.range context).foldl (fun offset ctx =>
      offset+(SPromote.Target.point (SPromote.Context.frame ctx).stop-SPromote.Target.point (SPromote.Context.frame ctx).entry)) 0
    parent := source.parent.map (fun (ctx,index) => (ctx,SPromote.Target.point index+(SPromote.Target.callAt index).length)) }

def framesCheck : Bool := decide (proposal.frames.size = SPromote.Context.frames.size) &&
  proposal.frames.zipIdx.all (fun (frame,index) => decide (frame = mappedFrame index)) &&
  decide (proposal.taken = SPromote.Context.proposal.taken)

def blockDemandCheck (block : BlockData.Block) : Bool :=
  decide ((rowAt block.context block.start).live = block.live) &&
  decide ((rowAt block.context (block.stop-1)).out = block.out) &&
  (Array.range block.source.size).all (fun offset =>
    decide ((rowAt block.context (block.start+offset)).out = block.afters[offset]?.getD []))

#eval show IO Unit from do
  let bad := (Array.range proposal.rows.size).filter (fun index => !blockCheck index)
  let blocks := (Array.range BlockData.blocks.size).filter (fun index => !(blockDemandCheck BlockData.blocks[index]!))
  IO.println s!"Demand proposal: {proposal.frames.size} contexts; {proposal.rows.size} chunks; failed chunks {bad.toList}; block mismatches {blocks.toList}; frames {framesCheck}"
  for block in bad.take 2 do
    for row in proposal.rows[block]?.getD #[] do
      unless rowCheck row (Position.source row.index) do
        IO.println s!" demand failure {row.context}/{row.index}: effects {repr (effects row (Position.source row.index))} / {row.uses},{row.definitions}; successors {row.successors} / {successors row (Position.source row.index)}"

end SClean.Demand

-- Analysis proposal SHA-256: 076e65e8e0ccb4a73fd481441f1cd165bdd4f6a71c6518b048cd577747c76f3f
