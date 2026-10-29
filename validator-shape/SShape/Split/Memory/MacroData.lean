import SShape.Split.Memory.Demand
import Std.Tactic.BVDecide

/-! [inferred] Quote only the five small source/target code regions and a
finite set of candidate paths. The propositions below check the quoted code;
the path proofs quantify over every 64-bit operand, including non-bytes.
-- @ref LLP 0002.003#34-producers — literal path proposals are rechecked against actual ISA execution.
-/
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Data where
  start : Nat
  stop : Nat
  targetStart : Nat
  src : Nat
  dst : Nat
  source : Array Instr
  target : List Instr
  paths : Array (List Nat)

deriving instance ToExpr for Data

def samples : Array Nat := #[0,48,58,65,91,95,96,97,123]
def lower : Array Nat := samples
def upper : Array Nat := #[47,57,64,90,94,95,96,122,18446744073709551615]

def Interval (k : Nat) (x : Addr) : Prop :=
  (BitVec.ofNat 64 (lower[k]?.getD 0)).ule x = true ∧
  x.ule (BitVec.ofNat 64 (upper[k]?.getD 0)) = true

syntax (name := memoryMacroData) "memory_macro_data%" num : term
open Meta Elab Term in
@[term_elab memoryMacroData] unsafe def elabMemoryMacroData : TermElab := fun stx _ => do
  let n := stx[1].isNatLit?.getD 0
  let p ← evalExpr Certificate.Proposal (mkConst ``Certificate.Proposal) (mkConst ``Certificate.proposal)
  let m : Certificate.Macro := p.macros[n]?.getD default
  let old ← (Array.range (m.stop-m.start)).mapM fun j =>
    evalExpr Instr (mkConst ``Instr) (mkApp (mkConst ``Certificate.source) (toExpr (m.start+j)))
  let new ← (List.range (m.targetStop-m.targetStart)).mapM fun j =>
    evalExpr Instr (mkConst ``Instr) (mkApp (mkConst ``Certificate.target) (toExpr (m.targetStart+j)))
  let mut paths := #[]
  for byte in samples do
    let mut state : Arm64.State := PureCases.initial m.start m.src byte
    let mut path := []
    for _ in [:m.stop-m.start+1] do
      if state.pc == BitVec.ofNat 64 (4*m.stop) then break
      let i := state.pc.toNat/4
      if i < m.start || i ≥ m.stop then throwError "macro path left its region"
      path := path ++ [i]
      state := Arm64.exec (old[i-m.start]?.getD (.branch false 0)) state
    if state.pc != BitVec.ofNat 64 (4*m.stop) then throwError "macro path did not terminate"
    paths := paths.push path
  return toExpr (Data.mk m.start m.stop m.targetStart m.src m.dst old new paths)

def macro0 : Data := memory_macro_data% 0
def macro1 : Data := memory_macro_data% 1
def macro2 : Data := memory_macro_data% 2
def macro3 : Data := memory_macro_data% 3

def code (m : Data) (i : Nat) : Instr := m.source[i-m.start]?.getD (.branch false 0)
def indices (m : Data) (k : Nat) : List Nat := m.paths[k]?.getD []
def trace (m : Data) (k : Nat) : List Instr := (indices m k).map (code m)

def At (m : Data) (base : Addr) : List Nat → FragmentV1Machine.State → Prop
  | [],_ => True
  | i::rest,state => state.machine.pc = base+BitVec.ofNat 64 (4*i) ∧
      At m base rest (Word.exec (code m i) state)

def pin (m : Data) : Bool :=
  (List.range (m.stop-m.start)).all (fun j =>
    decide (code m (m.start+j) = Certificate.source (m.start+j))) &&
  decide (m.target = Certificate.emitted m.start) &&
  (List.range (m.stop-m.start-1)).all (fun j => decide (Certificate.emitted (m.start+j+1) = [])) &&
  m.paths.all (fun path => decide (path ≠ [] ∧ path.head? = some m.start) &&
    path.all (fun i => decide (m.start ≤ i ∧ i < m.stop)) &&
    (path.drop 1).all (fun i => decide (i ≠ m.start)))

theorem pin0 : pin macro0 = true := by decide +kernel
theorem pin1 : pin macro1 = true := by decide +kernel
theorem pin2 : pin macro2 = true := by decide +kernel
theorem pin3 : pin macro3 = true := by decide +kernel

end SShape.Split.Memory.MacroData
