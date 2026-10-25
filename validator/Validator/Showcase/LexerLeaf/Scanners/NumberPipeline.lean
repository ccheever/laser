import Validator.Showcase.LexerLeaf.Scanners.NumberFinalModel
import Validator.Showcase.LexerLeaf.Scanners.NumberExponentPrefix
import Validator.Showcase.LexerLeaf.Scanners.NumberTailCertificates

/-!
[inferred] Continuations expose frozen phase order while retaining scope-local returns.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact frozen numeric control composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def numberThen (a : EntryInput) (stmt : Stmt) (post : NumericPost) : NumericPost := fun flow f st callers =>
  match flow with
  | .normal => numberWP a stmt post f st callers
  | .returned vs => post (.returned vs) f st callers
  | .breakLoop => post .breakLoop f st callers
  | .continueLoop => post .continueLoop f st callers

def numberPipeline (a : EntryInput) (stmts : List Stmt) (post : NumericPost) : NumericPost :=
  stmts.foldr (numberThen a) post

def numberExponentCode : Stmt := .seq numberExpPhase0 (.seq numberExpPhase1 (.seq numberExpPhase2 (.seq numberExpPhase3 numberExpPhase4)))

 theorem number_body_pipeline (a : EntryInput) (post : NumericPost) :
    numberWP a LaserFragment.fn_938.body post =
      numberWP a numberPhase0 (numberPipeline a [numberPhase1,numberPhase2,numberPhase3,numberPhase4,numberPhase5,
        numberPhase6,numberPhase7,numberPhase8,numberPhase9,numberPhase10,numberPhase11,numberPhase12] post) := rfl

 theorem number_exponent_pipeline (a : EntryInput) (post : NumericPost) :
    numberWP a numberExponentCode post = numberWP a numberExpPhase0
      (numberPipeline a [numberExpPhase1,numberExpPhase2,numberExpPhase3,numberExpPhase4] post) := rfl

 theorem number_after_sign (shape : NumberShape a m begin finish marker expStart) :
    numberAfterSign a m (marker+1) = expStart := by
  rcases shape.sign with ⟨he,hp,hm⟩|⟨he,hb⟩
  · simp [numberAfterSign,hp,hm,he]
  · simp [numberAfterSign,hb,he]

#print axioms number_body_pipeline
end Validator.Showcase.FragmentV1.Lexer.Scanners
