import SClean.StatementPins

/-!
[inferred] Report dependencies of the concrete closed support interfaces.
The unconditional requested headline is printed only if present; its absence
is explicitly reported and the strict CheckHeadline.lean command still fails.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — distinguish checked support axioms from an absent headline.
-/
#print axioms SClean.IRComplete.transport
#print axioms SClean.IRComplete.replay
#print axioms SClean.CertificateSound.values
#print axioms SClean.CertificateSound.flow
#print axioms SClean.SourceRows.row
#print axioms SClean.JointRows.ordinary
#print axioms SClean.JointLoad.retained
#print axioms SClean.JointStore.interpret
#print axioms SClean.lexer_clean_refines_of_forward_simulation

#print axioms SClean.Boundary.initial
#print axioms SClean.ReferencePath.paired
#print axioms SClean.ReadShapeSound.retained
#print axioms SClean.StoreSafety.allowed
#print axioms SClean.PrivateLoadSafety.allowed
#print axioms SClean.EndpointABI.frame
#print axioms SClean.lexer_clean_refines_of_path_lift
#print axioms SClean.TableFold.checked
#print axioms SClean.TableStability.execute
#print axioms SClean.JointControl.carried
#print axioms SClean.MappedControl.conditional
#print axioms SClean.ReturnSelection.mapped
#print axioms SClean.ClassifiedOrigins.store
#print axioms SClean.ThresholdGuard.bound
#print axioms SClean.PromotionWitness.paired
#print axioms SClean.ReferenceScopedPath.paired
#print axioms SClean.lexer_clean_refines_of_scoped_path_lift
#print axioms SClean.PoolLoadSafety.byte
#print axioms SClean.BorrowedReadComplete.checked
#print axioms SClean.BorrowedReadSound.value
#print axioms SClean.BorrowedReadTrace.checked_prefix
#print axioms SClean.ThresholdContinuation.bound
#print axioms SClean.TargetReadDemand.source_result
#print axioms SClean.BorrowedReadRows.value

open Lean Elab Command in
run_cmd do
  if (← getEnv).contains `SClean.lexer_clean_refines then
    elabCommand (← `(command| #print axioms SClean.lexer_clean_refines))
  else
    logWarning "Unconditional headline absent: its axiom check is NOT SATISFIED"
