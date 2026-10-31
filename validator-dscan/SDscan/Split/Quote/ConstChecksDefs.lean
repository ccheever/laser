import SDscan.Split.Quote.ConstModel

/-! [inferred] Independent finite checks for the proposed constant origins.
Semantic interpretation and indirect-store protection are separate obligations.
-- @ref LLP 0002.003#34-producers — validate generated register and home tables before interpreting them.
-/
namespace SDscan.Split.Quote.ConstModel
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def row (i : Nat) : Option Registers := (model.rows[i/64]?.getD #[])[i%64]?.join

def noWriteback (instruction : Instr) : Bool := match instruction with
  | .memory _ _ _ _ (.pre _) | .memory _ _ _ _ (.post _) => false
  | _ => true

def carries (after wanted : Registers) : Bool := (List.range 31).all fun q =>
  q == 6 || match wanted[q]?.join with | none => true | some tag => after[q]?.join == some tag

def directStoreCheck (instruction : Instr) (regs : Registers) : Bool := match instruction with
  | .memory false size rt base (.offset off) =>
    if base == 6 then match homeAt model.homes off.toNat with
      | none => true
      | some tag => size == .x && read regs rt == some tag
    else true
  | _ => true

def pointCheck (i : Nat) : Bool := match row i with
  | none => true
  | some regs =>
    decide (regs.size = 31) && (regs[6]?.join == some (.pointer .frames 0)) &&
      noWriteback (Dead.code i) && directStoreCheck (Dead.code i) regs &&
      (Dead.next i).all (fun j => match row j with
        | none => false
        | some wanted => carries (transfer model.homes i (Dead.code i) regs) wanted)

def checkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => pointCheck (64*chunk+k)

def homeCheck : Bool := model.homes.toList.all (fun (offset,_) => decide (offset%8 = 0 ∧ offset+8 ≤ 25904)) &&
  decide (model.homes.toList.Pairwise (fun left right => left.1 ≠ right.1))

#eval show IO Unit from do
  IO.println s!"Constant-origin failed points: {(List.range 4359).filter (fun i => !pointCheck i)}"
  IO.println s!"Constant-origin home check: {homeCheck}"

end SDscan.Split.Quote.ConstModel
