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

/-! [observed] Every frozen slice of `Slices.lean`, each proved in its own module,
assembled into the bundle and the universal headline.
-- @ref LLP 0002.003.001#717-the-layout-proof-statements-frozen-p-store-proved — the frozen split, proved slice by slice.
-/
namespace Layout.Dscan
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

#print axioms slices_proved
#print axioms headline
end Layout.Dscan
