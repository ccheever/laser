import SDscan.Split.InlineIdent.ScalarHelper.LookFollow
import SDscan.Split.InlineIdent.ScalarHelper.FollowRead

/-! [inferred] Transport the small inline subpaths to the uniform source getter.
-- @ref LLP 0002.003#34-producers — preserve the same literal instructions and PCs across local proof modules.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem scalar_map_helper (indices : List Nat)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1889) :
    indices.map scalarGet = indices.map atScalar :=
  List.map_congr_left fun index member => scalar_get_helper index (bounds index member).1 (bounds index member).2

theorem scalar_follow_helper (indices : List Nat) (base : Addr) (s : Arm64.State)
    (bounds : ∀ index ∈ indices, 1832 ≤ index ∧ index < 1889)
    (followed : Follows atScalar base indices s) : Follows scalarGet base indices s :=
  (follows_congr atScalar scalarGet base indices s
    (fun index member => (scalar_get_helper index (bounds index member).1 (bounds index member).2).symm)).mp followed

theorem scalar_read_source_pin : scalarReadIndices.map scalarGet = scalarReadCode :=
  (scalar_map_helper _ (by decide +kernel)).trans scalar_read_pin

theorem scalar_word_source_pin : scalarWordIndices.map scalarGet = scalarWordPath :=
  (scalar_map_helper _ (by decide +kernel)).trans scalar_word_path_pin

theorem scalar_stop_source_pin : scalarOrdinaryStopIndices.map scalarGet = scalarOrdinaryStopPath :=
  (scalar_map_helper _ (by decide +kernel)).trans scalar_ordinary_stop_pin

#print axioms scalar_read_source_pin
end SDscan.Split.InlineIdent.ScalarHelper
