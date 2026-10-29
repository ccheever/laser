import STune.Split.Control.Scalars
import STune.ValueSound

/-!
[inferred] The elaborator proposes a control liveness invariant over actual
call edges and all possible saved continuations. Every use of this untrusted
proposal is subsequently checked by the local symbolic replay.
-- @ref LLP 0002.003#34-producers — propose interprocedural control facts without a call-summary axiom.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

structure LiveProposal where
  calls : List Nat
  source : Array (Array (List Nat))
  target : Array (Array (List Nat))
  deriving Repr

local instance : Inhabited Instr := ⟨.branch false 0⟩

deriving instance ToExpr for LiveProposal

syntax (name := controlLiveSnapshot) "control_live%" : term
open Meta Elab Term in
@[term_elab controlLiveSnapshot] unsafe def elabControlLiveSnapshot : TermElab := fun _ _ => do
  let ty := mkApp (mkConst ``List [0]) (mkConst ``Arm64.Instr)
  let left ← evalExpr (List Instr) ty (mkApp (mkConst ``Image.intentions) (mkConst ``SClean.cleanImage))
  let right ← evalExpr (List Instr) ty (mkApp (mkConst ``Image.intentions) (mkConst ``tunedImage))
  let cert ← evalExpr Proposal (mkConst ``Proposal) (mkConst ``proposal)
  let left := left.toArray
  let right := right.toArray
  let calls := (List.range 6027).filter fun i => match left[i]! with | .branch true _ => true | _ => false
  let next := (Array.range 6027).map fun i => match left[i]! with
    | .branch true off => [(BitVec.ofNat 64 (4*i)+off).toNat/4]
    | .branchReg .. => calls.map (·+1)
    | instruction => Checker.next i instruction
  let effects := fun instruction => match instruction with
    | .branch true _ => ([],[30])
    | _ => (Checker.effects instruction).getD ([],[])
  let effectsLeft := left.map effects
  let effectsRight := (Array.range 6027).map fun i =>
    if (cert.widths[i/64]!)[i%64]! then effects right[(cert.points[i/64]!)[i%64]!]! else ([],[])
  let analyze := fun (rows : Array (List Nat × List Nat)) => Id.run do
    let mut live := Array.replicate 6027 ([] : List Nat)
    let mut changed := true
    let mut iteration := 0
    while changed && iteration < 10000 do
      changed := false
      iteration := iteration+1
      for k in [0:6027] do
        let i := 6026-k
        let after := (next[i]!).flatMap fun n => live[n]!
        let wanted := SPromote.Static.ordered ((rows[i]!).1 ++ after.filter (fun q => q ∉ (rows[i]!).2))
        if wanted != live[i]! then
          live := live.set! i wanted
          changed := true
    return live
  let source := analyze effectsLeft
  let target := analyze effectsRight
  let chunk := fun (rows : Array (List Nat)) => (Array.range 95).map (fun i => rows.extract (64*i) (64*(i+1)))
  return toExpr (LiveProposal.mk calls (chunk source) (chunk target))

def controlLive : LiveProposal := control_live%

def liveSource (index : Nat) : List Nat := (controlLive.source[index/64]?.getD #[])[index%64]?.getD []
def liveTarget (index : Nat) : List Nat := (controlLive.target[index/64]?.getD #[])[index%64]?.getD []

def realNext (index : Nat) : List Nat := match source index with
  | .branch true off => [(BitVec.ofNat 64 (4*index)+off).toNat/4]
  | .branchReg .. => controlLive.calls.map (·+1)
  | instruction => Checker.next index instruction

end STune.Split.Control
