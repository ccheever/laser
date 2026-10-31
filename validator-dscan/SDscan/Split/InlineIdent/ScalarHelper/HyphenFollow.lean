import SDscan.Split.InlineIdent.ScalarHelper.SourcePins
import SDscan.Split.InlineIdent.ScalarHelper.HyphenByte

/-! [inferred] The source hyphen prefix reaches its actual letter test after a bounded-byte call.
-- @ref LLP 0002.003#34-producers — compose physical path proofs without normalizing the whole machine trace.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarHyphenLeadIndices := scalarReadIndices++[1850,1851,1852,1853]
def scalarHyphenIndices := scalarHyphenLeadIndices++scalarLookIndices

theorem scalar_hyphen_lead_indices_pin : scalarHyphenLeadIndices.map scalarGet = scalarHyphenLead := by
  rw [scalar_map_helper _ (by decide +kernel)]
  decide +kernel

theorem scalar_hyphen_indices_pin : scalarHyphenIndices.map scalarGet = scalarHyphenPrefix := by
  simp only [scalarHyphenIndices,List.map_append,scalar_hyphen_lead_indices_pin,scalar_look_indices_pin,scalarHyphenPrefix]

theorem scalar_hyphen_lead_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false) :
    Follows scalarGet base scalarHyphenLeadIndices s.machine := by
  rw [scalarHyphenLeadIndices,follows_append,scalar_read_source_pin]
  have readFollow := scalar_follow_helper scalarReadIndices base s.machine (by decide +kernel)
    (scalar_read_follows base s.machine pc active)
  refine ⟨readFollow,?_⟩
  rw [←Word.execute_machine]
  apply scalar_follow_helper _ base _ (by decide +kernel)
  apply scalar_hyphen_head_follows
  · rw [scalar_read_pc s active,pc]
    bv_omega
  · rw [scalar_read_value,notWord]
    decide

theorem scalar_hyphen_follows (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+7328) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (hyphen : (scalarCurrent s).setWidth 64 = 45)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (lookActive : s.machine.x 11+1 < s.machine.mem.readLE (s.machine.x 6+0x20f0) 8) :
    Follows scalarGet base scalarHyphenIndices s.machine := by
  rw [scalarHyphenIndices,follows_append,scalar_hyphen_lead_indices_pin]
  refine ⟨scalar_hyphen_lead_follows base s pc active notWord,?_⟩
  rw [←Word.execute_machine]
  apply scalar_lookahead_follows
  · rw [scalar_hyphen_lead_pc s active notWord hyphen,pc]
    bv_omega
  · rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide)]
    exact nowrap
  · rw [scalar_hyphen_lead_gp s 6 (by decide) (by decide) (by decide) (by decide),
      scalar_hyphen_lead_gp s 11 (by decide) (by decide) (by decide) (by decide),scalar_hyphen_lead_memory]
    exact lookActive

#print axioms scalar_hyphen_follows
end SDscan.Split.InlineIdent.ScalarHelper
