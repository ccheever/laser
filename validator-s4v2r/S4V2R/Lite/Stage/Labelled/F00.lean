import S4V2R.Lite.Stage.ResolutionSnapshot

-- @ref LLP 0002.003#34-producers — kernel-check one function's label-map extension.
namespace S4V2R.Lite.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerLabels00 : Labels × Nat := labels% (gatherLabels lexerLowered00.items.reverse 0 {})

theorem lexerLabels00_eq : gatherLabels lexerLowered00.items.reverse 0 {} = .ok lexerLabels00 := by
  snapshot_rfl

#print axioms lexerLabels00_eq
end S4V2R.Lite.Stage
