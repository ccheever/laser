import SDscan.Split.Line.Startup.Guard

-- @ref LLP 0002.003#34-producers — certify the root exit corridor separately from scan-loop control.
namespace SDscan.Split.Line.Empty
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def corridor (i : Nat) : Prop := i ≤ 70 ∨ (918 ≤ i ∧ i ≤ 1062)
instance (i : Nat) : Decidable (corridor i) := inferInstanceAs (Decidable (_ ∨ _))
def allKeys : List Nat := List.range 96
def readClass : Instr → Bool
  | .memory true _ _ rn _ => decide (rn = 6)
  | _ => true
def noCall : Instr → Bool | .branch true _ => false | _ => true
def returnClass : Instr → Bool | .branchReg rn returned => decide (rn = 30 ∧ returned = true) | _ => true
def corridorCheck (i : Nat) : Bool := if corridor i then match codeAt i with
  | none => false
  | some instruction => readClass instruction && noCall instruction && returnClass instruction &&
      (effects instruction).1.all fun key => decide (key < 96)
  else true
theorem corridor_checked : (List.range 1063).all corridorCheck = true := by decide +kernel

def exitEdgesCheck (i : Nat) : Bool := if 918 ≤ i ∧ i < 1062 then match codeAt i with
  | none => false
  | some instruction => (successors demandData.calls i instruction).all fun j => decide (918 ≤ j ∧ j ≤ 1062)
  else true
theorem exit_edges_checked : (List.range 1063).all exitEdgesCheck = true := by decide +kernel

theorem corridor_facts (i : Nat) (inside : corridor i) (instruction : Instr) (actual : codeAt i = some instruction) :
    readClass instruction = true ∧ noCall instruction = true ∧ returnClass instruction = true ∧
      ∀ key ∈ (effects instruction).1, key ∈ allKeys := by
  have bound : i < 1063 := by rcases inside with left | right <;> omega
  have cert := List.all_eq_true.mp corridor_checked i (List.mem_range.mpr bound)
  simp only [corridorCheck,inside,↓reduceIte,actual,Bool.and_eq_true,List.all_eq_true] at cert
  exact ⟨cert.1.1.1,cert.1.1.2,cert.1.2,fun key member => List.mem_range.mpr (of_decide_eq_true (cert.2 key member))⟩

theorem exit_edge (i : Nat) (lower : 918 ≤ i) (upper : i < 1062) (instruction : Instr)
    (actual : codeAt i = some instruction) (j : Nat) (edge : j ∈ successors demandData.calls i instruction) :
    918 ≤ j ∧ j ≤ 1062 := by
  have cert := List.all_eq_true.mp exit_edges_checked i (List.mem_range.mpr (by omega))
  simp only [exitEdgesCheck,show 918 ≤ i ∧ i < 1062 from ⟨lower,upper⟩,↓reduceIte,actual] at cert
  exact of_decide_eq_true (List.all_eq_true.mp cert j edge)

theorem return_pin : codeAt 1062 = some (.branchReg 30 true) := by decide +kernel
end SDscan.Split.Line.Empty
