import STune.Split.Control.FlowChecks

/-!
[inferred] Checked local shapes expose scalar read domains, real call sites
and unmodified control coordinates.
-- @ref LLP 0002.003#34-producers — use literal side conditions rather than implicit producer restrictions.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem flow_0 : flowChunk 0 = true := by decide +kernel
theorem flow_1 : flowChunk 1 = true := by decide +kernel
theorem flow_2 : flowChunk 2 = true := by decide +kernel
theorem flow_3 : flowChunk 3 = true := by decide +kernel
theorem flow_4 : flowChunk 4 = true := by decide +kernel
theorem flow_5 : flowChunk 5 = true := by decide +kernel
theorem flow_6 : flowChunk 6 = true := by decide +kernel
theorem flow_7 : flowChunk 7 = true := by decide +kernel

end STune.Split.Control
