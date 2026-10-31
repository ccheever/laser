/- [observed] Local adaptation of the concurrent helper lane byte-at proof, 2026-10-31; checked independently in this directory. -/
import SDscan.Split.Line.Prior.ByteAt.AtSummary

/-! [inferred] Byte-at returns its value in the private result word while
preserving the caller's separately saved cursor and limit.
-- @ref LLP 0002.003#34-producers — preserve private caller homes across the real scalar lookahead.
-/
namespace SDscan.Split.Line.Prior.ByteAt
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem at_keeps_six (s : Arm64.State) : (Lower.execList (atPath (atInside s)) s).x 6 = s.x 6 := by
  apply SClean.RegisterPath.lower
  cases atInside s <;> decide +kernel

theorem at_home_aux (s result : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (memory : result.mem = (atSaved s).writeLE (s.x 6+(2288#64)) 8 (atResult s))
    (offset : Nat) (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904)
    (notResult : (2288 : Nat) ≠ offset) (notLR : (2808 : Nat) ≠ offset) :
    result.mem.readLE (s.x 6+BitVec.ofNat 64 offset) 8 = s.mem.readLE (s.x 6+BitVec.ofNat 64 offset) 8 := by
  rw [memory]
  have first := frame_read_store_at (s.x 6) (atSaved s) nowrap 2288 offset
    (by decide) aligned (by decide) bounded (atResult s)
  rw [if_neg notResult] at first
  have second := frame_read_store_at (s.x 6) s.mem nowrap 2808 offset
    (by decide) aligned (by decide) bounded (s.x 30)
  rw [if_neg notLR] at second
  exact first.trans second

theorem at_homes (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (separate : (atIndex s).toNat < (atCapacity s).toNat →
      ∀ j, j < 8 → atSource s+atIndex s ≠ s.x 6+(2808#64)+BitVec.ofNat 64 j) :
    (Lower.execList (atPath (atInside s)) s).x 6 = s.x 6 ∧
    (Lower.execList (atPath (atInside s)) s).mem.readLE (s.x 6+(2288#64)) 8 = atResult s ∧
    (Lower.execList (atPath (atInside s)) s).mem.readLE (s.x 6+(8392#64)) 8 = s.mem.readLE (s.x 6+(8392#64)) 8 ∧
    (Lower.execList (atPath (atInside s)) s).mem.readLE (s.x 6+(8400#64)) 8 = s.mem.readLE (s.x 6+(8400#64)) 8 := by
  have summary := at_summary s nowrap separate
  refine ⟨at_keeps_six s,?_,?_,?_⟩
  · rw [summary.2.1]
    simp only [BitVec.ofNat_eq_ofNat]
    exact readLE_writeLE _ _ 8 _ (by decide)
  · exact at_home_aux s _ nowrap summary.2.1 8392 (by decide) (by decide) (by decide) (by decide)
  · exact at_home_aux s _ nowrap summary.2.1 8400 (by decide) (by decide) (by decide) (by decide)

#print axioms at_homes
end SDscan.Split.Line.Prior.ByteAt
