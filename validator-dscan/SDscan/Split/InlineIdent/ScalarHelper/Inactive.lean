import SDscan.Split.InlineIdent.ScalarHelper.ContextStep

/-! [inferred] The scalar inactive guard returns the incoming cursor unchanged.
-- @ref LLP 0002.003#34-producers — the source guard handles equal or reversed incoming bounds.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def scalarInactiveIndices : List Nat := [1832,1833,1834]

theorem scalar_inactive_source_pin : scalarInactiveIndices.map scalarGet = scalarInactiveCode :=
  (scalar_map_helper _ (by decide +kernel)).trans (by decide +kernel)

theorem scalar_inactive_checked : scalarScanPathCheck scalarInactiveIndices = true := by decide +kernel

theorem scalar_inactive_gp (s : FragmentV1Machine.State) (r : Fin 31) (notOne : r.val ≠ 1) :
    (Word.execute (scalarInactiveIndices.map scalarGet) s).machine.x r = s.machine.x r := by
  rw [scalar_inactive_source_pin]
  exact scalar_frame_execute [1] scalarInactiveCode (by decide +kernel) s r (by simp [notOne])

theorem scalar_inactive_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) : Follows scalarGet base scalarInactiveIndices s.machine :=
  scalar_follow_helper _ base s.machine (by decide +kernel) (scalar_guard_follows base s.machine pc)

theorem scalar_inactive_continuation (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (inactive : s.machine.x 10 ≤ s.machine.x 11) :
    (Word.execute (scalarInactiveIndices.map scalarGet) s).machine.pc = base+7556 := by
  rw [scalar_inactive_source_pin,Word.execute_machine,scalar_inactive_pc s.machine inactive,pc]
  bv_omega

#print axioms scalar_inactive_continuation
end SDscan.Split.InlineIdent.ScalarHelper
