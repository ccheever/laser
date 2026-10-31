import SDscan.Split.Line.DemandFacts

/-! [inferred] A proposed must-analysis tracks four exact values in GP
registers and the two root homes: n, source, frame base and zero. Indirect
stores require a separate home-protection proof before this analysis is sound.
-- @ref LLP 0002.003#34-producers — use finite propagation as a checked candidate invariant, not as an assumption on Run.
-/
namespace SDscan.Split.Line
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

abbrev RootRow := Array (BitVec 4)
def rootAt (row : RootRow) (slot : Nat) : BitVec 4 := row[slot]?.getD 0
def rootRead (row : RootRow) (r : Reg) : BitVec 4 := if r.toNat < 31 then rootAt row r.toNat else 8
def rootWrite (row : RootRow) (r : Reg) (value : BitVec 4) : RootRow :=
  if r.toNat < 31 then row.set! r.toNat value else row

def rootTransfer (instruction : Instr) (row : RootRow) : RootRow :=
  let erased := (effects instruction).2.foldl (fun current key => if key < 31 then current.set! key 0 else current) row
  match instruction with
  | .memory load .x rt rn (.offset off) =>
    if rn.toNat = 6 && off = 18944 then
      if load then rootWrite erased rt (rootAt row 31) else erased.set! 31 (rootRead row rt)
    else if rn.toNat = 6 && off = 19616 then
      if load then rootWrite erased rt (rootAt row 32) else erased.set! 32 (rootRead row rt)
    else erased
  | .logical .x64 .orr false rd 31 (.shifted rn .lsl 0) => rootWrite erased rd (rootRead row rn)
  | .moveWide _ .movz rd value _ => if value = 0 then rootWrite erased rd 8 else erased
  | _ => erased

def rootInitial : RootRow := (Array.replicate 33 0).set! 0 2 |>.set! 1 1 |>.set! 6 4

structure RootData where
  rows : Array (Array RootRow)
  deriving Repr
deriving instance ToExpr for RootData

syntax (name := lineRootData) "line_root_data%" : term
open Meta Elab Term in
@[term_elab lineRootData] unsafe def elabLineRootData : TermElab := fun _ _ => do
  let codeExpr := Lean.mkConst ``codeAt
  let code ← evalExpr (Nat → Option Instr) (← inferType codeExpr) codeExpr
  let callsExpr := mkApp (Lean.mkConst ``DemandData.calls) (Lean.mkConst ``demandData)
  let calls ← evalExpr (List Nat) (mkApp (Lean.mkConst ``List [0]) (Lean.mkConst ``Nat)) callsExpr
  let transferExpr := Lean.mkConst ``rootTransfer
  let transfer ← evalExpr (Instr → RootRow → RootRow) (← inferType transferExpr) transferExpr
  let initialExpr := Lean.mkConst ``rootInitial
  let initial ← evalExpr RootRow (← inferType initialExpr) initialExpr
  let next := (Array.range 4423).map fun i => (code i).map (successors calls i) |>.getD []
  let mut rows := Array.replicate 4424 (Array.replicate 33 (15 : BitVec 4))
  rows := rows.set! 0 initial
  let mut changed := true
  let mut rounds : Nat := 0
  while changed && rounds < 10000 do
    changed := false
    rounds := rounds+1
    for i in [:4423] do
      if let some instruction := code i then
        let post := transfer instruction rows[i]!
        for target in next[i]! do
          let merged := (Array.range 33).map fun slot => (rows[target]!)[slot]! &&& post[slot]!
          if merged != rows[target]! then
            rows := rows.set! target merged
            changed := true
  logInfo m!"Root proposal: {rounds} rounds; at76 x9={rows[76]![9]!}, nHome={rows[76]![31]!}, sourceHome={rows[76]![32]!}"
  let chunks := (Array.range 70).map fun b => rows.extract (64*b) (64*(b+1))
  return toExpr (RootData.mk chunks)

def rootData : RootData := line_root_data%
def rootRow (index : Nat) : RootRow := (rootData.rows[index/64]?.getD #[])[index%64]?.getD #[]

def rootCheck (index : Nat) : Bool :=
  decide ((rootRow index).size = 33) && match codeAt index with
  | none => true
  | some instruction =>
    let post := rootTransfer instruction (rootRow index)
    (successors demandData.calls index instruction).all fun next => decide (next ≤ 4423) &&
      decide ((rootRow next).size = 33) &&
      (List.range 33).all fun slot => decide (rootAt (rootRow next) slot &&& rootAt post slot = rootAt (rootRow next) slot)

def rootChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all fun offset => rootCheck (64*chunk+offset)

end SDscan.Split.Line
