import STune.Certificate

/-!
[inferred] Recompute complete coordinate, instruction-family, register-effect,
access-shape and abstract demand facts. The separate symbolic checker refines
local value facts; universal machine soundness is an explicit remaining row.
-- @ref LLP 0002.003#34-producers — no per-site Python result is assumed.
-/
namespace STune.Checker
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def effects (instruction : Instr) : Option (List Nat × List Nat) := do
  let found ← SPromote.Static.effects instruction
  return (found.uses.filter (· < 34),found.definitions.filter (· < 34))

def next (index : Nat) (instruction : Instr) : List Nat :=
  let destination := fun off : Addr => (BitVec.ofNat 64 (4*index)+off).toNat/4
  match instruction with
  | .branch false off => [destination off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off => [index+1,destination off]
  | .branchReg .. => []
  | _ => if index+1 < 6027 then [index+1] else []

def control (index : Nat) : Bool :=
  let proposed := selected index
  let old := source index
  match old,proposed with
  | .branch link off,some (.branch other new) => decide (link = other ∧ new = displacement index off)
  | .branchCond cond off,some (.branchCond other new) => decide (cond = other ∧ new = displacement index off)
  | .compareBranch w nonzero _ off,some (.compareBranch other nz _ new) =>
    decide (w = other ∧ nonzero = nz ∧ new = displacement index off)
  | .compareBranch _ _ _ off,some (.branchCond _ new) => decide (new = displacement index off)
  | .testBranch nonzero _ bit off,some (.testBranch nz _ other new) =>
    decide (nonzero = nz ∧ bit = other ∧ new = displacement index off)
  | .branchReg rn ret,some (.branchReg other same) => decide (rn = other ∧ ret = same)
  | .adr false _ off,some (.adr false _ new) => decide (new = displacement index off)
  | .adr false ..,none => true
  | .branch ..,_ | .branchCond ..,_ | .compareBranch ..,_ | .testBranch ..,_ | .branchReg ..,_ | .adr ..,_ => false
  | _,_ => true

/-- Memory writes and control cannot disappear. Reads may disappear, but no
new read, width, store or writeback mode can be invented by the proposal. -/
def accessShape (index : Nat) : Bool :=
  match source index,selected index with
  | .memory load size _ _ (.offset _),some (.memory other width _ _ mode) =>
    decide (load = other ∧ size = width) && match mode with | .offset _ | .reg .. => true | _ => false
  | .memory true _ _ _ (.offset _),none => true
  | .memory ..,_ => false
  | _,some (.memory ..) => false
  | _,_ => true

def scalarShape (index : Nat) : Bool :=
  let eligible := fun instruction : Instr =>
    SPromote.PureSound.supported instruction || match instruction with
    | .memory .. | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. | .adr false .. => true
    | _ => false
  eligible (source index) && (selected index).toList.all eligible

def subset (left right : List Nat) : Bool := left.all (fun r => decide (r ∈ right))

def exitLive : List Nat := [0,1,2,6,19,20,21,22,23,24,25,26,27,28,30]

def demand (uses definitions live successors : List Nat) (targetSide : Bool) : Bool :=
  subset uses live && (if successors.isEmpty then subset (exitLive.filter (fun r => r ∉ definitions)) live
    else successors.all (fun index => subset
      ((if targetSide then (row index).targetLive else (row index).sourceLive).filter (fun r => r ∉ definitions)) live))

def targetFlow (index : Nat) : Bool :=
  let old := (row index).targetNext
  match selected index with
  | none => decide (old = (if index+1 < 6027 then [index+1] else []))
  | some (.branch false off) => old.length == 1 && old.all (fun destination =>
      decide (4*point destination = (BitVec.ofNat 64 (4*point index)+off).toNat))
  | some (.branchCond _ off) | some (.compareBranch _ _ _ off) | some (.testBranch _ _ _ off) =>
      old.length == 2 && decide (old.head? = some (index+1)) && decide
        (4*point (old[1]?.getD 6027) = (BitVec.ofNat 64 (4*point index)+off).toNat)
  | some (.branchReg ..) => old.isEmpty
  | _ => decide (old = (if index+1 < 6027 then [index+1] else []))

def check (index : Nat) : Bool :=
  let proposed := row index
  decide (proposed.index = index ∧ proposed.point = point index ∧ proposed.kept = kept index) &&
  decide (point index ≤ 4419 ∧ point (index+1) = point index+(if kept index then 1 else 0)) &&
  (!kept index || decide (point index < 4419)) &&
  decide (effects (source index) = some (proposed.sourceUses,proposed.sourceDefs)) &&
  decide (((selected index).map effects).getD (some ([],[])) = some (proposed.targetUses,proposed.targetDefs)) &&
  decide (proposed.sourceNext = next index (source index)) &&
  control index && accessShape index && scalarShape index && targetFlow index &&
  proposed.sourceNext.all (fun i => decide (i < 6027)) && proposed.targetNext.all (fun i => decide (i < 6027)) &&
  demand proposed.sourceUses proposed.sourceDefs proposed.sourceLive proposed.sourceNext false &&
  demand proposed.targetUses proposed.targetDefs proposed.targetLive proposed.targetNext true

def chunk (index : Nat) : Bool := (Array.range (min 64 (6027-64*index))).all (fun offset => check (64*index+offset))

def internal (instruction : Instr) : Bool := match instruction with
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

def block (index : Nat) : Bool :=
  match proposal.blocks[index]? with
  | none => false
  | some b =>
    decide (b.start < b.stop ∧ b.stop ≤ 6027) &&
      decide (b.start = if index = 0 then 0 else (proposal.blocks[index-1]?.getD default).stop) &&
      (if index+1 = proposal.blocks.size then decide (b.stop = 6027) else true) &&
      (List.range (b.stop-b.start-1)).all (fun offset => internal (source (b.start+offset))) &&
      (List.range (b.stop-b.start)).all (fun offset =>
        match source (b.start+offset) with
        | .branch true off =>
          let destination := (BitVec.ofNat 64 (4*(b.start+offset))+off).toNat/4
          match proposal.blocks.find? (fun callee => callee.start == destination) with
          | some callee => callee.claims.isEmpty && !callee.flagsEqual
          | none => false
        | _ => true)

#eval show IO Unit from do
  let failed := (Array.range 6027).filter (fun index => !check index)
  IO.println s!"Typed recipe certificate: 6027 sites; failed {failed.toList}"
  IO.FS.writeFile "raw/tune/checker-result.json"
    (Lean.Json.mkObj [("sites",Lean.toJson (6027 : Nat)),("failed",Lean.toJson failed.toList)]).pretty

end STune.Checker
