import S4Shape.V2.Program

/-!
[inferred] M0 constructs a candidate only. SHAPE's existing IR inliner
snapshots value arguments, aliases inouts, renames buffers and private locals,
and uses continuation passing for the selected helpers' local returns.
No semantic refinement of this candidate is claimed here.
-- @ref LLP 0002.003.001#72-promotion-and-inlining-on-v2-and-the-table-free-control — screen route (b) without identifier tables.
-/
namespace SInline
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def inlineScan : Function := compilation_function%
  (_root_.inlineFn S4Shape.V2.shapeProgram.functions S4Shape.V2.shapeScan)

def inlineRoot : Function := compilation_function%
  (_root_.inlineFn S4Shape.V2.shapeProgram.functions S4Shape.V2.shapeRoot)

def inlineProgram : Program :=
  { S4Shape.V2.shapeProgram with functions := [
    LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944,
    LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948,
    S4Shape.V2.shapeEmit, LaserFragment.fn_943, S4Shape.V2.shapeIdent, LaserFragment.fn_949,
    LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946,
    LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951,
    inlineScan, inlineRoot] }

def inlineAllocation : AllocationCandidate := plan inlineProgram

theorem constants_eq : inlineProgram.constants = lexerS3.constants := rfl
theorem entry_eq : inlineProgram.entry = lexerS3.entry := rfl
theorem layouts_eq : inlineProgram.layouts = lexerS3.layouts := rfl

end SInline
