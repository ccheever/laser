import S4V2R.Lite.Stage.Labelled.Scan.C00

-- @ref LLP 0002.003#34-producers — split scan label-map normalization into insertion slices.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerScanItems01 : List Encode.Item := lexerLowered17.items.reverse.drop 1024 |>.take 1024
def lexerScanLabels01 : Labels × Nat := labels%
  (gatherLabels lexerScanItems01 lexerScanLabels00.2 lexerScanLabels00.1)
theorem lexerScanLabels01_eq :
    gatherLabels lexerScanItems01 lexerScanLabels00.2 lexerScanLabels00.1 = .ok lexerScanLabels01 := by
  snapshot_rfl
#print axioms lexerScanLabels01_eq
end S4V2R.Lite.Stage
