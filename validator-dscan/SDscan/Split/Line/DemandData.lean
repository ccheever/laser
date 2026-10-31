import SDscan.Split.Line.Setup
import SPromote.Static

/-! [inferred] Interprocedural live demand is a proposed finite invariant.
Checks in DemandChecks validate uses and every CFG successor. Vector registers
are distinct keys, and RET edges include every actual caller continuation.
-- @ref LLP 0002.003#34-producers — quote analysis results, then check their constraints in the kernel.
-/
namespace SDscan.Split.Line
open Validator Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def gpKey (r : Reg) : List Nat := if r.toNat < 31 then [r.toNat] else []
def vecKey (r : Reg) : Nat := 64+r.toNat
def opKeys : Operand → List Nat
  | .imm _ => []
  | .shifted r .. | .extended r .. => gpKey r
def addrKeys : Address → List Nat
  | .reg r .. => gpKey r
  | _ => []

def effects (instruction : Instr) : List Nat × List Nat :=
  match instruction with
  | .branch false _ => ([],[])
  | .branch true _ => ([],[30])
  | .memory load size d r mode =>
      (gpKey r ++ addrKeys mode ++ if load then [] else if size == .q then [vecKey d] else gpKey d,
        if load then if size == .q then [vecKey d] else gpKey d else [])
  | .vecMovi d .. => ([],[vecKey d])
  | .vecCompare _ d r m => ([vecKey r] ++ m.toList.map vecKey,[vecKey d])
  | .vecLogical _ d r m => ([vecKey r,vecKey m],[vecKey d])
  | .vecShrn d r _ | .vecShift _ _ d r _ | .vecReduce _ d r => ([vecKey r],[vecKey d])
  | .vecToGP _ _ d r _ => ([vecKey r],gpKey d)
  | _ => match SPromote.Static.effects instruction with
    | some summary => (summary.uses,summary.definitions)
    | none => (List.range 96,[])

def exitLive : List Nat := [0,1,2,6,18,19,20,21,22,23,24,25,26,27,28,29,30,
  72,73,74,75,76,77,78,79]

def successors (calls : List Nat) (index : Nat) (instruction : Instr) : List Nat :=
  let target := fun off : Addr => (BitVec.ofNat 64 (4*index)+off).toNat/4
  match instruction with
  | .branch _ off => [target off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [index+1,target off]
  | .branchReg .. => 4423::calls.map (·+1)
  | _ => [index+1]

structure DemandData where
  calls : List Nat
  code : Array (Array (Option Instr))
  rows : Array (Array (List Nat))
  deriving Repr
deriving instance ToExpr for DemandData

def contextWords : List (BitVec 32) := (before 3).words

syntax (name := lineDemand) "line_demand%" : term
open Meta Elab Term in
@[term_elab lineDemand] unsafe def elabLineDemand : TermElab := fun _ _ => do
  let words ← evalExpr (List (BitVec 32)) (mkApp (mkConst ``List [0]) (mkApp (mkConst ``BitVec) (toExpr (32 : Nat))))
    (mkConst ``contextWords)
  let code := (words.take 4423).toArray.map Arm64.decode
  let calls := (List.range 4423).filter fun i => match code[i]! with
    | some (.branch true _) => true
    | _ => false
  let next := (Array.range 4423).map fun i => match code[i]! with
    | some instruction => successors calls i instruction
    | none => []
  let summaries := code.map fun i => i.map effects |>.getD ([],[])
  let mut live := Array.replicate 4424 ([] : List Nat)
  live := live.set! 4423 exitLive
  let mut changed := true
  let mut rounds : Nat := 0
  while changed && rounds < 10000 do
    changed := false
    rounds := rounds+1
    for k in [:4423] do
      let i := 4422-k
      let outgoing := (next[i]!).flatMap fun n => live[n]!
      let row := summaries[i]!
      let wanted := SPromote.Static.ordered (row.1 ++ outgoing.filter (fun q => q ∉ row.2))
      if wanted != live[i]! then
        live := live.set! i wanted
        changed := true
  logInfo m!"Line demand proposal: {rounds} rounds, {calls.length} calls, live(84)={live[84]!}"
  let codeChunks := (Array.range 70).map fun b => code.extract (64*b) (64*(b+1))
  let liveChunks := (Array.range 70).map fun b => live.extract (64*b) (64*(b+1))
  return toExpr (DemandData.mk calls codeChunks liveChunks)

def demandData : DemandData := line_demand%
def codeAt (index : Nat) : Option Instr := (demandData.code[index/64]?.getD #[])[index%64]?.getD none
def live (index : Nat) : List Nat := (demandData.rows[index/64]?.getD #[])[index%64]?.getD []

def demandCheck (index : Nat) : Bool :=
  decide (codeAt index = Arm64.decode (WordTransport.wordAt 3 index)) &&
  match codeAt index with
  | none => true
  | some instruction =>
    (effects instruction).1.all (live index).contains &&
    (successors demandData.calls index instruction).all (fun next => decide (next ≤ 4423) &&
      ((live next).filter (fun key => key ∉ (effects instruction).2)).all (live index).contains) &&
    (match instruction with | .branch true _ => demandData.calls.contains index | _ => true)

def demandChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4423-64*chunk))).all (fun i => demandCheck (64*chunk+i))

end SDscan.Split.Line
