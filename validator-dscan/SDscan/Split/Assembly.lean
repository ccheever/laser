import SDscan.SourceWitness
import SPromote.CompletionUnique

/-! [inferred] Four exact completion transfers compose after the closed shape
headline. These are the only open hypotheses; no row is declared true here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — conditional canonical assembly, with no additional input contract.
-/
namespace SDscan.Split
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem refines_of_transfer (cut : Fin 4)
    (sourceRefines : Refines lexerS3 (before cut).toArtifact) (row : TransferRow cut) :
    Refines lexerS3 (after cut).toArtifact := by
  refine ⟨sourceRefines.1,compatible ⟨cut.val+1,by omega⟩,coverage ⟨cut.val+1,by omega⟩,?_⟩
  intro a memory target contract machine entry
  obtain ⟨run,aEq,memoryEq,targetEq,ir,irFuel,irResult,started,irRun,irObserved,irSafe,irImmutable⟩ :=
    SourceWitness.paired cut sourceRefines a memory target contract machine entry
  have completion := row run
  rw [aEq,targetEq] at completion
  obtain ⟨fuel,final,ran,normal,machineObserved,dataSafe,fetched,external,sp,link,immutable,framed,reserved⟩ := completion
  have snapshot : target.entry.machine = target.machine := by rw [entry.canonical]; rfl
  have rawLink : (after cut).machine.linkRestored target final := by
    change final.machine.x 30 = target.machine.x 30
    rw [←snapshot]; exact link
  refine ⟨ir,started,⟨entry.extent,entry.placed,irFuel,fuel,irResult,final,run.observation,
    irRun,irObserved,ran,normal,machineObserved,irSafe,irImmutable,dataSafe,fetched,external,sp,rawLink,immutable⟩,?_⟩
  intro otherFuel otherFinal otherRun otherExternal
  obtain ⟨budgets,finals⟩ := SPromote.CompletionUnique.equal (after cut).words target fuel otherFuel final otherFinal ran otherRun external otherExternal
  subst otherFinal
  rw [snapshot] at framed
  exact ⟨framed,by simpa only [←budgets] using reserved⟩

theorem lexer_dscan_refines_of_rows (helper : HelperIdentRow) (inlineIdent : InlineIdentRow)
    (quote : QuoteRow) (line : LineRow) : Refines lexerS3 dscanImage.toArtifact := by
  have shape : Refines lexerS3 (before 0).toArtifact := SShape.lexer_shaped_refines
  have first := refines_of_transfer 0 shape helper
  have second := refines_of_transfer 1 first inlineIdent
  have third := refines_of_transfer 2 second quote
  exact refines_of_transfer 3 third line

#print axioms refines_of_transfer
#print axioms lexer_dscan_refines_of_rows
end SDscan.Split
