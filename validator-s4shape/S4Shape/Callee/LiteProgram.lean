import S4Shape.Callee.Local
import S4Shape.V2.ScanValueHelpers

-- @ref LLP 0002.003#118-s4-the-route — separate V2-lite from the frozen specification; change only emit and ident_end.
namespace S4Shape.Callee.Lite
open Validator Showcase.FragmentV1

/-- Row-level program only. Compilation/image assembly belongs to the caller. -/
def program : Program := {lexerS3 with functions := [
  LaserFragment.fn_950,LaserFragment.fn_942,LaserFragment.fn_944,
  LaserFragment.fn_939,LaserFragment.fn_940,LaserFragment.fn_948,
  V2.shapeEmit,LaserFragment.fn_943,V2.shapeIdent,LaserFragment.fn_949,
  LaserFragment.fn_937,LaserFragment.fn_938,LaserFragment.fn_946,LaserFragment.fn_947,
  LaserFragment.fn_941,LaserFragment.fn_951,LaserFragment.fn_934,LaserFragment.fn_935]}

theorem interface : SameInterface program := ⟨rfl,rfl,rfl⟩

private theorem compact_name (fn : Function) : (Rewrite.compact fn).name = fn.name := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  rfl

theorem emit_name : V2.shapeEmit.name = "emit" := by
  simp only [V2.shapeEmit,S4Shape.shapeEmit,Rewrite.emitFlat,compact_name]
  rfl

theorem ident_name : V2.shapeIdent.name = "ident_end" := by
  simp only [V2.shapeIdent,Rewrite.identRange,compact_name]
  rfl

theorem emit_exact : program.function "emit" = .ok V2.shapeEmit := by
  simp only [Program.function,program,List.find?_cons,emit_name]
  rfl

theorem ident_exact : program.function "ident_end" = .ok V2.shapeIdent := by
  simp only [Program.function,program,List.find?_cons,emit_name,ident_name]
  rfl

theorem at_exact : program.function "at" = .ok LaserFragment.fn_944 := rfl

theorem vendor_exact : program.function "vendor_end" = .ok LaserFragment.fn_949 := by
  simp only [Program.function,program,List.find?_cons,emit_name,ident_name]
  rfl

theorem scan_exact : program.function "scan_line" = .ok LaserFragment.fn_934 := by
  simp only [Program.function,program,List.find?_cons,emit_name,ident_name]
  rfl

theorem root_exact : program.function "lex_spans" = .ok LaserFragment.fn_935 := by
  simp only [Program.function,program,List.find?_cons,emit_name,ident_name]
  rfl

theorem unchanged_function (name : Name) (emit : name ≠ "emit") (ident : name ≠ "ident_end") :
    lexerS3.function name = program.function name := by
  have frozen : lexerS3.functions = [
    LaserFragment.fn_950,LaserFragment.fn_942,LaserFragment.fn_944,
    LaserFragment.fn_939,LaserFragment.fn_940,LaserFragment.fn_948,
    LaserFragment.fn_933,LaserFragment.fn_943,LaserFragment.fn_945,LaserFragment.fn_949,
    LaserFragment.fn_937,LaserFragment.fn_938,LaserFragment.fn_946,LaserFragment.fn_947,
    LaserFragment.fn_941,LaserFragment.fn_951,LaserFragment.fn_934,LaserFragment.fn_935] := rfl
  have he : ("emit" == name) = false := beq_eq_false_iff_ne.mpr (Ne.symm emit)
  have hi : ("ident_end" == name) = false := beq_eq_false_iff_ne.mpr (Ne.symm ident)
  simp only [Program.function,program,frozen,List.find?_cons,emit_name,ident_name,
    show LaserFragment.fn_933.name = "emit" from rfl,
    show LaserFragment.fn_945.name = "ident_end" from rfl,he,hi]

/-- Exactly the two functions not shared with V2 are scan and root. -/
theorem agrees_v2 (name : Name) (scan : name ≠ "scan_line") (root : name ≠ "lex_spans") :
    V2.shapeProgram.function name = program.function name := by
  by_cases emit : name = "emit"
  · subst name
    exact V2.emit_exact.trans emit_exact.symm
  by_cases ident : name = "ident_end"
  · subst name
    exact V2.ident_exact.trans ident_exact.symm
  exact (V2.ScanValues.unchanged_function name emit ident scan root).symm.trans
    (unchanged_function name emit ident)

#print axioms interface
#print axioms scan_exact
#print axioms root_exact
#print axioms agrees_v2
end S4Shape.Callee.Lite
