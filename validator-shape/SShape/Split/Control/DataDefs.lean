import SShape.Run
import SShape.MacroChecks
import STune.Split.Control.Scalars
import SPromote.ScalarFrame

/-! [inferred] Quote an interprocedural live-demand proposal, then validate
its uses and carried demands separately. Calls are actual branches, and
returns range over actual saved continuations. Whole macros are boundaries.
-- @ref LLP 0002.003#34-producers — untrusted liveness chooses an invariant, never proves it.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure LiveData where
  calls : List Nat
  rows : Array (Array (List Nat))
  deriving Repr

local instance : Inhabited Arm64.Instr := ⟨.branch false 0⟩

deriving instance ToExpr for LiveData

def macroEntry (index : Nat) : Option Certificate.Macro := proposal.macros.find? (fun m => m.start == index)

def realNext (calls : List Nat) (index : Nat) : List Nat :=
  if index = 76 then [80,91]
  else if index = 80 then [88,91]
  else if index = 88 then [76]
  else match macroEntry index with
  | some m => [m.stop]
  | none => match Certificate.source index with
    | .branch true off => [(BitVec.ofNat 64 (4*index)+off).toNat/4]
    | .branchReg .. => calls.map (·+1)
    | instruction => Checker.next index instruction

def dataKey (q : Nat) : Bool := decide (q < 30 ∨ q = 32)

def actualEffects (index : Nat) : List Nat × List Nat :=
  if index = 76 then ([13,9],[3,32])
  else if index = 80 then ([6,13],[0,1,3,32])
  else if index = 88 then ([13],[0,13])
  else match macroEntry index with
  | some m => ([m.src],[m.dst,17,32] ++ if m.start = 3934 then [5] else [])
  | none => match Certificate.source index with
    | .branch true _ => ([],[30])
    | instruction => (STune.Checker.effects instruction).getD ([],[])

end SShape.Split.Control
