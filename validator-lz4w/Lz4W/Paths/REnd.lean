import Lz4W.Paths.RWords
import Lz4W.Paths.RInvariant

/-! [observed] R's end-check slice. With no prior match the literal-only block
can return; otherwise both strict ending bounds are checked against actual end.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — strict final literals and distance.
-/
namespace Lz4W.Paths.R
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

/-- [observed] Subtracting two cursors gives their mathematical distance when
the offsets are ordered. No base-address restriction is needed for cancellation. -/
theorem ptr_sub_ptr (base : Addr) (i j : Nat) (h : j ≤ i) :
    ptr base i - ptr base j = BitVec.ofNat 64 (i-j) := by
  rw [BitVec.sub_eq_iff_eq_add]
  simp only [ptr]
  rw [← BitVec.add_assoc, BitVec.add_comm (BitVec.ofNat 64 (i-j)) base,
    BitVec.add_assoc, ← BitVec.ofNat_add, Nat.sub_add_cancel h]

theorem route_end_check_iff (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .endCheck ↔ cut = .endCheck := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp, h16, h32, ho, hin]

theorem endChecks : EndChecks := by
  intro c cut a s h hr
  have hc := (route_end_check_iff c cut a s).mp hr
  subst cut
  have phase : ∃ lit, a.phase = .endCheck lit := by
    have hp := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  obtain ⟨lit, hp⟩ := phase
  have scalar := h.scalars
  simp only [Cursors] at scalar
  have lastreg : s.x 5 = ptr c.args.dst (a.lastMatch.getD 0) := by
    simpa only [hp] using scalar.2.2.2.2.2.1
  have basereg : s.x 4 = c.args.dst := scalar.2.2.2.2.1
  have outreg : s.x 2 = ptr c.args.dst a.out.size := scalar.2.2.1
  have litreg : s.x 7 = BitVec.ofNat 64 (min 15 lit) := by
    simpa only [PhaseRegs, hp] using h.phaseRegs
  have litnat : (s.x 7).toNat = min 15 lit := by
    rw [litreg, BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
  cases last : a.lastMatch with
  | none =>
    have heq : s.x 5 = s.x 4 := by simp [lastreg, basereg, last]
    have loc : AtCut c (terminalCut .finalDistance true) (afterEnd s) := by
      simpa only [terminalCut, Bool.true_eq, ↓reduceIte, AtCut, heq] using after_end_pc c s h.location
    exact end_terminal_result c a s (afterEnd s) lit true .finalDistance 2 h hp
      (by simp [Lz4Spec.ending, last]) (by decide)
      (after_end_segment c s h.image h.location) (after_end_mem s)
      (fun r _ => congrFun (after_end_x s) r) loc
  | some start =>
    have hb := h.lastBound start last
    have small : a.out.size < 2^64 := by
      have := h.capacity
      have := h.limits.2
      unfold Lz4Spec.maxBytes at *
      omega
    have hne : s.x 5 ≠ s.x 4 := by
      intro he
      have he : ptr c.args.dst start = ptr c.args.dst 0 := by
        simpa only [lastreg, basereg, last, Option.getD_some, ptr_zero] using he
      have := ptr_injective c.args.dst (by omega : start < 2^64) (by decide : 0 < 2^64) he
      omega
    have hp2 : (afterEnd s).pc = pc c 238 := by
      simpa only [hne, ↓reduceIte] using after_end_pc c s h.location
    by_cases short : lit < 5
    · have litShort : (s.x 7).toNat < 5 := by rw [litnat]; omega
      have loc : AtCut c (terminalCut .finalLiterals false) (afterLit s) := by
        simpa only [terminalCut, Bool.false_eq_true, ↓reduceIte, AtCut, litShort] using after_lit_pc c s hp2
      exact end_terminal_result c a s (afterLit s) lit false .finalLiterals 4 h hp
        (by simp [Lz4Spec.ending, last, show ¬5 ≤ lit by omega]) (by decide)
        (after_lit_segment c s h.image h.location hp2) (after_lit_mem s)
        (fun r _ => congrFun (after_lit_x s) r) loc
    · have litLong : ¬(s.x 7).toNat < 5 := by rw [litnat]; omega
      have hp4 : (afterLit s).pc = pc c 240 := by
        simpa only [litLong, ↓reduceIte] using after_lit_pc c s hp2
      have distance : (s.x 2 - s.x 5).toNat = a.out.size - start := by
        rw [outreg, lastreg, last, Option.getD_some, ptr_sub_ptr _ _ _ hb.2,
          BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
      by_cases close : a.out.size < start + 12
      · have distShort : (s.x 2 - s.x 5).toNat < 12 := by rw [distance]; omega
        have loc : AtCut c (terminalCut .finalDistance false) (afterDist s) := by
          simpa only [terminalCut, Bool.false_eq_true, ↓reduceIte, AtCut, distShort] using after_dist_pc c s hp4
        exact end_terminal_result c a s (afterDist s) lit false .finalDistance 7 h hp
          (by simp [Lz4Spec.ending, last, show ¬start + 12 ≤ a.out.size by omega]) (by decide)
          (after_dist_segment c s h.image h.location hp2 hp4) (after_dist_mem s)
          (after_dist_x s) loc
      · have distLong : ¬(s.x 2 - s.x 5).toNat < 12 := by rw [distance]; omega
        have loc : AtCut c (terminalCut .finalDistance true) (afterDist s) := by
          simpa only [terminalCut, Bool.true_eq, ↓reduceIte, AtCut, distLong] using after_dist_pc c s hp4
        exact end_terminal_result c a s (afterDist s) lit true .finalDistance 7 h hp
          (by simp [Lz4Spec.ending, last, show 5 ≤ lit by omega, show start + 12 ≤ a.out.size by omega]) (by decide)
          (after_dist_segment c s h.image h.location hp2 hp4) (after_dist_mem s)
          (after_dist_x s) loc

end Lz4W.Paths.R
