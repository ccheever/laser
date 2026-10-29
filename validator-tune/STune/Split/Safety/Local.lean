import STune.ValueSound
import SClean.Split.Safety.CleanupFacts

/-!
[inferred] Return-matched demands for the safety simulation. The proposal
elaborator computes finite sets, but only the independent typed checks below
give them meaning. Private saved-link words are excluded from data demand.
-- @ref LLP 0002.003#34-producers — derive local safety-support demand from actual optional instructions and checked call contexts.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

namespace Local

def sourceOption (index : Nat) : Option Instr := SClean.Split.Safety.targetOption index

def targetOption (index : Nat) : Option Instr :=
  if SClean.Position.kept index then Certificate.selected (SClean.Position.point index) else none

structure Row where
  owner : Nat
  sourceLive : List Nat
  targetLive : List Nat
  memoryLive : List Nat
  sourceOut : List Nat
  targetOut : List Nat
  memoryOut : List Nat
  deriving Repr, Inhabited

deriving instance ToExpr for Row

structure Needs where
  uses : List Nat := []
  definitions : List Nat := []
  memoryUses : List Nat := []
  memoryDefinitions : List Nat := []
  deriving Repr

def dataRegisters (registers : List Nat) : List Nat := registers.filter (fun q => q < 34 && q != 30)

def needs (instruction : Option Instr) (out memoryOut : List Nat) : Needs :=
  match instruction with
  | none => {}
  | some (.branch true _) | some (.branchReg 30 true) => {uses := [6]}
  | some (.memory load .x rt 6 (.offset offset)) =>
    let slot := offset.toNat
    if rt.toNat = 30 then {uses := [6]} else
    if load then
      {uses := [6], definitions := dataRegisters [rt.toNat],
       memoryUses := if rt.toNat ∈ out then [slot] else []}
    else
      {uses := [6] ++ (if slot ∈ memoryOut then dataRegisters [rt.toNat] else []), memoryDefinitions := [slot]}
  | some (.memory load size rt rn mode) =>
    let address := SPromote.Static.register rn ++ SPromote.Static.addressInputs mode
    if load then
      {uses := dataRegisters address, definitions := dataRegisters [rt.toNat],
       memoryUses := if size = .x ∧ rt.toNat ∈ out then SClean.Demand.proposal.taken else []}
    else {uses := dataRegisters (address ++ SPromote.Static.register rt)}
  | some instruction =>
    match SPromote.Static.effects instruction with
    | none => {}
    | some effect =>
      let definitions := dataRegisters effect.definitions
      {uses := if definitions.isEmpty || definitions.any (fun q => q ∈ out) then dataRegisters effect.uses else [],
       definitions := definitions}

def tuneBlock (block : SClean.BlockData.Block) : Certificate.Block :=
  (Certificate.proposal.blocks.find? (fun b => b.start == SClean.Position.point block.start)).getD default

def extras (owner index : Nat) : List Nat × List Nat :=
  let block := SClean.BlockData.blocks[owner]?.getD default
  let tuned := tuneBlock block
  if index = block.start then
    ((if tuned.flagsEqual then [32] else []) ++ tuned.claims.map Prod.fst,
     if tuned.flagsEqual || !tuned.claims.isEmpty then [32] else [])
  else ([],[])

def union (left right : List Nat) : List Nat := (left++right).eraseDups

def required (owner index : Nat) (sourceOut targetOut memoryOut : List Nat) : List Nat × List Nat × List Nat :=
  let source := needs (sourceOption index) sourceOut memoryOut
  let target := needs (targetOption index) targetOut memoryOut
  let extra := extras owner index
  (union [6,33] (union extra.1 (union source.uses (sourceOut.filter (fun q => q ∉ source.definitions)))),
   union [6,33] (union extra.2 (union target.uses (targetOut.filter (fun q => q ∉ target.definitions)))),
   union source.memoryUses (union target.memoryUses
     (memoryOut.filter (fun q => q ∉ source.memoryDefinitions || q ∉ target.memoryDefinitions))))

syntax (name := safetyDemands) "tune_safety_demands%" : term
open Meta Elab Term in
@[term_elab safetyDemands] unsafe def elabSafetyDemands : TermElab := fun _ _ => do
  let union := fun (left right : List Nat) => ((left++right).mergeSort (· ≤ ·)).eraseDups
  let demand ← evalExpr SClean.Demand.Proposal (mkConst ``SClean.Demand.Proposal) (mkConst ``SClean.Demand.proposal)
  let blocks ← evalExpr (Array SClean.BlockData.Block)
    (mkApp (mkConst ``Array [0]) (mkConst ``SClean.BlockData.Block)) (mkConst ``SClean.BlockData.blocks)
  let positions ← evalExpr SClean.Position.Proposal (mkConst ``SClean.Position.Proposal) (mkConst ``SClean.Position.proposal)
  let clean ← evalExpr SClean.ImageBundle (mkConst ``SClean.ImageBundle) (mkConst ``SClean.bundle)
  let tune ← evalExpr ImageBundle (mkConst ``ImageBundle) (mkConst ``bundle)
  let certificate ← evalExpr Certificate.Proposal (mkConst ``Certificate.Proposal) (mkConst ``Certificate.proposal)
  let original := demand.rows.flatten
  let lookup := fun (context index : Nat) =>
    let frame := demand.frames[context]!
    frame.first+index-frame.entry
  let point := fun index => (positions.points[index/64]?.getD #[])[index%64]?.getD 0
  let kept := fun index => (positions.widths[index/64]?.getD #[])[index%64]?.getD false
  let source := fun index => if kept index then
    some ((clean.code[(point index)/64]?.getD #[])[(point index)%64]?.getD (.branch false 0)) else none
  let target := fun index =>
    let j := point index
    let retained := (certificate.widths[j/64]?.getD #[])[j%64]?.getD false
    let mapped := (certificate.points[j/64]?.getD #[])[j%64]?.getD 0
    if kept index && retained then some ((tune.code[mapped/64]?.getD #[])[mapped%64]?.getD (.branch false 0)) else none
  let mut owners := Array.replicate original.size 0
  let mut additions := Array.replicate original.size ([],[])
  for number in [:blocks.size] do
    let block := blocks[number]!
    for index in [block.start:block.stop] do
      owners := owners.set! (lookup block.context index) number
    let b := (certificate.blocks.find? (fun b => b.start == point block.start)).getD default
    additions := additions.set! (lookup block.context block.start)
      ((if b.flagsEqual then [32] else []) ++ b.claims.map Prod.fst,
       if b.flagsEqual || !b.claims.isEmpty then [32] else [])
  let mut rows : Array Row := original.map fun _ => ⟨0,[],[],[],[],[],[]⟩
  let mut changed := true
  let mut rounds : Nat := 0
  while changed do
    changed := false
    rounds := rounds+1
    if rounds > 1000 then throwError "safety demands did not converge"
    for position in (List.range original.size).reverse do
      let node := original[position]!
      let mut sourceOut := []
      let mut targetOut := []
      let mut memoryOut := []
      for next in node.successors do
        let row := rows[lookup next.1 next.2]!
        sourceOut := union sourceOut row.sourceLive
        targetOut := union targetOut row.targetLive
        memoryOut := union memoryOut row.memoryLive
      let need := fun (instruction : Option Instr) (out : List Nat) =>
        match instruction with
        | some (.memory true size rt rn mode) =>
          if rn = 6 && size = Size.x then needs instruction out memoryOut
          else
            { uses := dataRegisters (SPromote.Static.register rn ++ SPromote.Static.addressInputs mode),
              definitions := dataRegisters [rt.toNat],
              memoryUses := if size = Size.x ∧ rt.toNat ∈ out then demand.taken else [] : Needs }
        | _ => needs instruction out memoryOut
      let a := need (source node.index) sourceOut
      let b := need (target node.index) targetOut
      let extra := additions[position]!
      let left := union [6,33] (union extra.1 (union a.uses (sourceOut.filter (fun q => q ∉ a.definitions))))
      let right := union [6,33] (union extra.2 (union b.uses (targetOut.filter (fun q => q ∉ b.definitions))))
      let memory := union a.memoryUses (union b.memoryUses
        (memoryOut.filter (fun q => q ∉ a.memoryDefinitions || q ∉ b.memoryDefinitions)))
      let old := rows[position]!
      if left != old.sourceLive || right != old.targetLive || memory != old.memoryLive then changed := true
      rows := rows.set! position ⟨owners[position]!,left,right,memory,sourceOut,targetOut,memoryOut⟩
  logInfo m!"Safety demands: {rows.size} rows, {rounds} fixed-point rounds"
  return toExpr ((Array.range ((rows.size+63)/64)).map fun b => rows.extract (64*b) (64*(b+1)))

def proposal : Array (Array Row) := tune_safety_demands%

def rowAt (context index : Nat) : Row :=
  let frame := SClean.Demand.frame context
  let position := frame.first+index-frame.entry
  (proposal[position/64]?.getD #[])[position%64]?.getD default

def subset (left right : List Nat) : Bool := left.all (fun q => q ∈ right)

def rowCheck (node : SClean.Demand.Row) : Bool :=
  let row := rowAt node.context node.index
  let block := SClean.BlockData.blocks[row.owner]?.getD default
  let needed := required row.owner node.index row.sourceOut row.targetOut row.memoryOut
  decide (row.owner < 901 ∧ block.context = node.context ∧ block.start ≤ node.index ∧ node.index < block.stop) &&
  subset needed.1 row.sourceLive && subset needed.2.1 row.targetLive && subset needed.2.2 row.memoryLive &&
  row.sourceLive.all (fun q => decide (q < 34 ∧ q ≠ 30 ∧ q ≠ 31)) &&
  row.targetLive.all (fun q => decide (q < 34 ∧ q ≠ 30 ∧ q ≠ 31)) &&
  row.memoryLive.all (fun offset => decide (offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SClean.Links.proposal.links)) &&
  row.sourceOut.all (fun q => decide (q < 34 ∧ q ≠ 30 ∧ q ≠ 31)) &&
  row.targetOut.all (fun q => decide (q < 34 ∧ q ≠ 30 ∧ q ≠ 31)) &&
  row.memoryOut.all (fun offset => decide (offset%8 = 0 ∧ offset+8 ≤ 25904 ∧ offset ∉ SClean.Links.proposal.links)) &&
  node.successors.all (fun next =>
    let following := rowAt next.1 next.2
    subset following.sourceLive row.sourceOut && subset following.targetLive row.targetOut && subset following.memoryLive row.memoryOut)

def chunkCheck (chunk : Nat) : Bool :=
  (SClean.Demand.proposal.rows[chunk]?.getD #[]).all rowCheck

end Local
end STune.Split.Safety
