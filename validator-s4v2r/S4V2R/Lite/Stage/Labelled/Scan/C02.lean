import S4V2R.Lite.Stage.Labelled.Scan.C01

-- @ref LLP 0002.003#34-producers — split scan label-map normalization into insertion slices.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerScanItems02 : List Encode.Item := lexerLowered17.items.reverse.drop 2048 |>.take 1024
def lexerScanLabels02 : Labels × Nat := labels%
  (gatherLabels lexerScanItems02 lexerScanLabels01.2 lexerScanLabels01.1)
theorem lexerScanLabels02_eq :
    gatherLabels lexerScanItems02 lexerScanLabels01.2 lexerScanLabels01.1 = .ok lexerScanLabels02 := by
  snapshot_rfl
#print axioms lexerScanLabels02_eq
end S4V2R.Lite.Stage
