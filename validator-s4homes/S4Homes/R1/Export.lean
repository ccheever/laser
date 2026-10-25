import S4Homes.R1.Compilation
import S4Homes.Attempt
import Validator.Lower.FragmentV1Encode.Export

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — export the actual R1 image for an independent session-1 byte hash check.
open Validator Validator.Lower.FragmentV1

/-- This IO check is deployment evidence; the theorem is kernel checked separately. -/
def main (args : List String) : IO Unit := do
  let destination : System.FilePath := args.headD
    "../showcase/lexer/arm-d/experiments/raw/sc-s4hr1/export"
  let actual := S4Homes.lexerImage
  let snapshot := S4Homes.R1.lexerImage
  if actual.words != snapshot.words then
    throw (IO.userError "actual compiler image differs from the checked snapshot")
  if actual.words.length != 11542 then
    throw (IO.userError s!"unexpected word count: {actual.words.length}")
  IO.FS.createDirAll destination
  IO.FS.writeBinFile (destination / "compiler.bin") (Encode.imageBytes actual)
  IO.println s!"R1 actual image equals checked snapshot: {actual.words.length} words / {(Encode.imageBytes actual).size} bytes"
