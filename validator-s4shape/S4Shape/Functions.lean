import S4Shape.Program
import Validator.Showcase.LexerCore.Contracts

-- @ref LLP 0002.003#118-s4-the-route — unchanged functions retain their frozen constructor trees.
namespace S4Shape
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 0

def shapeEmit : Function := Rewrite.emitFlat LaserFragment.fn_933
def shapeIdent : Function := Rewrite.identTable LaserFragment.fn_945
def shapeScan : Function := Rewrite.scanLocals (Rewrite.scanLocals LaserFragment.fn_934)
def shapeRoot : Function := Rewrite.scanLocals (Rewrite.scanLocals LaserFragment.fn_935)

theorem functions_exact : shapeProgram.functions = [
    LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944,
    LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948,
    shapeEmit, LaserFragment.fn_943, shapeIdent, LaserFragment.fn_949,
    LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946,
    LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951,
    shapeScan, shapeRoot] := by snapshot_rfl

theorem emit_exact : shapeProgram.function "emit" = .ok shapeEmit := by snapshot_rfl
theorem ident_exact : shapeProgram.function "ident_end" = .ok shapeIdent := by snapshot_rfl
theorem scan_exact : shapeProgram.function "scan_line" = .ok shapeScan := by snapshot_rfl
theorem root_exact : shapeProgram.function "lex_spans" = .ok shapeRoot := by snapshot_rfl

end S4Shape
