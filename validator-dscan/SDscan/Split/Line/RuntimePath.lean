import SDscan.Split.Line.SourcePrefix

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — safe executed prefixes preserve placement for either image.
namespace SDscan.Split.Line
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine

theorem runtime_path (image : Image) (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 image state) (safe : Word.Safe code state) :
    SClean.ExecutablePath.Runtime lexerS3 image (Word.execute code state) := by
  induction code generalizing state with
  | nil => exact runtime
  | cons instruction rest ih => exact ih _ (runtime.after instruction safe.1) safe.2

#print axioms runtime_path
end SDscan.Split.Line
