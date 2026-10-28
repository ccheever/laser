import SInline.Program
import S4Homes.Compiler

/-!
[inferred] The screen uses the existing proved recipe compiler, unchanged.
Executable evaluation supplies candidate bytes, never a proof of refinement.
-- @ref LLP 0002.003#34-producers — export a separate candidate without changing accepted images.
-/
namespace SInline.Export
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
open Lower.FragmentV1.S4Homes
set_option maxRecDepth 32768
set_option maxHeartbeats 0

private def getOk {α : Type} (result : Except CompileError α) : IO α :=
  match result with
  | .ok value => pure value
  | .error error => throw (IO.userError (reprStr error))

private def calls : Stmt → List String
  | .seq a b => calls a ++ calls b
  | .ite p _ y n => calls p ++ calls y ++ calls n
  | .while p _ _ b => calls p ++ calls b
  | .call _ name .. => [name]
  | _ => []

def write (directory : System.FilePath) (name : String) (p : Program) : IO Unit := do
  match p.validate with
  | .ok () => IO.eprintln s!"{name}: Program.validate PASS"
  | .error error => throw (IO.userError s!"{name}: {error}")
  let allocation := plan p
  let image ← getOk ((S4Homes.compiler atomicWide).compile_with p allocation)
  let symbolic ← getOk (configuredProgram atomicWide p allocation)
  let (labels, _) ← getOk (gatherLabels symbolic.items 0 {})
  let mut entries := []
  let mut frames := []
  for frame in allocation.frames do
    let offset ← getOk (labelOffset labels (functionLabel frame.function))
    entries := (offset, frame.function) :: entries
    let homes := frame.homes.map fun h => Lean.Json.mkObj [
      ("name", Lean.toJson h.name), ("offset", Lean.toJson (frame.offset+h.offset)),
      ("width", Lean.toJson (match h.ty with | .bool => 1 | .int w .. => w.bits/8 | _ => 16)),
      ("indirect", Lean.toJson h.indirect), ("reg", Lean.toJson (h.register.map (·.val)))]
    frames := frames ++ [Lean.Json.mkObj [
      ("name", Lean.toJson frame.function), ("start", Lean.toJson offset),
      ("frame", Lean.toJson frame.offset), ("bytes", Lean.toJson frame.bytes),
      ("link", Lean.toJson (frame.offset+frame.savedLink)),
      ("results", Lean.toJson (frame.results.map (frame.offset+·))),
      ("temporaries", Lean.toJson (frame.temporaries.map (frame.offset+·))),
      ("homes", Lean.toJson homes)]]
  let mut asm := ".text\n.p2align 2\n.globl _experiment_image\n_experiment_image:\n"
  for (word, index) in image.words.zipIdx do
    for (offset, function) in entries do
      if offset == 4*index then asm := asm ++ s!".globl _ir_{function}\n_ir_{function}:\n"
    if index == image.codeWords then
      asm := asm ++ ".globl _experiment_code_end\n_experiment_code_end:\n"
    asm := asm ++ s!".long {word.toNat}\n"
  asm := asm ++ ".globl _experiment_image_end\n_experiment_image_end:\n"
  IO.FS.createDirAll directory
  IO.FS.writeFile (directory / s!"{name}.s") asm
  let functions := p.functions.map fun fn => Lean.Json.mkObj [
    ("name", Lean.toJson fn.name), ("locals", Lean.toJson fn.locals.length),
    ("calls", Lean.toJson (calls fn.body))]
  IO.FS.writeFile (directory / s!"{name}.json") (Lean.Json.mkObj [
    ("frameBytes", Lean.toJson p.entry.frameBytes),
    ("allocatedBytes", Lean.toJson (frameBytes allocation)),
    ("codeWords", Lean.toJson image.codeWords),
    ("words", Lean.toJson (image.words.map (·.toNat))),
    ("frames", Lean.toJson frames), ("functions", Lean.toJson functions)]).pretty
  IO.FS.writeFile (directory / s!"{name}.ir.txt") (reprStr p)
  IO.eprintln s!"{name}: {image.words.length} total words, {image.codeWords} code words, {frameBytes allocation}/{p.entry.frameBytes} private bytes"

def main : IO Unit := do
  write "raw/inline" "v2" S4Shape.V2.shapeProgram
  write "raw/inline" "inline" SInline.inlineProgram

end SInline.Export
