import S4Homes.R1.Compilation
import Lean

/-!
[inferred] The actual image's closed match must not normalize while its raw body
is compared with an extracted view. Matching the original reducibility hint lets
the kernel unfold the two definitions together. Every generated declaration goes
through the ordinary kernel; candidate success is the staged theorem above.
-- @ref LLP 0002.003#118-s4-the-route — bridge the original image without a monolithic compiler reduction.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Lean Meta Elab Term

/-- `configured_compiles% image` uses R1's staged `candidate_compiles`;
`configured_compiles% image proof` takes another staged compilation equality,
so later configurations reuse these two checked insertions instead of copying them. -/
syntax (name := configuredCompilation) "configured_compiles% " ident (ppSpace ident)? : term

@[term_elab configuredCompilation] def elabConfiguredCompilation : TermElab := fun stx _ => do
  let actual ← elabTerm stx[1] none
  let .const actualName [] := actual | throwError "expected a closed image definition"
  let .defnInfo info ← getConstInfo actualName | throwError "expected an image definition"
  let compiledProof ← match stx[2].getOptional? with
    | none => pure (Lean.mkConst ``candidate_compiles)
    | some proof => elabTerm proof[0] none
  let compiledType ← inferType compiledProof
  let .app (.app (.app (.const ``Eq _) _) computation) _ := compiledType
    | throwError "expected the staged compilation equality"
  let resultType ← inferType computation
  let viewValue ← withLocalDeclD `result resultType fun result => do
    let body := info.value.replace fun e => if e == computation then some result else none
    if body == info.value then throwError "the image does not contain the staged compilation"
    mkLambdaFVars #[result] body
  let viewName ← Lean.mkAuxDeclName `configured_view
  addDecl <| .defnDecl {
    name := viewName, levelParams := [],
    type := mkForall `result .default resultType info.type,
    value := viewValue,
    hints := info.hints, safety := .safe }
  let view := Lean.mkConst viewName
  let viewed := mkApp view computation
  let definitionType ← mkEq actual viewed
  let definitionName ← Lean.mkAuxDeclName `configured_view_eq
  addDecl <| .thmDecl {
    name := definitionName, levelParams := [], type := definitionType,
    value := ← mkEqRefl actual }
  let success ← mkAppM ``congrArg #[view, compiledProof]
  let actualEq ← mkEqTrans (Lean.mkConst definitionName) success
  let actualEqSymm ← mkEqSymm actualEq
  let okFunction ← elabTerm (← `(fun (image : Lower.FragmentV1.Image) =>
    (Except.ok image : Except Lower.FragmentV1.CompileError Lower.FragmentV1.Image))) none
  let okEq ← mkAppM ``congrArg #[okFunction, actualEqSymm]
  mkEqTrans compiledProof okEq

end Validator.Lower.FragmentV1.S4Homes.R1
