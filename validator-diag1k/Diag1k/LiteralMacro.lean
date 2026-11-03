import Lean

/-! [observed] Compiled evaluation proposes data only. Every equation between
these literals and the original getter remains a kernel obligation.
-- @ref LLP 0010.002#2-choices — compiled evaluation does not supply proofs.
-/
open Lean Meta Elab Term

syntax (name := literalMacro) "literal% " term : term
@[term_elab literalMacro] unsafe def elabLiteral : TermElab := fun stx _ => do
  let value ← elabTerm stx[1] none
  let quoted ← mkAppM ``ToExpr.toExpr #[value]
  evalExpr Expr (mkConst ``Expr) quoted
