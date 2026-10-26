import S4Shape.Functions
import ShapeRewrite

/-!
[inferred] Session 2 keeps the canonical theorem and the frozen entry layout.
-- @ref LLP 0002.003#115-for-ccheever — vary a separate program, retaining the frozen specification.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 32768
set_option maxHeartbeats 0

def shapeProgram : Program := Rewrite.shape "all-no-inline-range"
def shapeEmit : Function := S4Shape.shapeEmit
def shapeIdent : Function := Rewrite.identRange LaserFragment.fn_945
def shapeScan : Function := S4Shape.shapeScan
def shapeRoot : Function := S4Shape.shapeRoot
def shapeAllocation : AllocationCandidate := plan shapeProgram

theorem port_eq_export : shapeProgram = _root_.shape "all-no-inline-range" := by snapshot_rfl

theorem constants_eq : shapeProgram.constants = lexerS3.constants := by snapshot_rfl
theorem entry_eq : shapeProgram.entry = lexerS3.entry := by snapshot_rfl
theorem layouts_eq : shapeProgram.layouts = lexerS3.layouts := by snapshot_rfl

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

theorem contractual_frame_bytes : shapeProgram.entry.frameBytes = 25904 := by rw [entry_eq]; rfl

#print axioms constants_eq
#print axioms entry_eq
#print axioms functions_exact
#print axioms contractual_frame_bytes
end S4Shape.V2
