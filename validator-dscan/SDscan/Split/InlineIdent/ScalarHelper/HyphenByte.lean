import SDscan.Split.InlineIdent.ScalarHelper.Hyphen

/-! [inferred] Hyphen lookahead classifies the actual following source byte.
-- @ref LLP 0002.003#34-producers — private caller saves cannot change immutable source bytes.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_hyphen_prefix_byte (s : FragmentV1Machine.State)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (outside : OutsidePrivate (s.machine.x 6)
      (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+(s.machine.x 11+1))) :
    (Word.execute scalarHyphenPrefix s).machine.x 13 =
      (s.machine.mem (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+(s.machine.x 11+1))).setWidth 64 := by
  have base := scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)
  have cursor := scalar_hyphen_lead_gp s 11 (by decide) (by decide) (by decide) (by decide)
  have memory := scalar_hyphen_lead_memory s
  rw [scalarHyphenPrefix,Word.execute_append,Word.execute_machine,scalar_lookahead_byte]
  · rw [base,cursor,memory]
  · rw [base]; exact nowrap
  · rw [base,cursor,memory]; exact outside

theorem scalar_hyphen_prefix_gp (s : FragmentV1Machine.State)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64) (r : Fin 31)
    (absent : r.val ∉ [0,1,12,13,17,30]) :
    (Word.execute scalarHyphenPrefix s).machine.x r = s.machine.x r := by
  have r0 : r.val ≠ 0 := by intro h; apply absent; simp [h]
  have r1 : r.val ≠ 1 := by intro h; apply absent; simp [h]
  have r12 : r.val ≠ 12 := by intro h; apply absent; simp [h]
  have r17 : r.val ≠ 17 := by intro h; apply absent; simp [h]
  have r13 : r.val ≠ 13 := by intro h; apply absent; simp [h]
  have r30 : r.val ≠ 30 := by intro h; apply absent; simp [h]
  rw [scalarHyphenPrefix,Word.execute_append,Word.execute_machine,scalar_lookahead_gp]
  · exact scalar_hyphen_lead_gp s r r0 r1 r12 r17
  · rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)]
    exact nowrap
  · exact r0
  · exact r1
  · exact r12
  · exact r13
  · exact r30

#print axioms scalar_hyphen_prefix_byte
end SDscan.Split.InlineIdent.ScalarHelper
