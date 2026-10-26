import S4Shape.V2.ScanValueTransport
import S4Shape.V2.EntryShape

-- @ref LLP 0002.003#118-s4-the-route — isolate unchanged helper lookup from the semantic obligations of its nested calls.
namespace S4Shape.V2.ScanValues
open Validator Showcase.FragmentV1 Hoare
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem compact_name (fn : Function) : (Rewrite.compact fn).name = fn.name := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

private theorem scan_name (fn : Function) : (Rewrite.scanLocals fn).name = fn.name := by
  unfold Rewrite.scanLocals
  simp only [Id.run,Pure.pure,compact_name]

private theorem emit_name : shapeEmit.name = "emit" := by
  simp only [shapeEmit,S4Shape.shapeEmit,Rewrite.emitFlat,compact_name]
  rfl

private theorem ident_name : shapeIdent.name = "ident_end" := by
  simp only [shapeIdent,Rewrite.identRange,compact_name]
  rfl

private theorem scan_line_name : shapeScan.name = "scan_line" := by
  simp only [shapeScan,S4Shape.shapeScan,scan_name]
  rfl

private theorem root_name : shapeRoot.name = "lex_spans" := by
  simp only [shapeRoot,S4Shape.shapeRoot,scan_name]
  rfl

/-- Constructor equality of an unchanged helper proves only its lookup. In
particular vendor_end is included here, but its ident_end transition still
needs IdentRefines; it is not covered by unchecked whole-body transport. -/
theorem unchanged_function (name : Name)
    (emit : name ≠ "emit") (ident : name ≠ "ident_end")
    (scan : name ≠ "scan_line") (root : name ≠ "lex_spans") :
    lexerS3.function name = shapeProgram.function name := by
  have frozen : lexerS3.functions = [
    LaserFragment.fn_950,LaserFragment.fn_942,LaserFragment.fn_944,
    LaserFragment.fn_939,LaserFragment.fn_940,LaserFragment.fn_948,
    LaserFragment.fn_933,LaserFragment.fn_943,LaserFragment.fn_945,LaserFragment.fn_949,
    LaserFragment.fn_937,LaserFragment.fn_938,LaserFragment.fn_946,LaserFragment.fn_947,
    LaserFragment.fn_941,LaserFragment.fn_951,LaserFragment.fn_934,LaserFragment.fn_935] := rfl
  simp only [Program.function,frozen,functions_exact,List.find?_cons,
    emit_name,ident_name,scan_line_name,root_name,
    show LaserFragment.fn_933.name = "emit" from rfl,
    show LaserFragment.fn_945.name = "ident_end" from rfl,
    show LaserFragment.fn_934.name = "scan_line" from rfl,
    show LaserFragment.fn_935.name = "lex_spans" from rfl]
  have he : ("emit" == name) = false := beq_eq_false_iff_ne.mpr (Ne.symm emit)
  have hi : ("ident_end" == name) = false := beq_eq_false_iff_ne.mpr (Ne.symm ident)
  have hs : ("scan_line" == name) = false := beq_eq_false_iff_ne.mpr (Ne.symm scan)
  have hr : ("lex_spans" == name) = false := beq_eq_false_iff_ne.mpr (Ne.symm root)
  simp only [he,hi,hs,hr]

/-- V2 preserves the endpoint, fuel, every checked access and immutable bytes
of a frozen helper path when every fetched callee is unchanged. -/
theorem frozen_segment_to_v2
    (segment : Segment lexerS3 stmt c exit_ values t n)
    (calls : CallsAgreeThrough lexerS3 shapeProgram n {c with todo := .stmt stmt :: c.todo})
    (safe : AccessSafe lexerS3 a n {c with todo := .stmt stmt :: c.todo})
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) :
    Segment shapeProgram stmt c exit_ values t n ∧
      AccessSafe shapeProgram a n {c with todo := .stmt stmt :: c.todo} ∧
      ImmutablePreserved shapeProgram a c.state.mem t.state.mem := by
  exact ⟨segment_program_transport _ _ layouts_eq.symm segment calls,
    path_safe_transport _ _ layouts_eq.symm (regions_eq a).symm segment.path calls safe,
    by simpa only [ImmutablePreserved,regions_eq] using immutable⟩

#print axioms unchanged_function
#print axioms frozen_segment_to_v2
end S4Shape.V2.ScanValues
