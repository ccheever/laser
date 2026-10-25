import Validator.Lower.FragmentV1Alloc.Lexer
import Validator.Lower.FragmentV1.CertificateLexer

/-!
[observed] Compilation and certification are closed static facts about the image.
-- @ref LLP 0002.003#34-producers — expose the exact checked allocation without a caller premise.
-/
namespace Validator.S3
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 16384

def lexerMachine := lexerImage.machine

theorem lexer_compiles_with : compiler.compile_with lexerS3 lexerAllocation = .ok lexerImage := by
  -- The static witness avoids re-evaluating the closed compiler projection
  -- while checking definitional equality of these two compilation APIs.
  obtain ⟨candidate, compiled⟩ := placementSound.2 lexerS3 lexerImage lexer_compiles
  have allocation := (placementSound.1 lexerS3 candidate lexerImage compiled).2.2.1
  have same : candidate = lexerAllocation := allocation.symm.trans lexerImage_allocation
  subst candidate
  exact compiled

theorem lexer_compatible : FragmentV1Machine.Compatible lexerImage.toArtifact lexerS3 :=
  (placementSound.1 lexerS3 lexerAllocation lexerImage lexer_compiles_with).2.2.2.1

theorem lexer_coverage : FragmentV1Machine.Coverage lexerS3 lexerImage.toArtifact :=
  FragmentV1Machine.universal_coverage _ lexer_compatible

end Validator.S3
