import S4Shape.V2.Prep.ScanAdmissions
import S4Shape.V2.Prep.ScanCheckedCoverage
import S4Shape.V2.Prep.ScanClosed
import S4Shape.V2.Prep.ScanCommentCoverage
import S4Shape.V2.Prep.ScanCommitCoverage
import S4Shape.V2.Prep.ScanContinuation
import S4Shape.V2.Prep.ScanCoverage
import S4Shape.V2.Prep.ScanDecimalCoverage
import S4Shape.V2.Prep.ScanDecimalRoute
import S4Shape.V2.Prep.ScanFragmentCoverage
import S4Shape.V2.Prep.ScanFrameBounds
import S4Shape.V2.Prep.ScanFrameEntry
import S4Shape.V2.Prep.ScanFrameModel
import S4Shape.V2.Prep.ScanFramePrefix
import S4Shape.V2.Prep.ScanFrameSource
import S4Shape.V2.Prep.ScanIdentCalls
import S4Shape.V2.Prep.ScanIdentEndpoints
import S4Shape.V2.Prep.ScanIdentFront
import S4Shape.V2.Prep.ScanIdentPrimitives
import S4Shape.V2.Prep.ScanIdentPunctuation
import S4Shape.V2.Prep.ScanIdentRoute
import S4Shape.V2.Prep.ScanLiteClosed
import S4Shape.V2.Prep.ScanLoopCoverage
import S4Shape.V2.Prep.ScanQuotedPrimitives
import S4Shape.V2.Prep.ScanQuotedRoute
import S4Shape.V2.Prep.ScanQuotedSimple
import S4Shape.V2.Prep.ScanRunCoverage
import S4Shape.V2.Prep.ScanSourceAssembly
import S4Shape.V2.Prep.ScanSourceRows
import S4Shape.V2.Prep.ScanTemplateClosed
import S4Shape.V2.Prep.ScanTemplateCoverage
import S4Shape.V2.Prep.ScanThresholdEntry
import S4Shape.V2.ScanJoint.SitesAssembly
import S4Shape.V2.ScanJoint.SitesCallerEntry
import S4Shape.V2.ScanJoint.SitesClosed
import S4Shape.V2.ScanJoint.SitesClosedHelpers
import S4Shape.V2.ScanJoint.SitesDetached
import S4Shape.V2.ScanJoint.SitesDetachedCalls
import S4Shape.V2.ScanJoint.SitesEmitBundle
import S4Shape.V2.ScanJoint.SitesEmitEffect
import S4Shape.V2.ScanJoint.SitesEmitExecution
import S4Shape.V2.ScanJoint.SitesEmitFrozen
import S4Shape.V2.ScanJoint.SitesEmitFrozenEffect
import S4Shape.V2.ScanJoint.SitesEmitInputs
import S4Shape.V2.ScanJoint.SitesEmitPrefix
import S4Shape.V2.ScanJoint.SitesEmitPrepare
import S4Shape.V2.ScanJoint.SitesEmitResources
import S4Shape.V2.ScanJoint.SitesEmitRun
import S4Shape.V2.ScanJoint.SitesEmitState
import S4Shape.V2.ScanJoint.SitesEmitTrace
import S4Shape.V2.ScanJoint.SitesEndpointAdmissions
import S4Shape.V2.ScanJoint.SitesEndpointDetached
import S4Shape.V2.ScanJoint.SitesEndpointEntries
import S4Shape.V2.ScanJoint.SitesEndpointExecution
import S4Shape.V2.ScanJoint.SitesEndpointInvocations
import S4Shape.V2.ScanJoint.SitesEndpointMaps
import S4Shape.V2.ScanJoint.SitesEndpointRestore
import S4Shape.V2.ScanJoint.SitesEndpointResume
import S4Shape.V2.ScanJoint.SitesEndpointSource
import S4Shape.V2.ScanJoint.SitesExecuteCommit
import S4Shape.V2.ScanJoint.SitesExecuteDecimal
import S4Shape.V2.ScanJoint.SitesExecuteIdent
import S4Shape.V2.ScanJoint.SitesExecuteIdentifier
import S4Shape.V2.ScanJoint.SitesExecutePunct
import S4Shape.V2.ScanJoint.SitesExecuteQuoted
import S4Shape.V2.ScanJoint.SitesExecuteRows
import S4Shape.V2.ScanJoint.SitesExecuteVendor
import S4Shape.V2.ScanJoint.SitesFrozenCalls
import S4Shape.V2.ScanJoint.SitesMapBounds
import S4Shape.V2.ScanJoint.SitesNumber
import S4Shape.V2.ScanJoint.SitesNumberInvocation
import S4Shape.V2.ScanJoint.SitesRestored
import S4Shape.V2.ScanJoint.SitesRestoredTrace
import S4Shape.V2.ScanJoint.SitesScalarReturn
import S4Shape.V2.ScanJoint.SitesStackSteps
import S4Shape.V2.ScanJoint.SitesStackSyntax
import S4Shape.V2.ScanJoint.SitesTargetCalls
import S4Shape.V2.ScanJoint.SitesTemplate
import S4Shape.V2.ScanJoint.SitesTemplateCoordinates
import S4Shape.V2.ScanJoint.SitesTemplateInvocation
import S4Shape.V2.ScanJoint.SitesTemplateRun
import S4Shape.V2.ScanJoint.SitesVendor
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit every recovered and resumed scan-lane module and pin the closed scan and root-only canonical assembly types.
namespace S4Shape.Callee.ScanCoverage.Audit
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

example : ScanSourceResources := scan_source_resources
example : S4Shape.V2.ScanRefines := S4Shape.V2.ScanJoint.Sites.scan_refines
example : S4Shape.V2.ScanJoint.ExactReplay :=
  S4Shape.V2.ScanJoint.replay_of_routes
    (S4Shape.V2.ScanJoint.Sites.execution_rows S4Shape.V2.ScanJoint.Sites.Emit.execution)
    S4Shape.V2.emit_refines S4Shape.V2.ident_refines
example : (S4Shape.V2.EmitRefines → S4Shape.V2.ScanRefines → S4Shape.V2.RootCompletes) →
    (S4Shape.V2.EmitRefines → S4Shape.V2.ScanRefines → S4Shape.V2.RootMemoryAgrees) →
    Refines lexerS3 S4Shape.V2.shapeImage.toArtifact :=
  S4Shape.V2.ScanJoint.Sites.canonical_refines_of_root_rows

run_cmd do
  let modules := #[
    `S4Shape.V2.Prep.ScanAdmissions,
    `S4Shape.V2.Prep.ScanCheckedCoverage,
    `S4Shape.V2.Prep.ScanClosed,
    `S4Shape.V2.Prep.ScanCommentCoverage,
    `S4Shape.V2.Prep.ScanCommitCoverage,
    `S4Shape.V2.Prep.ScanContinuation,
    `S4Shape.V2.Prep.ScanCoverage,
    `S4Shape.V2.Prep.ScanDecimalCoverage,
    `S4Shape.V2.Prep.ScanDecimalRoute,
    `S4Shape.V2.Prep.ScanFragmentCoverage,
    `S4Shape.V2.Prep.ScanFrameBounds,
    `S4Shape.V2.Prep.ScanFrameEntry,
    `S4Shape.V2.Prep.ScanFrameModel,
    `S4Shape.V2.Prep.ScanFramePrefix,
    `S4Shape.V2.Prep.ScanFrameSource,
    `S4Shape.V2.Prep.ScanIdentCalls,
    `S4Shape.V2.Prep.ScanIdentEndpoints,
    `S4Shape.V2.Prep.ScanIdentFront,
    `S4Shape.V2.Prep.ScanIdentPrimitives,
    `S4Shape.V2.Prep.ScanIdentPunctuation,
    `S4Shape.V2.Prep.ScanIdentRoute,
    `S4Shape.V2.Prep.ScanLiteClosed,
    `S4Shape.V2.Prep.ScanLoopCoverage,
    `S4Shape.V2.Prep.ScanQuotedPrimitives,
    `S4Shape.V2.Prep.ScanQuotedRoute,
    `S4Shape.V2.Prep.ScanQuotedSimple,
    `S4Shape.V2.Prep.ScanRunCoverage,
    `S4Shape.V2.Prep.ScanSourceAssembly,
    `S4Shape.V2.Prep.ScanSourceRows,
    `S4Shape.V2.Prep.ScanTemplateClosed,
    `S4Shape.V2.Prep.ScanTemplateCoverage,
    `S4Shape.V2.Prep.ScanThresholdEntry,
    `S4Shape.V2.ScanJoint.SitesAssembly,
    `S4Shape.V2.ScanJoint.SitesCallerEntry,
    `S4Shape.V2.ScanJoint.SitesClosed,
    `S4Shape.V2.ScanJoint.SitesClosedHelpers,
    `S4Shape.V2.ScanJoint.SitesDetached,
    `S4Shape.V2.ScanJoint.SitesDetachedCalls,
    `S4Shape.V2.ScanJoint.SitesEmitBundle,
    `S4Shape.V2.ScanJoint.SitesEmitEffect,
    `S4Shape.V2.ScanJoint.SitesEmitExecution,
    `S4Shape.V2.ScanJoint.SitesEmitFrozen,
    `S4Shape.V2.ScanJoint.SitesEmitFrozenEffect,
    `S4Shape.V2.ScanJoint.SitesEmitInputs,
    `S4Shape.V2.ScanJoint.SitesEmitPrefix,
    `S4Shape.V2.ScanJoint.SitesEmitPrepare,
    `S4Shape.V2.ScanJoint.SitesEmitResources,
    `S4Shape.V2.ScanJoint.SitesEmitRun,
    `S4Shape.V2.ScanJoint.SitesEmitState,
    `S4Shape.V2.ScanJoint.SitesEmitTrace,
    `S4Shape.V2.ScanJoint.SitesEndpointAdmissions,
    `S4Shape.V2.ScanJoint.SitesEndpointDetached,
    `S4Shape.V2.ScanJoint.SitesEndpointEntries,
    `S4Shape.V2.ScanJoint.SitesEndpointExecution,
    `S4Shape.V2.ScanJoint.SitesEndpointInvocations,
    `S4Shape.V2.ScanJoint.SitesEndpointMaps,
    `S4Shape.V2.ScanJoint.SitesEndpointRestore,
    `S4Shape.V2.ScanJoint.SitesEndpointResume,
    `S4Shape.V2.ScanJoint.SitesEndpointSource,
    `S4Shape.V2.ScanJoint.SitesExecuteCommit,
    `S4Shape.V2.ScanJoint.SitesExecuteDecimal,
    `S4Shape.V2.ScanJoint.SitesExecuteIdent,
    `S4Shape.V2.ScanJoint.SitesExecuteIdentifier,
    `S4Shape.V2.ScanJoint.SitesExecutePunct,
    `S4Shape.V2.ScanJoint.SitesExecuteQuoted,
    `S4Shape.V2.ScanJoint.SitesExecuteRows,
    `S4Shape.V2.ScanJoint.SitesExecuteVendor,
    `S4Shape.V2.ScanJoint.SitesFrozenCalls,
    `S4Shape.V2.ScanJoint.SitesMapBounds,
    `S4Shape.V2.ScanJoint.SitesNumber,
    `S4Shape.V2.ScanJoint.SitesNumberInvocation,
    `S4Shape.V2.ScanJoint.SitesRestored,
    `S4Shape.V2.ScanJoint.SitesRestoredTrace,
    `S4Shape.V2.ScanJoint.SitesScalarReturn,
    `S4Shape.V2.ScanJoint.SitesStackSteps,
    `S4Shape.V2.ScanJoint.SitesStackSyntax,
    `S4Shape.V2.ScanJoint.SitesTargetCalls,
    `S4Shape.V2.ScanJoint.SitesTemplate,
    `S4Shape.V2.ScanJoint.SitesTemplateCoordinates,
    `S4Shape.V2.ScanJoint.SitesTemplateInvocation,
    `S4Shape.V2.ScanJoint.SitesTemplateRun,
    `S4Shape.V2.ScanJoint.SitesVendor]
  let standard := #[``propext,``Classical.choice,``Quot.sound]
  let env ← getEnv
  let mut definitions : Nat := 0
  let mut theorems : Nat := 0
  for (name,info) in env.constants.toList do
    let ours := match env.getModuleIdxFor? name with
      | some index => modules.contains env.header.moduleNames[index.toNat]!
      | none => false
    if ours then
      match info with
      | .axiomInfo _ => throwError "scan-lane axiom: {name}"
      | .thmInfo _ | .defnInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        match info with
        | .thmInfo _ => theorems := theorems+1
        | _ => definitions := definitions+1
      | _ => pure ()
  logInfo m!"Scan-lane audit: {modules.size} modules, {theorems} theorem cones, {definitions} definition cones; zero admissions and only the standard three axioms."

#print axioms S4Shape.Callee.ScanCoverage.scan_source_resources
#print axioms S4Shape.Callee.ScanCoverage.literal_scan_call_sites
#print axioms S4Shape.Callee.ScanCoverage.literal_scan_refines
#print axioms S4Shape.V2.ScanJoint.Sites.vendor_execution
#print axioms S4Shape.V2.ScanJoint.Sites.ident_execution
#print axioms S4Shape.V2.ScanJoint.Sites.Emit.execution
#print axioms S4Shape.V2.ScanJoint.Sites.scan_refines
#print axioms S4Shape.V2.ScanJoint.Sites.scan_stores
#print axioms S4Shape.V2.ScanJoint.Sites.canonical_refines_of_root_rows
end S4Shape.Callee.ScanCoverage.Audit
