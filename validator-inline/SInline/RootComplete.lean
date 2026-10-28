import SInline.RootNormalDedent
import SInline.RootScanPost
import SInline.Composition

-- @ref LLP 0002.003#118-s4-the-route — all root stages share the existing joint relation and close from the scanner's single function-local refinement.
namespace SInline
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

 theorem root_indentation_of_scan (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) :
    RootReplay.IndentationScan :=
  RootIndentation.replay RootScan.calls scan
    (RootIndentation.Pop.replay_of_tail
      (RootIndentation.Pop.tail_of_normal RootScan.calls scan
        (RootIndentation.Normal.replay RootScan.calls scan)))

/-- One explicit function-local obligation remains. This is not the unconditional
    M3 headline and does not claim that the inline image is proved. -/
 theorem recipe_refines_of_scan (scan : S4Shape.Callee.ScanRefines inlineProgram inlineScan) :
    Refines lexerS3 inlineRecipeImage.toArtifact :=
  recipe_refines_of_indentation (root_indentation_of_scan scan)

#print axioms root_indentation_of_scan
#print axioms recipe_refines_of_scan
end SInline
