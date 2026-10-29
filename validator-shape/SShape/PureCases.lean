import SShape.ScalarLemmas

/-! [inferred] Execute the actual fixed ISA for every byte at each pure CFG.
Known-input checks ensure each encountered use follows the byte or a local
write. These finite facts still need a universal interpretation theorem and
actual byte provenance; those remain row work, not implicit assumptions.
-- @ref LLP 0002.003#34-producers — replay per-site semantics in Lean.
-/
namespace SShape.PureCases
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure Result where
  state : Arm64.State
  known : List Nat
  written : List Nat

/-- Restrict the test interpreter to scalar/branch forms in the four macros.
No memory, calls, return, PC-relative data, SP write or hidden effect is allowed. -/
def eligible : Instr → Bool
  | .addSub _ _ flags rd rn _ => decide (rn.toNat < 31 ∧ (rd.toNat < 31 ∨ flags = true))
  | .logical .. | .moveWide .. | .bitfield .. | .select .. => true
  | .branch false .. | .branchCond .. | .compareBranch .. => true
  | _ => false

def run (code : Nat → Instr) (first last : Nat) : Nat → Arm64.State → List Nat → List Nat → Option Result
  | 0,state,known,written =>
    if state.pc == BitVec.ofNat 64 (4*last) then some ⟨state,known,written⟩ else none
  | fuel+1,state,known,written => do
    if state.pc == BitVec.ofNat 64 (4*last) then return ⟨state,known,written⟩
    let index := state.pc.toNat/4
    if !(decide (first ≤ index ∧ index < last ∧ state.pc.toNat%4 = 0)) then none else do
      let instruction := code index
      if !eligible instruction then none else do
        let (uses,defs) ← STune.Checker.effects instruction
        if !Checker.subset uses known then none else
          run code first last fuel (Arm64.exec instruction state) (defs++known) (defs++written)

def initial (pc src byte : Nat) : Arm64.State := {
  pc := BitVec.ofNat 64 (4*pc)
  x := fun r => if r.val == src then BitVec.ofNat 64 byte else 0 }

def unchanged (r : Nat) (result : Result) : Bool := !result.written.contains r

def one (m : Macro) (byte : Nat) : Bool :=
  match run source m.start m.stop (m.stop-m.start+1) (initial m.start m.src byte) [m.src] [],
      run target m.targetStart m.targetStop (m.targetStop-m.targetStart+1)
        (initial m.targetStart m.src byte) [m.src] [] with
  | some old,some new =>
    (row m.stop).live.all (fun r =>
      if h : r < 31 then
        old.state.x ⟨r,h⟩ == new.state.x ⟨r,h⟩ &&
          (decide (r = m.src) || (old.known.contains r && new.known.contains r) ||
            (unchanged r old && unchanged r new))
      else false)
  | _,_ => false

def check (index : Nat) : Bool := match proposal.macros[index]? with
  | none => false
  | some m =>
    decide (m.start < m.stop ∧ m.stop < 4419 ∧ m.src < 31 ∧ m.dst < 31 ∧ m.tmp < 31 ∧
      m.targetStart = point m.start ∧ m.targetStop = point m.stop ∧
      m.targetStart < m.targetStop ∧ m.targetStop ≤ 4359) &&
      (List.range 256).all (one m)

end SShape.PureCases
