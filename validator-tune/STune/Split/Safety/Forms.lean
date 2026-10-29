import STune.Split.Safety.Local
import STune.Split.Safety.Guards

/-! [inferred] Check side conditions on literal operands independently of the
symbolic replay. Saved links retain their own slots and actual registers.
-- @ref LLP 0002.003#34-producers — separate link copies from ordinary scalar payloads.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

namespace Forms

def mode (address : Address) : Bool := match address with
  | .offset _ => true
  | .reg register .uxtx amount => decide (register.toNat < 31 ∧ amount < 64)
  | _ => false

def instruction (value : Instr) : Bool :=
  match value with
  | .memory _ size rt rn address =>
    decide (size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31) && mode address
  | .adr false rd _ => decide (rd.toNat < 31 ∧ rd.toNat ≠ 30)
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. => true
  | .branchReg register returned => decide (register = 30 ∧ returned = true)
  | _ => SClean.PureForms.check value && SPromote.PureSound.supported value

def scalarRow (live out : List Nat) (value : Instr) : SClean.Demand.Row :=
  let needed := Local.needs (some value) out []
  ⟨0,0,live,out,needed.uses,needed.definitions,[]⟩

def scalarDemand (live out : List Nat) (value : Option Instr) : Bool :=
  match value with
  | none => true
  | some value => match SClean.Scalar.compile value SClean.PureForms.zeroValues with
    | none => true
    | some _ =>
      let row := scalarRow live out value
      decide (SClean.Demand.effects row value = some ⟨row.uses,row.definitions⟩)

def row (node : SClean.Demand.Row) : Bool :=
  let demand :=  Local.rowAt node.context node.index
  scalarDemand demand.sourceLive demand.sourceOut (Local.sourceOption node.index) &&
    scalarDemand demand.targetLive demand.targetOut (Local.targetOption node.index)

def site (index : Nat) : Bool :=
  let source := Local.sourceOption index
  let target := Local.targetOption index
  source.toList.all instruction && target.toList.all instruction &&
  match source,target with
  | none,none => true
  | none,some _ => false
  | some (.memory load size rt rn (.offset offset)),proposed =>
    (if rn = 6 then
      decide (size = .x ∧ offset.toNat%8 = 0 ∧ offset.toNat+8 ≤ 25904) &&
      (match proposed with
        | none => load
        | some (.memory _ _ _ base (.offset other)) => decide (base = 6 ∧ offset = other)
        | _ => false)
     else decide (SClean.Position.source index = .memory load size rt rn (.offset offset))) &&
    (if rt = 30 then decide (proposed = source) && decide (offset.toNat ∈ SClean.Links.proposal.links) else
      proposed.toList.all (fun value => match value with
        | .memory _ _ destination _ _ => decide (destination.toNat ≠ 30)
        | _ => false))
  | some (.memory ..),_ => false
  | some (.branch true _),some (.branch true _) => true
  | some (.branch true _),_ => false
  | some (.branchReg 30 true),some (.branchReg 30 true) => true
  | some (.branchReg ..),_ => false
  | some (.adr false _ _),some (.adr false _ _) => true
  | some (.adr false _ _),none => true
  | some (.branch false _),some (.branch false _) => true
  | some (.branchCond ..),some _ | some (.compareBranch ..),some _ | some (.testBranch ..),some _ => true
  | some old,proposed =>
    SPromote.PureSound.supported old && proposed.toList.all SPromote.PureSound.supported

def siteChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all (fun offset => site (64*chunk+offset))

def rowChunk (chunk : Nat) : Bool :=
  (SClean.Demand.proposal.rows[chunk]?.getD #[]).all row

#eval show IO Unit from do
  let failed := (Array.range 8985).filter (fun index => !site index)
  let rows := (Array.range 135).filter (fun index => !rowChunk index)
  IO.println s!"Safety operand forms failing: {failed.toList}; scalar demand chunks failing: {rows.toList}"
  for index in failed.take 10 do
    IO.println s!"{index}: {repr (Local.sourceOption index)} / {repr (Local.targetOption index)}"

end Forms
end STune.Split.Safety
