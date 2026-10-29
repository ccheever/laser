import STune.Split.Values.Demand
import SClean.PositionSound
import SClean.Demand
import SPromote.ProtectedMemory

/-!
[inferred] The clean source has direct aligned private words and unchanged
indirect accesses. These are literal constructor facts, with no memory oracle.
-- @ref LLP 0002.003#34-producers — transport actual read provenance through cleanup.
-/
namespace STune.Split.Values.SourceFacts
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shape (index : Nat) : Bool :=
  if SClean.Position.kept index then
    match SClean.Position.target (SClean.Position.point index) with
    | .memory _ size rt rn (.offset offset) =>
      if rn = 6 then decide (size = .x ∧ rt.toNat < 31 ∧ offset.toNat%8 = 0 ∧
        offset.toNat+8 ≤ 25904 ∧ (rt.toNat = 30 ∨ offset.toNat ∉ SPromote.Context.links))
      else decide (SClean.Position.source index = SClean.Position.target (SClean.Position.point index) ∧
        rt.toNat < 31 ∧ rn.toNat < 31 ∧ rt.toNat ≠ 30 ∧ size ≠ .q)
    | .memory .. => false
    | .branchReg register returned => decide (register = 30 ∧ returned = true ∧ SClean.Position.source index = .branchReg 30 true)
    | _ => true
  else true

def chunk (index : Nat) : Bool :=
  (Array.range (min 64 (8985-64*index))).all (fun offset => shape (64*index+offset))

def returnCheck (context : Nat) : Bool :=
  let frame := SClean.Demand.frame context
  (List.range (frame.stop-frame.entry)).all fun offset =>
    let index := frame.entry+offset
    if SClean.Position.source index = .branchReg 30 true then
      match frame.parent with
      | none => decide (nexts (SClean.Position.point index) = [] ∧ SClean.Position.point index < 1251)
      | some parent => decide (SClean.Position.point (parent.2+1) ∈ nexts (SClean.Position.point index))
    else true

theorem context_count : SClean.Demand.proposal.frames.size = 22 := by decide +kernel

theorem returns : (Array.range 22).all returnCheck = true := by decide +kernel

#eval show IO Unit from do
  let bad := (Array.range 8985).filter (fun index => !shape index)
  IO.println s!"Values clean-source memory shapes: failures {bad.toList}"
end STune.Split.Values.SourceFacts
