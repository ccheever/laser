import Lz4W.Paths.XIteration

/-! [observed] Arbitrarily many 255-continuation bytes, with a linear step bound.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — terminated extensions and early refusal.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ExtensionOutcome (c : Context) (mat : Bool) (pos total rem : Nat) (t : State) (k : Nat) : Prop :=
  match Lz4Spec.extension c.input rem pos total with
  | none => t.pc = pc c 234
  | some (len, next) =>
    t.pc = pc c (readyWord mat) ∧ t.x 0 = ptr c.args.src next ∧ t.x 7 = BitVec.ofNat 64 len ∧ k ≤ 11*(next-pos)

/-- [observed] This helper has only internal loop premises; public X theorems
consume the frozen LoopInv without adding any premise. -/
theorem extension_run (c : Context) (mat : Bool) (pos total rem : Nat) (s : State)
    (hp : pos ≤ c.args.n) (htotal : total < 2^64) (hrem : rem < 2^64)
    (h : ExtRegs c mat pos total rem s)
    (hs : bytes s.mem c.args.src c.args.n = c.input) :
    ∃ t k, 0 < k ∧ k ≤ 11 * (c.args.n-pos) + 2 ∧ Segment c s t k ∧
      ExtStable s t ∧ ExtensionOutcome c mat pos total rem t k := by
  by_cases present : pos < c.args.n
  · have present' : pos < c.input.size := by simpa using present
    let b := c.input[pos].toNat
    have hb : b < 256 := UInt8.toNat_lt _
    have hbyte : (s.mem (ptr c.args.src pos)).setWidth 64 = BitVec.ofNat 64 b := by
      rw [byte_widen, source_byte c s pos hs present]
    by_cases over : rem < total
    · obtain ⟨t, k, hk, h8, hseg, hstable, hpc⟩ :=
        iteration_over c mat pos total rem s h present htotal hrem over
      refine ⟨t, k, hk, by omega, hseg, hstable, ?_⟩
      have ht : rem < total + c.input[pos].toNat := by omega
      unfold ExtensionOutcome
      rw [Lz4Spec.extension]
      simpa only [dite_eq_left present', ite_eq_left ht] using hpc
    · by_cases byteOver : rem < total+b
      · obtain ⟨t, hseg, hstable, hpc⟩ := iteration_byte_over c mat pos total rem b s h present
          hrem (by omega) (by omega) hbyte hb
        refine ⟨t, 8, by decide, by omega, hseg, hstable, ?_⟩
        unfold ExtensionOutcome
        rw [Lz4Spec.extension]
        simpa only [dite_eq_left present', ite_eq_left (show rem < total + c.input[pos].toNat from byteOver)] using hpc
      · have within : total+b ≤ rem := by omega
        obtain ⟨u, hseg, hstable, hcursor, hsum, hremain, hpc⟩ :=
          iteration_full c mat pos total rem b s h present hrem within hbyte hb
        by_cases cont : b = 255
        · have hu : ExtRegs c mat (pos+1) (total+b) rem u := {
            location := by simpa [cont] using hpc
            cursor := hcursor
            ending := (hstable.2 1 (by decide) (by decide) (by decide) (by decide) (by decide)).trans h.ending
            total := hsum
            remaining := hremain
            image := by rw [hstable.1]; exact h.image }
          obtain ⟨t, k, hk, hbound, htseg, htstable, houtcome⟩ :=
            extension_run c mat (pos+1) (total+b) rem u (by omega) (by omega) hrem hu
              (by rw [hstable.1]; exact hs)
          refine ⟨t, 11+k, by omega, by omega, segment_trans c s u t 11 k hseg htseg,
            extStable_trans hstable htstable, ?_⟩
          unfold ExtensionOutcome at houtcome ⊢
          rw [Lz4Spec.extension]
          simp only [dite_eq_left present', ite_eq_right (show ¬rem < total + c.input[pos].toNat from byteOver), ite_eq_left (show c.input[pos].toNat = 255 from cont)]
          cases hext : Lz4Spec.extension c.input rem (pos+1) (total+b) with
          | none => simpa only [hext] using houtcome
          | some pair =>
            obtain ⟨len, next⟩ := pair
            have hbds := Lz4Spec.extension_bounds c.input rem (pos+1) (total+b) len next hext
            rw [hext] at houtcome
            exact ⟨houtcome.1, houtcome.2.1, houtcome.2.2.1, by have := houtcome.2.2.2; omega⟩
        · refine ⟨u, 11, by decide, by omega, hseg, hstable, ?_⟩
          unfold ExtensionOutcome
          rw [Lz4Spec.extension]
          simp only [dite_eq_left present', ite_eq_right (show ¬rem < total + c.input[pos].toNat from byteOver), ite_eq_right (show ¬c.input[pos].toNat = 255 from cont)]
          exact ⟨by simpa [cont] using hpc, hcursor, hsum, by omega⟩
  · have he : pos = c.args.n := by omega
    subst pos
    obtain ⟨t, hseg, hstable, hpc⟩ := iteration_truncated c mat total rem s h
    refine ⟨t, 2, by decide, by omega, hseg, hstable, ?_⟩
    unfold ExtensionOutcome
    rw [Lz4Spec.extension]
    have hno : ¬c.args.n < c.input.size := by simp
    simpa only [dite_eq_right hno] using hpc
termination_by c.args.n-pos

#print axioms extension_run
end Lz4W.Paths.X
