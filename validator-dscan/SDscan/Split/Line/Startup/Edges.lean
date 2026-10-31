import SDscan.Split.Line.Startup.Trace

-- @ref LLP 0002.003#34-producers — check the startup control barrier and direct reads without evaluating a whole trace.
namespace SDscan.Split.Line.Startup
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def edgeCheck (i : Nat) : Bool := match codeAt i with
  | none => false
  | some instruction => (successors demandData.calls i instruction).all fun j =>
    decide ((i < j ∧ j ≤ 76) ∨ (i = 70 ∧ j = 918))
def crossCheck (i : Nat) : Bool := match codeAt i with
  | none => false
  | some instruction => (next i instruction).all fun j => !decide (47 ≤ j) || decide (46 ≤ i)
def frameLineCheck (i : Nat) : Bool := if 47 ≤ i then match codeAt i with
  | some (.memory false _ _ 6 (.offset off)) => decide (off ≠ 19008)
  | _ => true
  else true
def readCheck (i : Nat) : Bool := match codeAt i with
  | some (.memory true _ _ rn _) => decide (rn = 6)
  | _ => true

theorem edges_checked : (List.range 76).all edgeCheck = true := by decide +kernel
theorem cross_checked : (List.range 76).all crossCheck = true := by decide +kernel
theorem line_frames_checked : (List.range 76).all frameLineCheck = true := by decide +kernel
theorem reads_checked : (List.range 76).all readCheck = true := by decide +kernel
theorem line_zero_mask : rootAt (row 46) 0 = 8 := by decide +kernel
theorem length_at_guard : rootAt (rootRow 70) 9 = 1 := by decide +kernel
theorem zero_store_pin : codeAt 46 = some (.memory false .x 0 6 (.offset 19008)) := by decide +kernel
theorem guard_pin : codeAt 70 = some (.branchCond 2 3392) := by decide +kernel

end SDscan.Split.Line.Startup
