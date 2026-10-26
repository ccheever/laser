import S4Shape.V2.Prep.RootActivation
import S4Shape.V2.Prep.RootAtomicCoverage
import S4Shape.V2.Prep.RootCallFreeCoverage
import S4Shape.V2.Prep.RootCallFreeEpoch
import S4Shape.V2.Prep.RootCallUniqueness
import S4Shape.V2.Prep.RootChoiceCoverage
import S4Shape.V2.Prep.RootClearLoopCoverage
import S4Shape.V2.Prep.RootClosed
import S4Shape.V2.Prep.RootCoverage
import S4Shape.V2.Prep.RootCoveredPaths
import S4Shape.V2.Prep.RootCoveredStages
import S4Shape.V2.Prep.RootDeclarationCallCoverage
import S4Shape.V2.Prep.RootDeclarationCoverage
import S4Shape.V2.Prep.RootDeclarationPrepCoverage
import S4Shape.V2.Prep.RootDeclarationYesCoverage
import S4Shape.V2.Prep.RootDedentBodyCoverage
import S4Shape.V2.Prep.RootDedentLoopCoverage
import S4Shape.V2.Prep.RootEmitCallCoverage
import S4Shape.V2.Prep.RootEofAdmission
import S4Shape.V2.Prep.RootEofBodyCoverage
import S4Shape.V2.Prep.RootEofDedentClosed
import S4Shape.V2.Prep.RootEofLoopCoverage
import S4Shape.V2.Prep.RootEofLoopEntry
import S4Shape.V2.Prep.RootEofResources
import S4Shape.V2.Prep.RootFallbackCoverage
import S4Shape.V2.Prep.RootFlowAfterTarget
import S4Shape.V2.Prep.RootFlowTails
import S4Shape.V2.Prep.RootIndentEmitCoverage
import S4Shape.V2.Prep.RootIndentEqualCoverage
import S4Shape.V2.Prep.RootIndentFinishCoverage
import S4Shape.V2.Prep.RootIndentNestedCoverage
import S4Shape.V2.Prep.RootIndentPushCoverage
import S4Shape.V2.Prep.RootIndentTabCoverage
import S4Shape.V2.Prep.RootIndentationCoverage
import S4Shape.V2.Prep.RootInitCoverage
import S4Shape.V2.Prep.RootIsolatedSegments
import S4Shape.V2.Prep.RootLocalPrefix
import S4Shape.V2.Prep.RootNewlineCoverage
import S4Shape.V2.Prep.RootNormalDedentCoverage
import S4Shape.V2.Prep.RootPhysicalCoverage
import S4Shape.V2.Prep.RootPhysicalFrontCoverage
import S4Shape.V2.Prep.RootPopDedentCoverage
import S4Shape.V2.Prep.RootPopPrepareCoverage
import S4Shape.V2.Prep.RootRangeCoverage
import S4Shape.V2.Prep.RootRecoveryAdvance
import S4Shape.V2.Prep.RootRecoveryBreak
import S4Shape.V2.Prep.RootRecoveryCoverage
import S4Shape.V2.Prep.RootRecoveryDepth
import S4Shape.V2.Prep.RootRecoveryFields
import S4Shape.V2.Prep.RootRecoveryFinish
import S4Shape.V2.Prep.RootRecoveryIncrement
import S4Shape.V2.Prep.RootRecoveryPrimitives
import S4Shape.V2.Prep.RootRecoveryRestore
import S4Shape.V2.Prep.RootReinsertCoverage
import S4Shape.V2.Prep.RootScanTailCoverage
import S4Shape.V2.Prep.RootSnapshotBlocks
import S4Shape.V2.Prep.RootSnapshotCoverage
import S4Shape.V2.Prep.RootStructuralBlocks
import S4Shape.V2.Prep.RootStructuralCoverage
import S4Shape.V2.Prep.RootSuccessCoverage
import S4Shape.V2.Prep.RootTrimLocal
import S4Shape.V2.Prep.RootLiteClosed
import Lean

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — audit every new root-source proof and definition cone.
namespace S4Shape.Callee.RootSourceAudit
open Lean Elab Command
set_option maxRecDepth 100000
set_option maxHeartbeats 0
set_option Elab.async false

run_cmd do
  let modules := #[
    `S4Shape.V2.Prep.RootLiteClosed,
    `S4Shape.V2.Prep.RootActivation,
    `S4Shape.V2.Prep.RootAtomicCoverage,
    `S4Shape.V2.Prep.RootCallFreeCoverage,
    `S4Shape.V2.Prep.RootCallFreeEpoch,
    `S4Shape.V2.Prep.RootCallUniqueness,
    `S4Shape.V2.Prep.RootChoiceCoverage,
    `S4Shape.V2.Prep.RootClearLoopCoverage,
    `S4Shape.V2.Prep.RootClosed,
    `S4Shape.V2.Prep.RootCoverage,
    `S4Shape.V2.Prep.RootCoveredPaths,
    `S4Shape.V2.Prep.RootCoveredStages,
    `S4Shape.V2.Prep.RootDeclarationCallCoverage,
    `S4Shape.V2.Prep.RootDeclarationCoverage,
    `S4Shape.V2.Prep.RootDeclarationPrepCoverage,
    `S4Shape.V2.Prep.RootDeclarationYesCoverage,
    `S4Shape.V2.Prep.RootDedentBodyCoverage,
    `S4Shape.V2.Prep.RootDedentLoopCoverage,
    `S4Shape.V2.Prep.RootEmitCallCoverage,
    `S4Shape.V2.Prep.RootEofAdmission,
    `S4Shape.V2.Prep.RootEofBodyCoverage,
    `S4Shape.V2.Prep.RootEofDedentClosed,
    `S4Shape.V2.Prep.RootEofLoopCoverage,
    `S4Shape.V2.Prep.RootEofLoopEntry,
    `S4Shape.V2.Prep.RootEofResources,
    `S4Shape.V2.Prep.RootFallbackCoverage,
    `S4Shape.V2.Prep.RootFlowAfterTarget,
    `S4Shape.V2.Prep.RootFlowTails,
    `S4Shape.V2.Prep.RootIndentEmitCoverage,
    `S4Shape.V2.Prep.RootIndentEqualCoverage,
    `S4Shape.V2.Prep.RootIndentFinishCoverage,
    `S4Shape.V2.Prep.RootIndentNestedCoverage,
    `S4Shape.V2.Prep.RootIndentPushCoverage,
    `S4Shape.V2.Prep.RootIndentTabCoverage,
    `S4Shape.V2.Prep.RootIndentationCoverage,
    `S4Shape.V2.Prep.RootInitCoverage,
    `S4Shape.V2.Prep.RootIsolatedSegments,
    `S4Shape.V2.Prep.RootLocalPrefix,
    `S4Shape.V2.Prep.RootNewlineCoverage,
    `S4Shape.V2.Prep.RootNormalDedentCoverage,
    `S4Shape.V2.Prep.RootPhysicalCoverage,
    `S4Shape.V2.Prep.RootPhysicalFrontCoverage,
    `S4Shape.V2.Prep.RootPopDedentCoverage,
    `S4Shape.V2.Prep.RootPopPrepareCoverage,
    `S4Shape.V2.Prep.RootRangeCoverage,
    `S4Shape.V2.Prep.RootRecoveryAdvance,
    `S4Shape.V2.Prep.RootRecoveryBreak,
    `S4Shape.V2.Prep.RootRecoveryCoverage,
    `S4Shape.V2.Prep.RootRecoveryDepth,
    `S4Shape.V2.Prep.RootRecoveryFields,
    `S4Shape.V2.Prep.RootRecoveryFinish,
    `S4Shape.V2.Prep.RootRecoveryIncrement,
    `S4Shape.V2.Prep.RootRecoveryPrimitives,
    `S4Shape.V2.Prep.RootRecoveryRestore,
    `S4Shape.V2.Prep.RootReinsertCoverage,
    `S4Shape.V2.Prep.RootScanTailCoverage,
    `S4Shape.V2.Prep.RootSnapshotBlocks,
    `S4Shape.V2.Prep.RootSnapshotCoverage,
    `S4Shape.V2.Prep.RootStructuralBlocks,
    `S4Shape.V2.Prep.RootStructuralCoverage,
    `S4Shape.V2.Prep.RootSuccessCoverage,
    `S4Shape.V2.Prep.RootTrimLocal]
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
      | .axiomInfo _ => throwError "root-source axiom: {name}"
      | .thmInfo _ | .defnInfo _ =>
        let axioms ← collectAxioms name
        unless axioms.all standard.contains do
          throwError "{name}: nonstandard axioms/admissions {axioms.toList}"
        match info with
        | .thmInfo _ => theorems := theorems+1
        | _ => definitions := definitions+1
      | _ => pure ()
  logInfo m!"Root-source audit: {modules.size} modules, {theorems} theorem cones, {definitions} definition cones; zero admissions and only the standard three axioms."

end S4Shape.Callee.RootSourceAudit
