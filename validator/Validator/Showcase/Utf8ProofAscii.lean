import Validator.Utf8.LookupProof
import Validator.Showcase.Utf8Layer

/-!
[inferred] Acceptance bridge for the ASCII shortcut. Reachability matters:
arbitrary malformed histories can cancel XOR errors, so the bridge carries
exactly the same three-byte parser witness as the Lookup proof.
-- @ref LLP 0002.003#113-s1-the-crux — program-specific ASCII obligations.
-/
namespace Validator.Showcase.Utf8Program
open Validator.Utf8

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000

def History (p3 p2 p1 : Byte) : Prop :=
  ∃ q : Phase, feed q [classify p3, classify p2, classify p1] ≠ 9

def Safe (v : V128) : Prop := History (lane v 13) (lane v 14) (lane v 15)

theorem history_step (p3 p2 p1 b : Byte) (h : History p3 p2 p1)
    (he : errorByte p3 p2 p1 b == 0) : History p2 p1 b := by
  obtain ⟨q,hq⟩ := h
  refine ⟨transition q (classify p3), ?_⟩
  have ht := local_step q (classify p3) (classify p2) (classify p1) hq (classify b)
  rw [← error_class] at ht
  have hn : transition (feed q [classify p3,classify p2,classify p1]) (classify b) ≠ 9 := by
    rw [ht] at he
    simpa using he
  exact hn

theorem safe_errors (previous input : V128) (hs : Safe previous)
    (he : Lookup.allZero (Lookup.errors previous input) = true) : Safe input := by
  have hz : ∀ i, i < 16 → errorByte (Layer.preceding previous input i 3)
      (Layer.preceding previous input i 2) (Layer.preceding previous input i 1)
      (lane input i) == 0 := by
    intro i hi
    have hh := (List.all_eq_true.mp he) i (List.mem_range.mpr hi)
    rwa [lane_errors previous input i hi] at hh
  have hh : ∀ i, i ≤ 16 → History (Layer.preceding previous input i 3)
      (Layer.preceding previous input i 2) (Layer.preceding previous input i 1) := by
    intro i hi
    induction i with
    | zero => simpa [Layer.preceding, Safe] using hs
    | succ i ih =>
      rw [Utf8Layer.preceding_shift previous input i 2, Utf8Layer.preceding_shift previous input i 1,
        Utf8Layer.preceding_shift previous input i 0]
      exact history_step _ _ _ _ (ih (by omega)) (hz i (by omega))
  simpa [Safe, Layer.preceding] using hh 16 (by omega)

theorem run_ascii (q : Phase) (k : Nat) (bs : List Class) :
    run q (List.replicate (k+1) 0 ++ bs) = ((q == 0) && run q bs) := by
  have ht : ∀ q : Phase, transition q 0 = if q == 0 then 0 else 9 := by decide
  have hz : ∀ k, run 0 (List.replicate k 0 ++ bs) = run 0 bs := by
    intro k; induction k with
    | zero => rfl
    | succ k ih => simpa [List.replicate_succ, run_cons, ht] using ih
  rw [List.replicate_succ, List.cons_append, run_cons, ht]
  by_cases hq : q = 0
  · subst q; simpa using hz k
  · simp [hq]

/-- [inferred] Acceptance equivalence includes eager carry and arbitrary
successor bytes; the previous vector deliberately remains stale. -/
theorem ascii_stale (previous : V128) (as bs : List Byte) (hs : Safe previous)
    (hlen : as.length = 64) (ha : ∀ b ∈ as, b ≤ 127) :
    scanByte (lane previous 13) (lane previous 14) (lane previous 15) (as ++ bs) =
      (Lookup.allZero (Lookup.incomplete previous) &&
        scanByte (lane previous 13) (lane previous 14) (lane previous 15) bs) := by
  have hc : as.map classify = List.replicate 64 0 := by
    rw [← hlen]
    apply List.map_eq_replicate_iff.mpr
    intro b hb
    have hh : ∀ b : Byte, b ≤ 127 → classify b = 0 := by decide
    exact hh b (ha b hb)
  obtain ⟨q,hq⟩ := hs
  rw [scan_class, List.map_append, hc, scan_run _ q _ _ _ hq]
  rw [show 64 = 63+1 from rfl, run_ascii]
  rw [block_done, done_class, local_eof q _ _ _ hq,
    scan_class, scan_run _ q _ _ _ hq]

#print axioms ascii_stale
end Validator.Showcase.Utf8Program
