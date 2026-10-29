import STune.Split.Safety.Local
import SClean.Stability
import STune.Split.Safety.Guards

/-!
[inferred] Local scalar replay uses the earlier layer's return-matched
blocks. Data words have a separate live-memory relation; a dead private
store therefore does not claim equality of arbitrary saved GP payloads.
-- @ref LLP 0002.003#34-producers — check address and payload recipes against typed words under contextual safety demands.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

namespace Replay
abbrev Values := Nat → Term
abbrev Pair := STune.Symbolic.Pair
abbrev State := SClean.Tables.State

def atom (kind index location : Nat) : Term := .input ⟨kind,index,location⟩
def update (values : Values) (q : Nat) (term : Term) : Values := fun r => if r = q then term else values r

def initial (block : SClean.BlockData.Block) : Pair :=
  let first := Local.rowAt block.context block.start
  let tuned := Local.tuneBlock block
  let common := fun q => q = 33 ∨ (q ∈ first.sourceLive ∧ q ∈ first.targetLive)
  let targetFlags := if tuned.flagsEqual || decide (common 32) then atom 0 0 32 else atom 1 0 32
  let value := fun q => match tuned.claims.find? (fun claim => claim.1 == q) with
    | none => atom 0 0 q
    | some claim => STune.Symbolic.norm (.select .x64 .csinc (BitVec.ofNat 4 claim.2)) zero zero zero targetFlags
  ⟨fun q => if q = 32 ∧ tuned.flagsEqual then targetFlags else value q,
   fun q => if q = 32 then targetFlags else if common q then value q else atom 1 0 q⟩

def step (context index : Nat) (values : Pair) : Option Pair :=
  let source := Local.sourceOption index
  let target := Local.targetOption index
  let j := SClean.Position.point index
  let row := Local.rowAt context index
  match source,target with
  | none,none => some values
  | some (.memory load size rt rn mode),some (.memory other width dst base addr) => do
    if load != other || size != width then none else do
      let left ← STune.Symbolic.address rn mode values.source
      let right ← STune.Symbolic.address base addr values.target
      if left != right then none else
        if load then
          let result := if rt.toNat = 30 then zero else atom 2 index 0
          some ⟨update values.source rt.toNat result,update values.target dst.toNat result⟩
        else
          let deadPrivate : Bool := match size,rn,mode,base,addr with
            | .x,6,.offset off,6,.offset other => decide (off = other ∧ off.toNat ∉ row.memoryOut)
            | _,_,_,_,_ => false
          if rt.toNat = 30 ∧ dst.toNat = 30 ∨ deadPrivate = true ∨
              read values.source rt = read values.target dst then some values else none
  | some (.memory true _ rt _ _),none =>
    some ⟨update values.source rt.toNat (atom 2 index 0),values.target⟩
  | some (.adr false rd off),some (.adr false dest _) =>
    let oldByte := (BitVec.ofNat 64 (4*j)+off).toNat
    let value := STune.Symbolic.norm (.add .x64 false false) (atom 3 0 0) (.literal (BitVec.ofNat 64 oldByte))
    if oldByte < 24108 then none else some ⟨update values.source rd.toNat value,update values.target dest.toNat value⟩
  | some (.adr false rd _),none => some ⟨update values.source rd.toNat (atom 4 j 0),values.target⟩
  | some (.branch true _),some (.branch true _) =>
    some ⟨update values.source 30 zero,update values.target 30 zero⟩
  | some (.branch false _),some (.branch false _) | some (.branchReg 30 true),some (.branchReg 30 true) => some values
  | some (.branchCond ..),some instruction | some (.compareBranch ..),some instruction | some (.testBranch ..),some instruction => do
    let old ← source
    let first ← Guards.guard old values.source
    let second ← Guards.guard instruction values.target
    if first = second then some values else none
  | some old,proposed => do
    let left ← STune.Symbolic.scalar old values.source
    let right ← match proposed with | none => some values.target | some instruction => STune.Symbolic.scalar instruction values.target
    return ⟨left,right⟩
  | _,_ => none

def reify (values : Pair) : State :=
  SClean.Tables.reify (List.range 34) ⟨values.source,values.target⟩

def interpret (state : State) : Pair :=
  ⟨SClean.Tables.get state.source,SClean.Tables.get state.target⟩

def termPrior (index : Nat) : Term → Bool
  | .input symbol => decide (symbol.kind ∈ [0,1,3,4]) || decide (symbol.index < index)
  | .literal _ => true
  | .apply _ a b c d => termPrior index a && termPrior index b && termPrior index c && termPrior index d

def prior (index : Nat) (values : Pair) : Bool :=
  (List.range 34).all (fun q => termPrior index (values.source q) && termPrior index (values.target q))

def rowStep (block : SClean.BlockData.Block) (state : State) (offset : Nat) : Option State := do
  if prior (block.start+offset) (interpret state) then
    let next ← step block.context (block.start+offset) (interpret state)
    return reify next
  else none

def execute (block : SClean.BlockData.Block) : Option State :=
  (List.range (block.stop-block.start)).foldlM (rowStep block) (reify (initial block))

def boolean (term : Term) : Bool :=
  match term with
  | .literal value => decide (value = 0 ∨ value = 1)
  | _ => (STune.Symbolic.boolean term).isSome

def incoming (next : SClean.BlockData.Block) (values : Pair) : Bool :=
  let node := Local.rowAt next.context next.start
  let b := Local.tuneBlock next
  (Local.union node.sourceLive node.targetLive).all (fun q =>
    if q ∈ node.sourceLive ∧ q ∈ node.targetLive then decide (values.source q = values.target q) else true) &&
  (!b.flagsEqual || decide (values.source 32 = values.target 32)) &&
  b.claims.all (fun claim => boolean (values.source claim.1) && decide
    (Guards.guard (.compareBranch .x64 false (BitVec.ofNat 5 claim.1) 0) values.source =
      some (STune.Symbolic.flagGuard (BitVec.ofNat 4 claim.2) (values.target 32))))

def output (block : SClean.BlockData.Block) (values : Pair) : Bool :=
  let node := SClean.Demand.rowAt block.context (block.stop-1)
  node.successors.all (fun next =>
    let row := Local.rowAt next.1 next.2
    let following := SClean.BlockData.blocks[row.owner]?.getD default
    decide (following.context = next.1 ∧ following.start = next.2) && incoming following values)

def check (number : Nat) : Bool :=
  let block := SClean.BlockData.blocks[number]?.getD default
  let tune := Local.tuneBlock block
  tune.claims.all (fun claim => decide (claim.1 < 31 ∧ claim.2 < 14)) &&
  (if block.start = 0 then tune.claims.isEmpty && tune.flagsEqual else true) &&
  decide (tune.start = SClean.Position.point block.start ∧
    (SClean.Position.point block.stop = tune.stop ∨ SClean.Position.point block.start = SClean.Position.point block.stop)) &&
  (List.range (block.stop-block.start)).all (fun offset =>
    (Local.rowAt block.context (block.start+offset)).owner == number) &&
  match execute block with | none => false | some state => output block (interpret state)

def chunkCheck (chunk : Nat) : Bool :=
  (Array.range (min 8 (901-8*chunk))).all (fun offset => check (8*chunk+offset))

#eval show IO Unit from do
  let failedRows := (Array.range 135).filter (fun chunk => !Local.chunkCheck chunk)
  let failedBlocks := (Array.range 901).filter (fun number => !check number)
  IO.println s!"Safety demand chunks failing: {failedRows.toList}"
  IO.println s!"Safety replay blocks failing: {failedBlocks.toList}"
  for number in failedBlocks.extract 0 12 do
    let block := SClean.BlockData.blocks[number]!
    let mut state := reify (initial block)
    let mut failed := false
    for offset in [:block.stop-block.start] do
      if !failed then
        match step block.context (block.start+offset) (interpret state) with
        | none =>
          IO.println s!"block {number}: step {block.start+offset}, clean {SClean.Position.point (block.start+offset)}; {repr (Local.sourceOption (block.start+offset))}; {repr (Local.targetOption (block.start+offset))}"
          failed := true
        | some next => state := reify next
    if !failed then IO.println s!"block {number}: output"

end Replay
end STune.Split.Safety
