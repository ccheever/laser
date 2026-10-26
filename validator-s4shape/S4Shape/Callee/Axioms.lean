import S4Shape.Callee.Lite
import S4Shape.Callee.SyncSteps
import S4Shape.Callee.Memory
import S4Shape.Callee.RootCells
import S4Shape.Callee.Transport
import Lean

/-!
[observed] Lane-local audit of the actual new theorem cones. Conditional rows
remain explicit parameters. This module is not added to the package's default
target and changes no shared gate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit all new theorems, including the exact conditional headlines.
-/
namespace S4Shape.Callee.Audit
open Lean Elab Command
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

example : FunctionRefines V2.shapeProgram = V2.FunctionRefines := rfl
example : RootRefines V2.shapeProgram V2.shapeRoot = V2.RootRefines := rfl
example : Lite.ScanRows → ScanRefines Lite.program LaserFragment.fn_934 := Lite.scan_refines
example (R : RootRelated Lite.program LaserFragment.fn_935) :
    Lite.RootRows R → ScanRefines Lite.program LaserFragment.fn_934 →
      RootRefines Lite.program LaserFragment.fn_935 := Lite.lex_spans_refines R

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut checked : Nat := 0
  for (name,info) in env.constants.toList do
    let ours := (`S4Shape.Callee).isPrefixOf name ||
      name.toString.startsWith "_private.S4Shape.Callee."
    if ours then
      match info with
      | .axiomInfo _ => throwError "new callee axiom: {name}"
      | .thmInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        checked := checked+1
      | _ => pure ()
  logInfo m!"Callee audit: {checked} new theorem cones checked; zero admissions; generic/vendor/lite residuals remain explicit."

#print axioms unchanged_refines_of_sync
#print axioms family_refines_of_rows
#print axioms call_cut_of_refines
#print axioms rootRefines_of_terminalRows
#print axioms vendor_refines_v2_of_rows
#print axioms Lite.emit_refines
#print axioms Lite.ident_refines
#print axioms Lite.scan_refines
#print axioms Lite.lex_spans_refines
#print axioms inout_cell_root_coincidence
end S4Shape.Callee.Audit
