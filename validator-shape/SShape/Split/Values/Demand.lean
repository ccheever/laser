import SShape.Split.Values.Predicates
import STune.Split.Values.Proof

/-!
[inferred] Liveness follows the hardware BL and RET edges, including the
callee's real instructions. The snapshot is proposed data; Checks rederives
its instruction effects, edge shapes, and predecessor obligations.
-- @ref LLP 0002.003#34-producers — validate interprocedural demand rather than assuming call clobbers.
-/
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure DemandRow where
  live : List Nat
  next : List Nat
  uses : List Nat
  defs : List Nat
  deriving Repr, Inhabited

deriving instance ToExpr for DemandRow

syntax (name := shapeValuesDemand) "shape_values_demand%" : term
open Meta Elab Term in
@[term_elab shapeValuesDemand] unsafe def elabShapeValuesDemand : TermElab := fun _ _ => do
  let json ← IO.ofExcept (Json.parse (← IO.FS.readFile "raw/values/demand.json"))
  let rows ← (← IO.ofExcept json.getArr?).mapM fun row => do
    return DemandRow.mk (← IO.ofExcept (row.getObjValAs? (List Nat) "live"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "next"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "uses"))
      (← IO.ofExcept (row.getObjValAs? (List Nat) "defs"))
  let chunks := (Array.range ((rows.size+63)/64)).map fun b => rows.extract (64*b) (64*(b+1))
  return toExpr chunks

def demands : Array (Array DemandRow) := shape_values_demand%
def demand (index : Nat) : DemandRow := (demands[index/64]?.getD #[])[index%64]?.getD default

def exitLive : List Nat := [0,1,2,6,19,20,21,22,23,24,25,26,27,28,30]

def special (i : Nat) : Bool := decide (76 ≤ i ∧ i < 91) || (Certificate.macroAt i).isSome

def hardwareEffects (instruction : Instr) : Option (List Nat × List Nat) :=
  match instruction with | .branch true _ => some ([],[30]) | _ => STune.Checker.effects instruction

def directNext (index : Nat) (instruction : Instr) : List Nat :=
  let dest := fun off : Addr => (BitVec.ofNat 64 (4*index)+off).toNat/4
  match instruction with
  | .branch _ off => [dest off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [index+1,dest off]
  | .branchReg .. => []
  | _ => if index+1 < 4419 then [index+1] else []

def siteCheck (index : Nat) : Bool :=
  let row := demand index
  decide (hardwareEffects (Certificate.source index) = some (row.uses,row.defs)) &&
  STune.Split.Values.instructionForm (Certificate.source index) &&
  row.live.all (fun q => decide (q < 33)) &&
  Checker.subset row.uses row.live &&
  row.next.all (fun j => decide (j < 4419)) &&
  (match Certificate.source index with
   | .branchReg .. => true
   | instruction => decide (row.next = directNext index instruction)) &&
  (if row.next.isEmpty then Checker.subset (exitLive.filter (fun q => q ∉ row.defs)) row.live
   else row.next.all (fun j => Checker.subset ((demand j).live.filter (fun q => q ∉ row.defs)) row.live)) &&
  (if special index then true else
    decide ((Certificate.row index).width = true ∧
      Certificate.emitted index = [Checker.relocated index]))

def siteChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4419-64*chunk))).all (fun j => siteCheck (64*chunk+j))

def candidateShape (old proposed : Instr) : Bool :=
  match proposed with
  | .memory load size _ _ _ => match old with
    | .memory other width _ _ _ => decide (load = other ∧ size = width)
    | _ => false
  | .branchReg .. => decide (old = .branchReg 30 true)
  | _ => true

def oldReturnCheck (index : Nat) : Bool :=
  (STune.Certificate.selected index).toList.all (candidateShape (STune.Certificate.source index)) &&
  (if STune.Certificate.kept index && decide (STune.Certificate.source index = .branchReg 30 true) then
    (STune.Split.Values.nexts index).all (fun next =>
      decide (STune.Certificate.point next ∈ (demand (STune.Certificate.point index)).next)) &&
    (if index < 1251 then decide ((demand (STune.Certificate.point index)).next = []) else true)
  else true)

def oldReturnChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (6027-64*chunk))).all (fun j => oldReturnCheck (64*chunk+j))

#eval show IO Unit from do
  IO.println s!"Value demand sites failing: {((List.range 4419).filter (fun i => !siteCheck i))}"
  IO.println s!"Old monitor sites failing: {((List.range 6027).filter (fun i => !oldReturnCheck i))}"

end SShape.Split.Values
