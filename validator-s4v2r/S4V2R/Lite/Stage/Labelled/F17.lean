import S4V2R.Lite.Stage.Labelled.Scan.C07
import S4Homes.R1.ResolvedSupport

-- @ref LLP 0002.003#34-producers — split scan label-map normalization into insertion slices.
namespace S4V2R.Lite.Stage
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels17 : Labels × Nat := lexerScanLabels07

theorem lexerScanItemChunks : lexerLowered17.items.reverse = lexerScanItems00 ++ (lexerScanItems01 ++ (lexerScanItems02 ++ (lexerScanItems03 ++ (lexerScanItems04 ++ (lexerScanItems05 ++ (lexerScanItems06 ++ (lexerScanItems07 ++ (([]))))))))) := by
  snapshot_rfl

theorem lexerLabels17_eq :
    gatherLabels lexerLowered17.items.reverse lexerLabels16.2 lexerLabels16.1 = .ok lexerLabels17 := by
  rw [lexerScanItemChunks]
  rw [S4Homes.R1.gatherLabels_append_ok lexerScanLabels00_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels01_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels02_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels03_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels04_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels05_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels06_eq, S4Homes.R1.gatherLabels_append_ok lexerScanLabels07_eq]
  rfl

#print axioms lexerLabels17_eq
end S4V2R.Lite.Stage
