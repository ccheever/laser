import S4V2R.Lite.Stage.Labelled.Scan.C03

-- @ref LLP 0002.003#34-producers — split scan label-map normalization into insertion slices.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerScanItems04 : List Encode.Item := lexerLowered17.items.reverse.drop 4096 |>.take 1024
def lexerScanLabels04 : Labels × Nat := labels%
  (gatherLabels lexerScanItems04 lexerScanLabels03.2 lexerScanLabels03.1)
theorem lexerScanLabels04_eq :
    gatherLabels lexerScanItems04 lexerScanLabels03.2 lexerScanLabels03.1 = .ok lexerScanLabels04 := by
  snapshot_rfl
#print axioms lexerScanLabels04_eq
end S4V2R.Lite.Stage
