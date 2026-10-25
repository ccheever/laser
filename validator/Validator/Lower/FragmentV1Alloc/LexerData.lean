import Validator.Lower.FragmentV1Alloc.ImageSnapshot

-- @ref LLP 0002.003#34-producers — untrusted candidate data; equalities are checked separately.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerImage : Image := lexer_image%

def lexerResolved : Resolved := ⟨lexerImage.intentions, lexerImage.nodes, lexerImage.calls⟩

theorem lexerImage_allocation : lexerImage.allocation = lexerAllocation := rfl
theorem lexerImage_frameBytes : lexerImage.frameBytes = 25904 := rfl
theorem lexerImage_frameAlign : lexerImage.frameAlign = 16 := rfl
theorem lexerImage_codeWords : lexerImage.codeWords = 17707 := rfl

theorem lexerResolved_eq : lexerResolved = lexerResolvedData := by snapshot_rfl

theorem lexer_resolved_image : resolveSymbolic lexerS3 lexerSymbolic = .ok lexerResolved := by
  rewrite [lexerResolved_eq]
  exact lexer_resolved

theorem lexerImage_intentions_length : lexerImage.intentions.length = 17707 := by snapshot_rfl

end Validator.Lower.FragmentV1Alloc
