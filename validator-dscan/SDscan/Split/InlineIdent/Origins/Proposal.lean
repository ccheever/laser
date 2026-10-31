import SDscan.Split.InlineIdent.Origins.Engine

/-! [inferred] Native analysis proposes a compact prefix invariant.
No proposed fact is used as a theorem here.
-- @ref LLP 0002.003#34-producers — quote the fixed point without granting it semantic authority.
-/
namespace SDscan.Split.InlineIdent
open Validator Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure OriginRow where
  context : List Nat
  index : Nat
  next : List Nat
  deriving Repr,Inhabited

structure OriginEncodedState where
  gp : Array Nat
  homes : List (Nat × Nat)
  compare : Option OriginCompare
  truth : Option (Validator.Arm64.Reg × BitVec 4)
  aliases : List (List Nat)
  deriving Repr

structure OriginData where
  graph : Array (Array OriginRow)
  facts : Array OriginFact
  states : Array (Array (Option OriginEncodedState))
  deriving Repr

deriving instance ToExpr for OriginAtom
deriving instance ToExpr for OriginFact
deriving instance ToExpr for OriginOperand
deriving instance ToExpr for OriginCompare
deriving instance ToExpr for OriginRow
deriving instance ToExpr for OriginEncodedState
deriving instance ToExpr for OriginData

/- [inferred] A candidate invariant for the trimming loop. It has no authority:
the independent transfer checker must establish every incoming edge. -/
def originHint (row : OriginRow) (state : OriginState) : OriginState :=
  if row.context = [113] ∧ 1066 ≤ row.index ∧ row.index < 1267 then
    originSetOperand state (.reg 11) {nUpper := some 1}
  else state

syntax (name := inlineOriginData) "inline_origin_data%" : term
open Meta Elab Term in
@[term_elab inlineOriginData] unsafe def elabInlineOriginData : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "SDscan/Split/InlineIdent/Data/origin-graph.json"))
  let rows ← (← IO.ofExcept json.getArr?).mapM fun row => do
    return OriginRow.mk (← IO.ofExcept (row.getObjValAs? (List Nat) "context"))
      (← IO.ofExcept (row.getObjValAs? Nat "index"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "next"))
  let mut states : Array (Option OriginState) := Array.replicate rows.size none
  states := states.set! 0 (some originInitial)
  let mut changed := true
  let mut passes : Nat := 0
  while changed && (passes < 500) do
    changed := false
    passes := passes+1
    for number in [:rows.size] do
      if let some before := states[number]! then
        let row := rows[number]!
        let instruction := SShape.Certificate.target row.index
        let after := originTransfer row.index instruction before
        for j in [:row.next.length] do
          if !originEdgePossible instruction (j == 1) after then continue
          let next := row.next[j]!
          let candidate := originEdge instruction (j == 1) after
          let merged := match states[next]! with
            | none => candidate
            | some old => originJoin old candidate
          let joined := originHint rows[next]! merged
          if states[next]! != some joined then
            states := states.set! next (some joined)
            changed := true
    if passes % 50 == 0 then logInfo m!"Origin proposal: {passes} passes"
  if changed then throwError "origin proposal did not converge in 500 passes"
  logInfo m!"Origin proposal: {rows.size} nodes, {passes} passes"
  let mut facts : Array OriginFact := #[originUnknown]
  let intern (table : Array OriginFact) (fact : OriginFact) : Array OriginFact × Nat :=
    match table.toList.idxOf? fact with
    | some index => (table,index)
    | none => (table.push fact,table.size)
  let mut encoded : Array (Option OriginEncodedState) := #[]
  for state in states do
    match state with
    | none => encoded := encoded.push none
    | some state =>
      let mut gp : Array Nat := #[]
      for fact in state.gp do
        let (next,id) := intern facts fact
        facts := next
        gp := gp.push id
      let mut homes : List (Nat × Nat) := []
      for (offset,fact) in state.homes do
        let (next,id) := intern facts fact
        facts := next
        homes := (offset,id)::homes
      encoded := encoded.push (some ⟨gp,homes.reverse,state.compare,state.truth,state.aliases⟩)
  let graph := (Array.range ((rows.size+63)/64)).map fun i => rows.extract (64*i) (64*(i+1))
  let encodedChunks := (Array.range ((encoded.size+63)/64)).map fun i => encoded.extract (64*i) (64*(i+1))
  logInfo m!"Origin quotation: {facts.size} distinct facts"
  return toExpr (OriginData.mk graph facts encodedChunks)

def originData : OriginData := inline_origin_data%
def originRow (number : Nat) : OriginRow := (originData.graph[number/64]?.getD #[])[number%64]?.getD default
def originFact (number : Nat) : OriginFact := originData.facts[number]?.getD {}
def originState (number : Nat) : Option OriginState := do
  let encoded ← (originData.states[number/64]?.getD #[])[number%64]?.getD none
  return { gp := encoded.gp.map originFact
           homes := encoded.homes.map (fun (offset,fact) => (offset,originFact fact))
           compare := encoded.compare
           truth := encoded.truth
           aliases := encoded.aliases }

#eval do
  for number in List.range 4936 do
    let row := originRow number
    if let some state := originState number then
      if row.index == 3360 || row.index == 1832 then
        IO.println s!"Entry {row.index}, context {row.context}"
        IO.println s!"  x5 {repr (originGP state 5)} x7 {repr (originGP state 7)} x10 {repr (originGP state 10)} x11 {repr (originGP state 11)}"
        IO.println s!"  source {repr (originHome state (if row.index == 3360 then 0x47c8 else 0x20e8))}"
      if let .branchReg .. := SShape.Certificate.target row.index then
        let expected : OriginAtom := match row.context.reverse with
          | [] => .host
          | call::_ => .code (4*(call+1))
        if (originGP state 30).exact != some expected then
          IO.println s!"Return origin missing at {row.index}, context {row.context}: {repr (originGP state 30)}; expected {repr expected}"

end SDscan.Split.InlineIdent
