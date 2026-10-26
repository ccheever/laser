import S4V2R.Axioms
import S4V2R.Lite.CallSites

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit the call-site-only headline, its expanded type, and every new wiring cone.
namespace S4V2R.Lite.CallSitesAudit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape Callee
open Lean Meta Elab Command
set_option maxHeartbeats 0
set_option Elab.async false

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut theorems : Nat := 0
  let mut definitions : Nat := 0
  for (name,info) in env.constants.toList do
    if (`S4Shape.Callee.LiteWire).isPrefixOf name ||
        name.toString.startsWith "_private.S4Shape.Callee.LiteWire" then
      match info with
      | .axiomInfo _ => throwError "new lite wiring axiom: {name}"
      | .thmInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do throwError "{name}: nonstandard axioms {axioms.toList}"
        theorems := theorems+1
      | .defnInfo _ | .opaqueInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do throwError "{name}: nonstandard axioms {axioms.toList}"
        definitions := definitions+1
      | _ => pure ()
  let headlines := #[``lite_recipe_refines_of_call_sites,``lite_recipe_refines_of_explicit_call_sites,
    ``lite_recipe_refines_of_terminal_call_sites,``lite_recipe_refines_of_prep_rows,
    ``lite_recipe_refines_of_root_refines]
  for name in headlines do
    let axioms ← collectAxioms name
    unless axioms.all standard.contains do throwError "{name}: nonstandard axioms {axioms.toList}"
  liftTermElabM do
    let expected ← Term.elabType (← `(LiteWire.VendorCallSites → LiteWire.ScanCallSites →
      LiteWire.RootCallSites → Refines lexerS3 liteRecipeImage.toArtifact))
    let actual ← inferType (mkConst ``lite_recipe_refines_of_call_sites)
    unless ← isDefEq actual expected do throwError "lite call-site headline type changed"
    let expanded ← Term.elabType (← `(
      CallSites program vendorRow (Sync (fun _ _ _ => False) [])
        Bool (vendorCallees V2.shapeIdent) (fun _ => True) →
      CallSites program numberRow (Sync (fun _ _ _ => False) [])
        Unit LiteWire.numberCallees (fun _ => True) →
      CallSites program templateRow (Sync templateWrites [])
        Bool LiteWire.templateCallees (fun _ => True) →
      CallSites program Callee.Lite.scanRow (Sync scanWritesFor scanMutable)
        Callee.Lite.ScanCall Callee.Lite.scanCallees (fun _ => True) →
      CallSites program (rootRow LaserFragment.fn_935) (Sync (fun a _ => rootWrites a) [])
        Callee.Lite.RootCall Callee.Lite.rootCallees (fun _ => True) →
      Refines lexerS3 liteRecipeImage.toArtifact))
    let expandedActual ← inferType (mkConst ``lite_recipe_refines_of_explicit_call_sites)
    unless ← isDefEq expandedActual expanded do throwError "expanded lite call-site headline type changed"
  logInfo m!"Lite wiring: {theorems} theorem cones, {definitions} definition cones, {headlines.size} headlines; two exact headline types; zero admissions."

example (rows : PreparedSiteRows program LaserFragment.fn_935 RootPre (fun a _ => rootWrites a) []
    Callee.Lite.RootCall Callee.Lite.rootCallees (fun _ => True)) : LiteWire.RootCallSites :=
  root_call_sites_of_prep_rows _ _ _ rows

example : LiteWire.TerminalRootCallSites → Callee.Lite.RootRows LiteWire.rootRelation := LiteWire.root_rows
example : LiteWire.VendorCallSites → LiteWire.ScanCallSites → Callee.Lite.ScanRows := LiteWire.scan_rows
example : OtherRootRows program := LiteWire.other_root_rows

#print axioms lite_recipe_refines_of_call_sites
#print axioms lite_recipe_refines_of_explicit_call_sites
#print axioms lite_recipe_refines_of_prep_rows
#print axioms LiteWire.root_body
#print axioms LiteWire.root_refines_of_function
end S4V2R.Lite.CallSitesAudit
