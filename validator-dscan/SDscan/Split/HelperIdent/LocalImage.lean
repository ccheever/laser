import SDscan.Split.HelperIdent.Code
import SDscan.Split.HelperIdent.Framing
import SPromote.DecodeSound

/-! [inferred] A local intention list for stage 1. Only proof metadata is added;
the artifact, runner, entry and complete bytes remain definitionally unchanged.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ordinary path lemmas can be used without changing the frozen artifact.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def codeChunks : Array (Array Instr) := SShape.bundle.code
  |>.set! 28 (helper_code% 1 1792 64)
  |>.set! 29 (helper_code% 1 1856 64)

def localImage : Image := {after 0 with intentions := codeChunks.toList.flatMap Array.toList}

theorem local_artifact : localImage.toArtifact = (after 0).toArtifact := rfl
theorem local_instruction_count : localImage.intentions.length = 4359 := by decide +kernel

theorem unchanged_chunks : ∀ j : Fin 69, j.val ≠ 28 → j.val ≠ 29 →
    ImageData.stage1[j.val] = SShape.bundle.words[j.val] ∧ codeChunks[j.val] = SShape.bundle.code[j.val] := by
  decide +kernel

theorem local_reserved : ∀ instruction ∈ localImage.intentions, ReservedInstruction instruction := by
  have check : localImage.intentions.all reservedCheck = true := by decide +kernel
  intro instruction member
  exact reservedCheck_sound instruction (List.all_eq_true.mp check instruction member)

end SDscan.Split.HelperIdent
