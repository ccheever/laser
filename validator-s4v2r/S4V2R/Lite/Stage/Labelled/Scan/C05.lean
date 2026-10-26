import S4V2R.Lite.Stage.Labelled.Scan.C04

-- @ref LLP 0002.003#34-producers — split scan label-map normalization into insertion slices.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerScanItems05 : List Encode.Item := lexerLowered17.items.reverse.drop 5120 |>.take 1024
def lexerScanLabels05 : Labels × Nat := labels%
  (gatherLabels lexerScanItems05 lexerScanLabels04.2 lexerScanLabels04.1)
theorem lexerScanLabels05_eq :
    gatherLabels lexerScanItems05 lexerScanLabels04.2 lexerScanLabels04.1 = .ok lexerScanLabels05 := by
  snapshot_rfl
#print axioms lexerScanLabels05_eq
end S4V2R.Lite.Stage
