import S4Shape.Functions
import Lean

/-!
[inferred] The four changed V2 functions are literal IR terms after elaboration.
The evaluator is an untrusted producer: the kernel checks the quoted data and
all subsequent proofs. QuoteChecks pins these terms to the measured generator.
-- @ref LLP 0002.003#118-s4-the-route — define V2 by literal functions, keeping generator identity outside the theorem.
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

def literalEmit : Function := compilation_function% S4Shape.shapeEmit
def literalIdent : Function := compilation_function% (Rewrite.identRange LaserFragment.fn_945)
def literalScan : Function := compilation_function% S4Shape.shapeScan
def literalRoot : Function := compilation_function% S4Shape.shapeRoot

end S4Shape.V2
