import SPromote.ScopedStatementRows

/-!
[inferred] The sole named constant load is identified through the frozen
resolved source nodes, so its machine coordinate can retain pool provenance.
-- @ref LLP 0002.003#34-producers — connect source descriptor provenance to the real pool-read site.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def poolNodeCheck : Bool := SInline.inlineRecipeImage.nodes.all (fun node =>
  match node.source with
  | .statement (.load _ "$threshold" _ field _) =>
    decide (node.function = "threshold_digit" ∧ node.code.startByte+4*node.code.wordLength = 19992 ∧ field = "value")
  | _ => true)

def poolHomeCheck : Bool := SInline.inlineRecipeImage.allocation.frames.all (fun frame =>
  if frame.function == "threshold_digit" then
    frame.homes.all (fun home => decide ((S4Homes.R3.writeHomeCode frame home).length = 1))
  else true)

set_option maxHeartbeats 0 in
theorem pool_nodes_checked : poolNodeCheck = true := by decide +kernel

set_option maxHeartbeats 0 in
theorem pool_homes_checked : poolHomeCheck = true := by decide +kernel

theorem pool_node (node : NodeBoundary) (member : node ∈ SInline.inlineRecipeImage.nodes)
    (destination : Name) (index : Expr) (field : Name) (check : Check)
    (actual : node.source = .statement (.load destination "$threshold" index field check)) :
    node.function = "threshold_digit" ∧ node.code.startByte+4*node.code.wordLength = 19992 ∧ field = "value" := by
  have accepted := List.all_eq_true.mp pool_nodes_checked node member
  rw [actual] at accepted
  exact of_decide_eq_true accepted

theorem pool_home (frame : FunctionFrame) (member : frame ∈ SInline.inlineRecipeImage.allocation.frames)
    (function : frame.function = "threshold_digit") (home : Home) (present : home ∈ frame.homes) :
    (S4Homes.R3.writeHomeCode frame home).length = 1 := by
  have accepted := List.all_eq_true.mp pool_homes_checked frame member
  rw [function] at accepted
  simp only [beq_self_eq_true,↓reduceIte] at accepted
  exact of_decide_eq_true (List.all_eq_true.mp accepted home present)

#print axioms pool_node
#print axioms pool_home
end SClean.Split.Values
