import SDscan.Split.InlineIdent.Scalar.ContextStep

/-! [inferred] The scalar inactive guard returns the incoming cursor unchanged.
-- @ref LLP 0002.003#34-producers — the source guard handles equal or reversed incoming bounds.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

def scalarInactiveIndices : List Nat := [3360,3361]

theorem scalar_inactive_source_pin : scalarInactiveIndices.map scalarGet = scalarInactiveCode :=
  (scalar_map_inline _ (by decide +kernel)).trans (by decide +kernel)

theorem scalar_inactive_checked : scalarScanPathCheck scalarInactiveIndices = true := by decide +kernel

theorem scalar_inactive_gp (s : FragmentV1Machine.State) (r : Fin 31) :
    (Word.execute (scalarInactiveIndices.map scalarGet) s).machine.x r = s.machine.x r := by
  rw [scalar_inactive_source_pin]
  exact scalar_frame_execute [] scalarInactiveCode (by decide +kernel) s r (by simp)

theorem scalar_inactive_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+13440) : Follows scalarGet base scalarInactiveIndices s.machine :=
  scalar_follow_inline _ base s.machine (by decide +kernel) (scalar_guard_follows base s.machine pc)

theorem scalar_inactive_continuation (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+13440) (inactive : s.machine.x 7 ≤ s.machine.x 5) :
    (Word.execute (scalarInactiveIndices.map scalarGet) s).machine.pc = base+13784 := by
  rw [scalar_inactive_source_pin,Word.execute_machine,scalar_inactive_pc s.machine inactive,pc]
  bv_omega

#print axioms scalar_inactive_continuation
end SDscan.Split.InlineIdent
