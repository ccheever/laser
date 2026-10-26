import S4V2R.V2.Assembly
import S4V2R.V2.Literal
import S4V2R.V2.MetadataLiteral
import S4V2R.Lite.Assembly
import S4V2R.Lite.Literal
import S4V2R.Lite.MetadataLiteral
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the exact conditional canonical claims and literal pins.
namespace S4V2R
open Validator Showcase.FragmentV1 Lower.FragmentV1

open Lean Meta Elab Command in
run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let checks := #[``recipe_lowering,``V2.lexer_recipe_refines,
    ``V2.recipe_compiles,``V2.lexer_shape_recipe_refines_of_rows,
    ``V2.shapeRecipeImage_eq,``V2.shapeRecipeImage_words_literal,``V2.shapeRecipeImage_wordCount,
    ``V2.shapeRecipeImage_entryOffset_literal,``V2.shapeRecipeImage_codeWords_literal,
    ``V2.shapeRecipeImage_codeBitmap_literal,``V2.shapeRecipeImage_poolOffsets_literal,
    ``V2.shapeRecipeImage_frameBytes_literal,``V2.shapeRecipeImage_frameAlign_literal,
    ``Lite.Stage.validated,``Lite.Stage.allocation_checked,``Lite.Stage.preparations,
    ``Lite.entry_transport,``Lite.substitution_and_composition,``Lite.program_contract,
    ``Lite.recipe_compiles,``Lite.lexer_lite_recipe_refines_of_rows,
    ``Lite.liteRecipeImage_eq,``Lite.liteRecipeImage_words_literal,``Lite.liteRecipeImage_wordCount,
    ``Lite.liteRecipeImage_entryOffset_literal,``Lite.liteRecipeImage_codeWords_literal,
    ``Lite.liteRecipeImage_codeBitmap_literal,``Lite.liteRecipeImage_poolOffsets_literal,
    ``Lite.liteRecipeImage_frameBytes_literal,``Lite.liteRecipeImage_frameAlign_literal]
  for name in checks do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do
      throwError "{name}: nonstandard axiom or admission {axioms.toList}"
  liftTermElabM do
    let shapeExpected ← Elab.Term.elabType (← `(S4Shape.V2.SemanticRows →
      Refines lexerS3 V2.shapeRecipeImage.toArtifact))
    let shapeActual ← inferType (mkConst ``V2.lexer_shape_recipe_refines_of_rows)
    unless ← isDefEq shapeActual shapeExpected do throwError "V2 recipe headline type changed"
    let liteExpected ← Elab.Term.elabType (← `(∀ (_ : S4Shape.Callee.Lite.ScanRows)
      (R : S4Shape.Callee.RootRelated S4Shape.Callee.Lite.program LaserFragment.fn_935),
      S4Shape.Callee.Lite.RootRows R → Refines lexerS3 Lite.liteRecipeImage.toArtifact))
    let liteActual ← inferType (mkConst ``Lite.lexer_lite_recipe_refines_of_rows)
    unless ← isDefEq liteActual liteExpected do throwError "V2-lite recipe headline type changed"
  logInfo m!"V2R: {checks.size} audited proof cones; two exact canonical headline types; zero admissions."

#print axioms V2.lexer_shape_recipe_refines_of_rows
#print axioms Lite.lexer_lite_recipe_refines_of_rows
end S4V2R
