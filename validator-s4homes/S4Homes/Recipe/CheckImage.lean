import S4Homes.Recipe.Headline
import Validator.Lower.FragmentV1Encode.Export

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compare the kernel-bound image with the complete measured export.
open Validator.Lower.FragmentV1

def main (args : List String) : IO Unit := do
  let path : System.FilePath := args.headD
    "../showcase/lexer/arm-d/experiments/raw/recipe-atomic/compiler.bin"
  let measured ← IO.FS.readBinFile path
  let image := S4Homes.Recipe.lexerImage
  let proved := Encode.imageBytes image
  unless measured == proved do
    throw (IO.userError "recipe export differs from the kernel-bound compiler image")
  IO.println s!"exact image equality: {image.codeWords} code words, {image.words.length} total words, {proved.size} bytes"
