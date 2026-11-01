import Layout.Dscan.Assembly
import Layout.Dscan.SliceM.Proof
import Layout.Dscan.SliceA.Proof
import Layout.Dscan.SliceS.Proof
import Layout.Dscan.SliceT.Proof
import Layout.Dscan.SlicePF.Proof
import Layout.Dscan.SlicePR.Proof
import Layout.Dscan.PStore.Proof
import Layout.Dscan.SliceN.Proof
import Layout.Dscan.SliceB.Proof
import Layout.Dscan.SliceD.Proof
import Layout.Dscan.SliceR.Proof
import Layout.Dscan.SliceC.Proof
import Layout.Dscan.SliceL.Proof
import Layout.Dscan.SliceE.Proof
import Layout.Dscan.SliceG.Proof

/-! [observed] Every frozen slice of `Slices.lean`, each proved in its own module,
assembled into the bundle and the universal headline.
-- @ref LLP 0002.003.001#717-the-layout-proof-statements-frozen-p-store-proved — the frozen split, proved slice by slice.
-/
namespace Layout.Dscan
open Validator Showcase.FragmentV1
set_option autoImplicit false

theorem slices_proved : Slices where
  metadata := SliceM.proof
  entry := SliceA.proof
  source := SliceS.proof
  typing := SliceT.proof
  frame := SlicePF.proof
  indirectReads := SlicePR.proof
  indirectStores := PStore.proof
  initial := SliceN.proof
  adapters := SliceB.proof
  data := SliceD.proof
  address := SliceR.proof
  flow := SliceC.proof
  link := SliceL.proof
  endpoint := SliceE.proof

/-- Every candidate the frozen checker accepts refines the S3 lexer. -/
theorem headline : Headline := headline_of_slices slices_proved

/-- The measured v2 laid-out dscan image (payload SHA-256 `90dbcda6…`,
`showcase/lexer/arm-d/image/dscan-layout-unproved/`) refines the S3 lexer.
[observed] The words and map are bound to the hand-off files by
`SliceG/ByteBinding.py`. The measured executable `dscan-layout2` and its
SHA-256 (`6ec55c74…`, named in the hand-off README) are not inputs to this
theorem and are not re-checked here. -/
theorem lexer_layout_dscan_refines :
    Refines lexerS3 (Candidate.image ⟨SliceG.words, SliceG.map⟩).toArtifact :=
  SliceG.lexer_layout_refines slices_proved

#print axioms slices_proved
#print axioms headline
#print axioms lexer_layout_dscan_refines
end Layout.Dscan
