import SShape.Split.Memory.Macro00
import SShape.Split.Memory.RegionFrame

-- @ref LLP 0002.003#34-producers — quote and check the exact 15-to-8-word guarded newline region.
namespace SShape.Split.Memory.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Lean MacroData
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

syntax (name := memoryNewline) "memory_newline%" : term
open Meta Elab Term in
@[term_elab memoryNewline] unsafe def elabMemoryNewline : TermElab := fun _ _ => do
  let old ← (Array.range 15).mapM fun j =>
    evalExpr Instr (mkConst ``Instr) (mkApp (mkConst ``Certificate.source) (toExpr (76+j)))
  let new ← (List.range 8).mapM fun j =>
    evalExpr Instr (mkConst ``Instr) (mkApp (mkConst ``Certificate.target) (toExpr (76+j)))
  let paths := #[[76,77,78,79,87],
    [76,77,78,79,80,81,82,83,84,85,86,87],
    [76,77,78,79,80,81,82,83,84,85,86,87,88,89,90]]
  return toExpr (Data.mk 76 91 76 13 13 old new paths)

def data : Data := memory_newline%
def old (k : Nat) : List Instr := trace data k
def count (k : Nat) : Nat := if k == 0 then 2 else if k == 1 then 6 else 8
def new (k : Nat) : List Instr := data.target.take (count k)
def exit (k : Nat) : Nat := if k == 2 then 76 else 91
def clobbers : List Nat := [0,1,3,13,32]

def pointer (state : Arm64.State) : Addr := state.mem.readLE (state.x 6+19616) 8
def byteAddress (state : Arm64.State) : Addr := pointer state+state.x 13
def byte (state : Arm64.State) : Addr := (state.mem.readLE (byteAddress state) 1).setWidth 64
def guard (state : Arm64.State) : Bool := (state.x 13).ult (state.x 9)

def Condition (k : Nat) (state : Arm64.State) : Prop :=
  if k == 0 then guard state = false
  else if k == 1 then guard state = true ∧ byte state = 10
  else guard state = true ∧ byte state ≠ 10

def choice (state : Arm64.State) : Nat :=
  if guard state then if byte state == 10 then 1 else 2 else 0

def pin : Bool :=
  (List.range 15).all (fun j => decide (code data (76+j) = Certificate.source (76+j))) &&
  decide (Certificate.point 76 = 76 ∧ Certificate.point 91 = 84 ∧
    data.target = (List.range 8).map (fun j => Certificate.target (76+j)) ∧
    (Demand.row 76).defs = clobbers ∧ 76 ∈ (Demand.row 76).next ∧ 91 ∈ (Demand.row 76).next) &&
  data.source.all (RegionFrame.check clobbers) && data.target.all (RegionFrame.check clobbers) &&
  [76,91].all (fun i => decide (32 ∉ (Demand.row i).live) &&
    (Demand.row i).live.all (fun q => decide (q = 13 ∨ q ∉ clobbers))) &&
  (List.range 3).all (fun k =>
    decide (indices data k ≠ [] ∧ (indices data k).flatMap Certificate.emitted = new k) &&
    (indices data k).all (fun i => decide (76 ≤ i ∧ i < 91)))

theorem pinned : pin = true := by decide +kernel

theorem covered (state : Arm64.State) : choice state < 3 ∧ Condition (choice state) state := by
  unfold choice
  cases guarded : guard state <;> simp only [guarded,Bool.false_eq_true,↓reduceIte]
  · simp [Condition,guarded]
  · cases hit : byte state == 10 with
    | false =>
      simp only [hit,Bool.false_eq_true,↓reduceIte]
      have missed : byte state ≠ 10 := by simpa only [beq_eq_false_iff_ne] using hit
      exact ⟨by decide,by simpa [Condition,guarded] using missed⟩
    | true =>
      simp only [hit,↓reduceIte]
      have matched : byte state = 10 := beq_iff_eq.mp hit
      exact ⟨by decide,by simp [Condition,guarded,matched]⟩

end SShape.Split.Memory.Newline
