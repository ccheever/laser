import S4Shape.V2.Program
import S4Shape.V2.IdentCode
import S4Shape.V2.EntryShape
import Lean

/-!
[inferred] Quote only the two caller normal forms whose constructors use the
opaque pretty printer in Rewrite.same. Their equality to the original callers
is an explicit interface, never supplied by the evaluator.
-- @ref LLP 0002.003#34-producers — candidate normal forms require separate kernel evidence.
-/
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

deriving instance ToExpr for Showcase.FragmentV1.Width
deriving instance ToExpr for Signedness
deriving instance ToExpr for SourceKind
deriving instance ToExpr for Ty
deriving instance ToExpr for Value
deriving instance ToExpr for Local
deriving instance ToExpr for Site
deriving instance ToExpr for BinOp
deriving instance ToExpr for UnOp
deriving instance ToExpr for LaneOp
deriving instance ToExpr for Showcase.FragmentV1.Expr
deriving instance ToExpr for Origin
deriving instance ToExpr for Fact
deriving instance ToExpr for Check
deriving instance ToExpr for BufferParam
deriving instance ToExpr for Param
deriving instance ToExpr for CallArg
deriving instance ToExpr for Clause
deriving instance ToExpr for LoopAnn
deriving instance ToExpr for Stmt
deriving instance ToExpr for Function

syntax (name := compilationFunctionSnapshot) "compilation_function% " term : term
open Meta Elab Term in
@[term_elab compilationFunctionSnapshot] unsafe def elabCompilationFunction : TermElab := fun stx _ => do
  let fn ← elabTerm stx[1] (some (mkConst ``Function))
  return toExpr (← evalExpr Function (mkConst ``Function) fn)

def compilationEmit : Function := { LaserFragment.fn_933 with
  locals := EmitProof.flatLocals, body := EmitProof.flatCode }
def compilationIdent : Function := { LaserFragment.fn_945 with
  locals := IdentProof.identLocals, body := IdentProof.identCode }

private theorem function_fields {f g : Function}
    (name : f.name = g.name) (id : f.declarationId = g.declarationId)
    (locals : f.locals = g.locals) (params : f.params = g.params)
    (results : f.results = g.results) (body : f.body = g.body) : f = g := by
  cases f; cases g; simp_all

private theorem compact_name_id (fn : Function) :
    (Rewrite.compact fn).name = fn.name ∧
    (Rewrite.compact fn).declarationId = fn.declarationId := by
  simp only [Rewrite.compact,Std.Legacy.Range.forIn_eq_forIn_range',List.forIn_pure_yield_eq_foldl]
  exact ⟨rfl,rfl⟩

theorem compilation_emit_eq : shapeEmit = compilationEmit := by
  apply function_fields
  · exact (compact_name_id { LaserFragment.fn_933 with body := EmitProof.flatCode }).1
  · exact (compact_name_id { LaserFragment.fn_933 with body := EmitProof.flatCode }).2
  · exact EmitProof.flat_locals
  · exact EmitProof.flat_params
  · exact compact_results _
  · exact EmitProof.flat_body

theorem compilation_ident_eq : shapeIdent = compilationIdent := by
  apply function_fields
  · exact (compact_name_id IdentProof.identRaw).1
  · exact (compact_name_id IdentProof.identRaw).2
  · exact IdentProof.ident_locals
  · exact IdentProof.ident_params
  · exact compact_results _
  · exact IdentProof.ident_body

def compilationScan : Function := compilation_function% shapeScan
def compilationRoot : Function := compilation_function% shapeRoot

def compilationProgram : Program := { shapeProgram with functions := [
    LaserFragment.fn_950, LaserFragment.fn_942, LaserFragment.fn_944,
    LaserFragment.fn_939, LaserFragment.fn_940, LaserFragment.fn_948,
    compilationEmit, LaserFragment.fn_943, compilationIdent, LaserFragment.fn_949,
    LaserFragment.fn_937, LaserFragment.fn_938, LaserFragment.fn_946,
    LaserFragment.fn_947, LaserFragment.fn_941, LaserFragment.fn_951,
    compilationScan, compilationRoot] }

def compilationAllocation : AllocationCandidate := plan compilationProgram

/-- The exact outstanding source-construction interface. Neither equality is
an execution assumption or a compiler/certificate assumption. -/
structure CallerNormalForms : Prop where
  scan : shapeScan = compilationScan
  root : shapeRoot = compilationRoot

theorem compilation_program_eq (forms : CallerNormalForms) : shapeProgram = compilationProgram := by
  have functions : shapeProgram.functions = compilationProgram.functions := by
    rw [functions_exact,forms.scan,forms.root,compilation_emit_eq,compilation_ident_eq]
    rfl
  exact congrArg (fun functions => { shapeProgram with functions }) functions

theorem compilation_allocation_eq (forms : CallerNormalForms) : shapeAllocation = compilationAllocation :=
  congrArg plan (compilation_program_eq forms)

end S4Shape.V2
