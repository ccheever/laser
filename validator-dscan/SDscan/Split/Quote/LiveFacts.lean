import SDscan.Split.Quote.LiveCheck
import SDscan.Split.Quote.SourceChecks

/-! [inferred] Logical interfaces to the complete finite scratch-demand
checks, including semantic replay of every supported unchanged scalar word.
-- @ref LLP 0002.003#34-producers — apply validated demands to actual instruction semantics.
-/
namespace SDscan.Split.Quote
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem live_masks (i : Nat) (bound : i < 4359) :
    Dead.live i < 128 ∧ (Dead.effects (Dead.code i)).2 < 128 := by
  have checked := LiveCheck.checked i bound
  exact of_decide_eq_true (Bool.and_eq_true_iff.mp checked).1

theorem dead_point_checked (i : Nat) (bound : i < 4359) : Dead.check i = true := by
  have chunkBound : i/64 < 69 := by omega
  have checked := Dead.checked ⟨i/64,chunkBound⟩
  unfold Dead.chunk at checked
  have offsetBound : i%64 < min 64 (4359-64*(i/64)) := by omega
  have cell := List.all_eq_true.mp checked (i%64) (List.mem_range.mpr offsetBound)
  simpa only [Nat.div_add_mod] using cell

theorem live_inputs (i : Nat) (bound : i < 4359) :
    LiveBits.Included (Dead.effects (Dead.code i)).1 (Dead.live i) := by
  have checked := dead_point_checked i bound
  simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
  exact LiveBits.included_of_check _ _ (live_masks i bound).1 checked.1.2

theorem live_carried (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (bit : Nat) (bitBound : bit < 7) (wanted : (Dead.live j).testBit bit = true)
    (notWritten : (Dead.effects (Dead.code i)).2.testBit bit = false) :
    (Dead.live i).testBit bit = true := by
  have checked := dead_point_checked i bound
  simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
  have edge := of_decide_eq_true (List.all_eq_true.mp checked.2 j next)
  exact LiveBits.carried_of_check _ _ _ (live_masks i bound).2 (live_masks i bound).1 edge.2
    bit bitBound wanted notWritten

theorem live_pure_summary (i : Nat) (bound : i < 4359) (summary : SPromote.Static.Effects)
    (effect : SPromote.Static.effects (Dead.code i) = some summary)
    (supported : SPromote.PureSound.supported (Dead.code i) = true) :
    (8 ∈ summary.uses → (Dead.effects (Dead.code i)).1.testBit 0 = true) ∧
    (8 ∈ summary.definitions ↔ (Dead.effects (Dead.code i)).2.testBit 0 = true) ∧
    (∀ r : Fin 6, (Dead.effects (Dead.code i)).2.testBit (r.val+1) = false) := by
  have checked := (Bool.and_eq_true_iff.mp (LiveCheck.checked i bound)).2
  simpa only [LiveCheck.pure,supported,Bool.not_true,Bool.false_or,effect,decide_eq_true_eq] using checked

theorem pure_actual (i j : Nat) (bound : i < 4359) (next : j ∈ Dead.next i)
    (summary : SPromote.Static.Effects) (effect : SPromote.Static.effects (Dead.code i) = some summary)
    (supported : SPromote.PureSound.supported (Dead.code i) = true)
    (s t : Arm64.State) (same : RegisterAgree (Dead.live i) s t) :
    RegisterAgree (Dead.live j) (Arm64.exec (Dead.code i) s) (Arm64.exec (Dead.code i) t) := by
  have data := live_pure_summary i bound summary effect supported
  apply pure_live (Dead.code i) summary effect supported (source_decode_reserved i bound).2
    (Dead.live i) (Dead.live j) s t same
  · intro used
    exact live_inputs i bound 0 (by decide) (data.1 used)
  · intro wanted notWritten
    have notBit : (Dead.effects (Dead.code i)).2.testBit 0 = false := by
      cases value : (Dead.effects (Dead.code i)).2.testBit 0
      · rfl
      · exact False.elim (notWritten (data.2.1.mpr value))
    exact live_carried i j bound next 0 (by decide) wanted notBit
  · intro r low wanted
    exact live_carried i j bound next (r+1) (by omega) wanted (data.2.2 ⟨r,low⟩)

#print axioms pure_actual
end SDscan.Split.Quote
