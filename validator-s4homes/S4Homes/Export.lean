import S4Homes.Compiler
import Validator.Lower.FragmentV1Alloc.Manifest
import Validator.Lower.FragmentV1Encode.Export

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — opt-in export never replaces the S3 image or receipt.
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
open Validator.Lower.FragmentV1.S4Homes

def main (args : List String) : IO Unit := do
  let root : System.FilePath := args.headD ".."
  let destination := root / "showcase/lexer/arm-d/experiments/raw/s4homes"
  match (compiler nozeroWide).compile lexerS3 with
  | .error e => throw (IO.userError s!"S4 homes compilation failed: {repr e}")
  | .ok image =>
    Encode.exportImage image root destination
    let asm := ".text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n" ++
      String.join (image.words.map fun word => s!".long {Encode.wordHex word}\n") ++
      ".globl _experiment_image_end\n_experiment_image_end:\n"
    IO.FS.writeFile (destination / "compiler.s") asm
    IO.FS.writeBinFile (destination / "compiler.bin") (Encode.imageBytes image)
