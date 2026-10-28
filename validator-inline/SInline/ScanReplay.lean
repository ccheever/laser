import SInline.ScanLoop
import SInline.RootComplete
import S4Shape.V2.ScanMemory.Frozen

-- @ref LLP 0002.003#118-s4-the-route — expose exactly the three actual token routes needed by canonical lowering and the completed root transport.
namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem scan_refines_of_routes (rows : ScanRows.Rows) : S4Shape.Callee.ScanRefines inlineProgram inlineScan := by
  intro af av c d pre entries same contract pools
  obtain ⟨o,afEq,avEq,frozenEq,originFrame⟩ := ScanRelation.origins af av c d pre entries same contract pools
  obtain ⟨h,prefix_⟩ := ScanInitialization.initialization o d originFrame entries.variantReady
  obtain ⟨f,v,tail_,finish⟩ := ScanLoop.loop_result rows o d originFrame entries.variantReady.live h
  have path := prefix_.trans tail_
  obtain ⟨code,restF,restV,todoF,todoV⟩ := finish.returns
  have frozenPath := path.frozen
  rw [frozenEq,afEq] at frozenPath
  have variantPath := path.variant
  rw [avEq] at variantPath
  have effectF := finish.frozenEffect
  have effectV := finish.variantEffect
  have writes := S4Shape.V2.ScanMemory.scan_writes_eq o.ready o.inputs
  rw [←writes,frozenEq,afEq] at effectF effectV
  have memory := finish.memory
  rw [afEq] at memory
  refine ⟨[u32 code],f,v,frozenPath.count,variantPath.count,
    .returned frozenPath.steps todoF frozenPath.callers rfl,
    .returned variantPath.steps todoV variantPath.callers rfl,
    frozenPath.safe,variantPath.safe,frozenPath.immutable,variantPath.immutable,
    memory,finish.formals,?_,effectF,effectV⟩
  exact S4Shape.caller_cells_equal entries effectF effectV finish.formals

/-- This explicitly conditional theorem does not discharge the inline token routes. -/
theorem recipe_refines_of_routes (rows : ScanRows.Rows) : Refines lexerS3 inlineRecipeImage.toArtifact :=
  recipe_refines_of_scan (scan_refines_of_routes rows)

#print axioms scan_refines_of_routes
#print axioms recipe_refines_of_routes
end SInline
