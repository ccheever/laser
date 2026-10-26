import S4Homes.Recipe.DeployedImage
import Validator.Lower.FragmentV1Encode.Export

/-!
[observed] R1 proves that the actual headline image equals its checked snapshot.
[inferred] Runtime equality is additional deployment evidence; the literal
modules independently kernel-check the exact words and metadata.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — export the actual S4 recipe headline image.
-/
open Validator Validator.Lower.FragmentV1
open Validator.Lower.FragmentV1.S4Homes.Recipe

def main (args : List String) : IO Unit := do
  let root : System.FilePath := args.headD ".."
  let image := Validator.Lower.FragmentV1.S4Homes.Recipe.lexerImage
  unless image.words == R1.lexerImage.words && image.words.length == 10024 do
    throw (IO.userError "S4 recipe actual image differs from the checked R1 snapshot")
  Encode.exportImage image root (root / "showcase/lexer/arm-d/image/s4recipe")
  let rows := (image.words.map Encode.wordHex).toArray
  let mut literal := "import S4Homes.Recipe.DeployedImage\n\n"
  literal := literal ++ "-- @ref LLP 0002.003#34-producers — exact words of the S4 recipe headline image.\n"
  literal := literal ++ "namespace Validator.Lower.FragmentV1.S4Homes.Recipe\n\n"
  literal := literal ++ "set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\n\n"
  literal := literal ++ "theorem lexerImage_words_literal : lexerImage.words = [\n"
  for i in [:rows.size] do
    if i % 16 == 0 then literal := literal ++ "  "
    literal := literal ++ rows[i]! ++ (if i+1 == rows.size then "" else if i % 16 == 15 then "," else ", ")
    if i % 16 == 15 || i+1 == rows.size then literal := literal ++ "\n"
  literal := literal ++ "] := by\n  rw [lexerImage_eq]\n  snapshot_rfl\n\n"
  literal := literal ++ s!"theorem lexerImage_wordCount : lexerImage.words.length = {rows.size} := by\n  rw [lexerImage_eq]\n  snapshot_rfl\n\n"
  literal := literal ++ "#print axioms lexerImage_words_literal\n\n"
  literal := literal ++ "end Validator.Lower.FragmentV1.S4Homes.Recipe\n"
  IO.FS.writeFile (root / "validator-s4homes/S4Homes/Recipe/Literal.lean") literal
