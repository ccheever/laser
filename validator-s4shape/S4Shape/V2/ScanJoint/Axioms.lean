import S4Shape.V2.ScanJoint.Canonical
import S4Shape.V2.ScanJoint.StringReturnSyntax
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — inspect every joint theorem cone and pin the representative route and canonical projections.
namespace S4Shape.V2.ScanJoint.Audit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Lean Elab Command
set_option maxRecDepth 32768
set_option maxHeartbeats 0
set_option Elab.async false

example : S4Shape.Callee.VendorRefines shapeProgram → PreparedCalls → EmitRefines → IdentRefines →
    Route ScanProgress.Identifier := identifier
example : S4Shape.Callee.VendorRefines shapeProgram → PreparedCalls → EmitRefines → IdentRefines →
    ScanProgress.Route ScanProgress.Identifier ∧ ScanValues.Replay.Route ScanProgress.Identifier ∧
      ScanMemory.RouteReplay.Route ScanProgress.Identifier := identifier_three_routes
example : Route ScanProgress.White := whitespace
example : Route ScanProgress.Comment := comment
example : LiteralRows → S4Shape.Callee.VendorRefines shapeProgram → Rows := fun rows vendor => rows.routes vendor
example : S4Shape.Callee.VendorRefines shapeProgram → LiteralRows → EmitRefines → IdentRefines →
    Completes LaserFragment.fn_934 shapeScan ScanPre := scanProgress_of_subrows
example : S4Shape.Callee.VendorRefines shapeProgram → LiteralRows → EmitRefines → IdentRefines →
    ValuesAgree LaserFragment.fn_934 shapeScan ScanPre := scanValues_of_subrows
example : S4Shape.Callee.VendorRefines shapeProgram → LiteralRows → EmitRefines → IdentRefines →
    MemoryAgrees LaserFragment.fn_934 shapeScan ScanPre scanWritesFor scanMutable := scanMemory_of_subrows
example : S4Shape.Callee.VendorRefines shapeProgram → PreparedCalls → Decimal.NumberCallSites →
    Decimal.NumberCalls → Quoted.Template.CallSites → Quoted.Template.Calls → ScanRefines := scan_refines_of_calls
example : S4Shape.Callee.VendorRefines shapeProgram → PreparedCalls → Decimal.NumberCallSites →
    Decimal.NumberCalls → Quoted.Template.CallSites → Quoted.Template.Calls →
    (EmitRefines → ScanRefines → RootCompletes) →
    (EmitRefines → ScanRefines → RootMemoryAgrees) → Refines lexerS3 shapeImage.toArtifact :=
  canonical_refines_of_joint
example : Quoted.StringLiteral.RefusalReturnSites := Quoted.StringLiteral.refusal_return_sites
example : Quoted.Template.CallSites → Quoted.Template.Calls → Quoted.Template.Invocation :=
  Quoted.Template.invocation_of_callSites
example : Decimal.NumberCallSites → Decimal.NumberCalls → Decimal.NumberInvocation :=
  Decimal.number_invocation_of_callSites

run_cmd do
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut count : Nat := 0
  for (name,info) in env.constants.toList do
    if (`S4Shape.V2.ScanJoint).isPrefixOf name then
      if info.isTheorem then
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms or admissions: {axioms.toList}"
        count := count + 1
  if count < 100 then throwError "joint audit unexpectedly small: {count}"
  logInfo m!"ScanJoint: {count} theorem cones; zero admissions; exact identifier and canonical scan field types checked."

#print axioms S4Shape.V2.ScanJoint.identifier
#print axioms S4Shape.V2.ScanJoint.identifier_three_routes
#print axioms S4Shape.V2.ScanJoint.canonical_refines_of_joint
#print axioms S4Shape.V2.ScanJoint.literal_rows_of_callee_calls
#print axioms S4Shape.V2.ScanJoint.Quoted.Template.invocation_of_calls
#print axioms S4Shape.V2.ScanJoint.Quoted.Template.invocation_of_callSites
#print axioms S4Shape.V2.ScanJoint.Quoted.Template.template_traced
#print axioms S4Shape.V2.ScanJoint.Decimal.number_invocation_of_callSites
#print axioms S4Shape.V2.ScanJoint.Quoted.StringLiteral.refusal_return_sites
#print axioms S4Shape.V2.ScanJoint.scan_refines_of_calls
#print axioms S4Shape.V2.ScanJoint.canonical_refines_of_calls
#print axioms S4Shape.V2.ScanJoint.whitespace
#print axioms S4Shape.V2.ScanJoint.comment
#print axioms S4Shape.V2.ScanJoint.scanProgress_of_subrows
#print axioms S4Shape.V2.ScanJoint.scanValues_of_subrows
#print axioms S4Shape.V2.ScanJoint.scanMemory_of_subrows
#print axioms S4Shape.V2.ScanJoint.scanRefines_of_subrows
#print axioms S4Shape.V2.ScanJoint.Decimal.decimal_of_number_calls
#print axioms S4Shape.V2.ScanJoint.Quoted.Color.post_replay
#print axioms S4Shape.V2.ScanJoint.Quoted.Template.call_tail_of_invocation
#print axioms S4Shape.V2.ScanJoint.Quoted.StringLiteral.refusal_point
#print axioms S4Shape.V2.ScanJoint.Quoted.Color.loop_pair
end S4Shape.V2.ScanJoint.Audit
