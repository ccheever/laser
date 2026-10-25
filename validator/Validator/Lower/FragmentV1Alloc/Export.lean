import Validator.Lower.FragmentV1Alloc.Lexer
import Validator.Lower.FragmentV1Encode.Export

/-!
[inferred] Export the actual compiled image using lane B1's independent serializers.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — full code, pool and padding words.
-/
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1

def exportLexer (root : System.FilePath) : IO Unit := do
  match compiler.compile lexerS3 with
  | .error e => throw (IO.userError s!"lexer compilation failed: {repr e}")
  | .ok produced =>
    let image := lexerImage
    unless produced.words == image.words && produced.codeBitmap == image.codeBitmap &&
        produced.entryOffset == image.entryOffset && produced.codeWords == image.codeWords &&
        produced.poolOffsets == image.poolOffsets && produced.frameBytes == image.frameBytes &&
        produced.frameAlign == image.frameAlign && produced.intentions == image.intentions do
      throw (IO.userError "compiled image differs from the quoted candidate")
    Encode.exportImage image root
    let rows := (image.words.map Encode.wordHex).toArray
    let mut literal := "import Validator.Lower.FragmentV1Alloc.Lexer\n\n"
    literal := literal ++ "-- @ref LLP 0002.003#34-producers — literal words emitted by the checked compiler.\n"
    literal := literal ++ "namespace Validator.Lower.FragmentV1Alloc\n\n"
    literal := literal ++ "set_option maxRecDepth 1000000\nset_option maxHeartbeats 0\n\n"
    literal := literal ++ "theorem lexerImage_words_literal : lexerImage.words = [\n"
    for i in [:rows.size] do
      if i % 16 == 0 then literal := literal ++ "  "
      literal := literal ++ rows[i]! ++ (if i+1 == rows.size then "" else ", ")
      if i % 16 == 15 || i+1 == rows.size then literal := literal ++ "\n"
    literal := literal ++ "] := by\n  snapshot_rfl\n\n"
    literal := literal ++ s!"theorem lexerImage_wordCount : lexerImage.words.length = {rows.size} := by\n  snapshot_rfl\n\n"
    literal := literal ++ "#print axioms lexerImage_words_literal\n\n"
    literal := literal ++ "end Validator.Lower.FragmentV1Alloc\n"
    IO.FS.writeFile (root / "validator/Validator/Lower/FragmentV1Alloc/Literal.lean") literal

end Validator.Lower.FragmentV1Alloc

def main (args : List String) : IO Unit := do
  let root := args.headD ".."
  Validator.Lower.FragmentV1Alloc.exportLexer root
