import Layout.Dscan.SlicePR.Domain
import SDscan.Split.Bridge.Prefix

/-! [inferred] Recover the complete monitor from a deterministic prefix policy.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — monitor one actual decoded path.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false

theorem prefix_path (image : Image) (initial : FragmentV1Machine.State)
    (policy : Instr → FragmentV1Machine.State → Prop)
    (atPrefix : PrefixPolicy image initial policy) (code : List Instr)
    (decoded : Word.Decodes code initial) (inCode : Word.InCode image.toArtifact code initial) :
    PolicyPath policy code initial := by
  have go : ∀ rest head, Word.Decodes head initial → Word.InCode image.toArtifact head initial →
      Word.Decodes rest (Word.execute head initial) → Word.InCode image.toArtifact rest (Word.execute head initial) →
      PolicyPath policy rest (Word.execute head initial) := by
    intro rest
    induction rest with
    | nil => intros; trivial
    | cons i rest ih =>
      intro head headDecoded headCode restDecoded restCode
      refine ⟨atPrefix head i headDecoded headCode restDecoded.1 restCode.1,?_⟩
      have next := ih (head++[i])
        ((Word.decodes_append ..).mpr ⟨headDecoded,restDecoded.1,trivial⟩)
        ((Word.inCode_append ..).mpr ⟨headCode,restCode.1,trivial⟩)
      simpa only [Word.execute_append,Word.execute] using next
        (by simpa only [Word.execute_append,Word.execute] using restDecoded.2)
        (by simpa only [Word.execute_append,Word.execute] using restCode.2)
  exact go code [] trivial trivial decoded inCode

end Layout.Dscan.SlicePR
