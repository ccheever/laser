import S4V2R.V2.Literal
import S4V2R.V2.MetadataLiteral
import S4V2R.Lite.Literal
import S4V2R.Lite.MetadataLiteral
import Lean

/-!
[inferred] Parse data, never elaborate overloaded literal syntax: an imported
instance must not change what the audit expects the exported numerals to mean.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — pin both sides of every exported equality.
-/
namespace S4V2R.Audit
open Lean Elab Command

private def natExpr (n : Nat) : Expr :=
  mkApp3 (mkConst ``OfNat.ofNat [.zero]) (mkConst ``Nat) (mkRawNatLit n)
    (mkApp (mkConst ``instOfNatNat) (mkRawNatLit n))

private def wordType : Expr := mkApp (mkConst ``BitVec) (natExpr 32)

private def wordExpr (n : Nat) : Expr :=
  mkApp3 (mkConst ``OfNat.ofNat [.zero]) wordType (mkRawNatLit n)
    (mkApp2 (mkConst ``BitVec.instOfNat) (natExpr 32) (mkRawNatLit n))

private def listExpr (type : Expr) (items : Array Expr) : Expr :=
  items.foldr (fun item tail => mkApp3 (mkConst ``List.cons [.zero]) type item tail)
    (mkApp (mkConst ``List.nil [.zero]) type)

private def numeral (term : TSyntax `term) : CommandElabM Nat := do
  match term with
  | `($n:num) => return n.getNat
  | _ => throwError "literal audit expected a numeric token"

private def literalRhs (file : System.FilePath) (name : Name) : CommandElabM (TSyntax `term) := do
  let source ← IO.FS.readFile file
  let parts := source.splitOn s!"theorem {name.getString!} :"
  unless parts.length == 2 do throwError "literal audit cannot locate unique theorem {name}"
  let statement := (parts[1]!.splitOn ":=").head!
  let sides := statement.splitOn "="
  unless sides.length == 2 do throwError "literal audit expected an equality for {name}"
  match Parser.runParserCategory (← getEnv) `term sides[1]! with
  | .ok parsed => return ⟨parsed⟩
  | .error error => throwError "literal audit parse failed: {error}"

private def rhsExpr (field : String) (term : TSyntax `term) : CommandElabM (Expr × Expr) := do
  if field == "words" then
    let `([$items,*]) := term | throwError "literal audit expected word list"
    let values ← items.getElems.mapM fun item => return wordExpr (← numeral item)
    return (mkApp (mkConst ``List [.zero]) wordType, listExpr wordType values)
  if field == "codeBitmap" then
    let `(List.replicate $n:num true ++ List.replicate $m:num false) := term
      | throwError "literal audit expected canonical bitmap syntax"
    let bool := mkConst ``Bool
    let list := mkApp (mkConst ``List [.zero]) bool
    let replicate := mkApp (mkConst ``List.replicate [.zero]) bool
    let appendInstance := mkApp2 (mkConst ``instHAppendOfAppend [.zero]) list
      (mkApp (mkConst ``List.instAppend [.zero]) bool)
    return (list, mkApp6 (mkConst ``HAppend.hAppend [.zero, .zero, .zero]) list list list appendInstance
      (mkApp2 replicate (natExpr n.getNat) (mkConst ``Bool.true))
      (mkApp2 replicate (natExpr m.getNat) (mkConst ``Bool.false)))
  if field == "poolOffsets" then
    let `([$items,*]) := term | throwError "literal audit expected pool list"
    let type := mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.PoolOffset
    let values ← items.getElems.mapM fun item => do
      let `(⟨$name:str, $offset:num, $bytes:num⟩) := item
        | throwError "literal audit expected canonical pool constructor"
      return mkApp3 (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.PoolOffset.mk)
        (mkStrLit name.getString) (natExpr offset.getNat) (natExpr bytes.getNat)
    return (mkApp (mkConst ``List [.zero]) type, listExpr type values)
  return (mkConst ``Nat, natExpr (← numeral term))

private def imageLiteralPins (ns : Name) (directory : String) (imageName : Name) : CommandElabM (Array (Name × Expr)) := do
  let image := mkConst (ns ++ imageName)
  let artifact := mkApp (mkConst ``Validator.Lower.FragmentV1.Image.toArtifact) image
  let fields := #[
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_words_literal")), "words",
      mkApp (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact.words) artifact),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_wordCount")), "words.length",
      mkApp2 (mkConst ``List.length [.zero]) wordType
        (mkApp (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact.words) artifact)),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_entryOffset_literal")), "entryOffset",
      mkApp (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact.entryOffset) artifact),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_codeWords_literal")), "codeWords",
      mkApp (mkConst ``Validator.Lower.FragmentV1.Image.codeWords) image),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_codeBitmap_literal")), "codeBitmap",
      mkApp (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact.codeBitmap) artifact),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_poolOffsets_literal")), "poolOffsets",
      mkApp (mkConst ``Validator.Showcase.FragmentV1.FragmentV1Machine.Artifact.poolOffsets) artifact),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_frameBytes_literal")), "frameBytes",
      mkApp (mkConst ``Validator.Lower.FragmentV1.Image.frameBytes) image),
    ((ns ++ Name.mkSimple (imageName.getString! ++ "_frameAlign_literal")), "frameAlign",
      mkApp (mkConst ``Validator.Lower.FragmentV1.Image.frameAlign) image)]
  fields.mapM fun (name, field, lhs) => do
    let file := if field == "words" || field == "words.length" then "Literal" else "MetadataLiteral"
    let term ← literalRhs s!"{directory}/{file}.lean" name
    let (type, rhs) ← rhsExpr field term
    return (name, mkApp3 (mkConst ``Eq [.succ .zero]) type lhs rhs)

def literalPins : CommandElabM (Array (Name × Expr)) :=
  imageLiteralPins `S4V2R.V2 "S4V2R/V2" `shapeRecipeImage

def liteLiteralPins : CommandElabM (Array (Name × Expr)) :=
  imageLiteralPins `S4V2R.Lite "S4V2R/Lite" `liteRecipeImage

/-- Only eliminate list notation's administrative lets. No constant, instance,
alias, projection or numeral is unfolded before structural Expr comparison. -/
def checkLiteralPin (name : Name) (expected : Expr) : CommandElabM Unit := do
  let some info := (← getEnv).checked.get.find? name
    | throwError "literal audit cannot inspect {name}"
  let actual ← liftTermElabM <| Meta.zetaReduce info.type (zetaDelta := false) (beta := false)
  unless actual == expected do
    throwError "{name}: literal theorem type differs from canonical projection and parsed RHS"

/-- Reproduce a high-priority imported numeral instance while restoring every
probe declaration and attribute when the caller leaves its local environment. -/
def literalInstanceRegression : CommandElabM Unit := do
  let (original, expected) := (← literalPins)[0]!
  let first := expected.getAppArgs[2]!.getAppArgs[1]!
  let .lit (.natVal n) := first.getAppArgs[1]!
    | throwError "instance regression could not read the first word"
  let attack := `S4V2R.Audit.numeralInstanceProbe
  let decoy := `S4V2R.Audit.numeralTheoremProbe
  let attacked ← liftTermElabM do
    addDecl (.defnDecl {
      name := attack
      levelParams := []
      type := mkApp2 (mkConst ``OfNat [.zero]) wordType (mkRawNatLit (n + 1))
      value := mkApp3 (mkConst ``OfNat.mk [.zero]) wordType (mkRawNatLit (n + 1)) first
      hints := .abbrev
      safety := .safe })
    Meta.addInstance attack .global 100000
    let token : TSyntax `num := ⟨Syntax.mkNumLit (toString (n + 1))⟩
    instantiateMVars (← Term.elabTerm (← `(($token:num : BitVec 32))) none)
  unless attacked.getUsedConstants.contains attack do
    throwError "instance regression failed to select the hostile numeral instance"
  let forgedType := expected.replace fun e => if e == first then some attacked else none
  liftTermElabM do
    addDecl (.thmDecl {
      name := decoy
      levelParams := []
      type := forgedType
      value := mkConst original })
  let parsedChanged := expected.replace fun e =>
    if e == first then some (wordExpr (n + 1)) else none
  let rejected ← try checkLiteralPin decoy parsedChanged; pure false catch _ => pure true
  unless rejected do throwError "literal audit accepted a changed numeral with a hostile instance"
  logInfo "Audit regression: kernel-valid hostile numeral instance rejected by whole-type pin"

end S4V2R.Audit
