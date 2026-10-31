import Lz4W.Paths.PSafeSeed

/-! [inferred] The complete small-copy body from word 152 to word 231.
Both entry routes share this proof after x10 is established.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — compose all small-period strategies.
-/
namespace Lz4W.Paths.P
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000

theorem small_copy_ready (c : Context) (s : State) (history : ByteArray) (off len : Nat)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 152)
    (capacity : c.args.cap ≤ Lz4Spec.maxBytes) (ho : 0 < off ∧ off < 16)
    (hh : off ≤ history.size) (hl : 4 ≤ len) (margin : history.size + len + 16 ≤ c.args.cap)
    (h : Prefix c.args.dst history off 0 s.mem)
    (h2 : s.x 2 = ptr c.args.dst history.size) (h3 : s.x 3 = ptr c.args.dst c.args.cap)
    (h9 : s.x 9 = ptr c.args.dst (history.size - off))
    (h10 : s.x 10 = ptr c.args.dst (history.size + len)) (h8 : s.x 8 = BitVec.ofNat 64 off) :
    ∃ t k, 0 < k ∧ k ≤ 8 * len + 80 ∧ Segment c s t k ∧
      t.pc = pc c 231 ∧ Prefix c.args.dst history off len t.mem ∧ Stable s t ∧
      t.x 10 = ptr c.args.dst (history.size + len) := by
  let q := execWords smallTestWords s
  obtain ⟨test, testPC, testMem, testRegs⟩ :=
    small_test c s history.size len off hp hpc capacity margin h3 h10 h8 ho.2
  change Segment c s q 5 at test
  have qImage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint hp test.frame
  have q2 : q.x 2 = ptr c.args.dst history.size := (testRegs 2 (by decide)).trans h2
  have q9 : q.x 9 = ptr c.args.dst (history.size - off) := (testRegs 9 (by decide)).trans h9
  have q10 : q.x 10 = ptr c.args.dst (history.size + len) := (testRegs 10 (by decide)).trans h10
  have q8 : q.x 8 = BitVec.ofNat 64 off := (testRegs 8 (by decide)).trans h8
  have qBytes : Prefix c.args.dst history off 0 q.mem := by rw [show q.mem = s.mem from testMem]; exact h
  have qStable : Stable s q := by intro r hr; exact testRegs r (by omega)
  by_cases wide : 8 ≤ off
  · have qPC : q.pc = pc c 183 := by simpa [wide] using testPC
    have effective : EffectiveDistance off off := ⟨ho.1, wide, by simp⟩
    obtain ⟨t, k, positive, bound, tail, endPC, correct, keep⟩ :=
      copy8_loop c history off len off 0 q qImage qPC effective hh (by omega) (by omega)
        margin qBytes (by simpa using q2) (by simpa using q9) q10
    refine ⟨t, 5+k, by omega, by omega, segment_trans c s q t 5 k test tail,
      endPC, correct, stable_trans qStable (kept_stable keep),
      (keep 10 (by decide) (by decide) (by decide) (by decide) (by decide)).trans q10⟩
  · have small : 0 < off ∧ off < 8 := by omega
    have qPC : q.pc = pc c 157 := by simpa [wide] using testPC
    let u := execWords (dispatchWords off) q
    obtain ⟨dispatch, dispatchBound, dispatchPC, dispatchMem, dispatchRegs⟩ :=
      small_dispatch c q off qImage qPC q8 small
    change Segment c q u (dispatchWords off).length at dispatch
    have uImage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint qImage dispatch.frame
    have u2 : u.x 2 = ptr c.args.dst history.size := (dispatchRegs 2).trans q2
    have u9 : u.x 9 = ptr c.args.dst (history.size - off) := (dispatchRegs 9).trans q9
    have u10 : u.x 10 = ptr c.args.dst (history.size + len) := (dispatchRegs 10).trans q10
    have u8 : u.x 8 = BitVec.ofNat 64 off := (dispatchRegs 8).trans q8
    have uBytes : Prefix c.args.dst history off 0 u.mem := by
      rw [show u.mem = q.mem from dispatchMem]
      exact qBytes
    have uStable : Stable q u := by intro r _; exact dispatchRegs r
    have prefixSegment : Segment c s u (5 + (dispatchWords off).length) :=
      segment_trans c s q u 5 _ test dispatch
    by_cases pattern : off = 1 ∨ off = 2 ∨ off = 4
    · let v := execWords (builderWords off) u
      obtain ⟨build, buildBound, buildPC, buildMem, buildRegs, vector⟩ :=
        pattern_builder c u history off pattern hh (by omega) uBytes uImage dispatchPC u9
      change Segment c u v (builderWords off).length at build
      have vImage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint uImage build.frame
      have vBytes : Prefix c.args.dst history off 0 v.mem := by rw [show v.mem = u.mem from buildMem]; exact uBytes
      have v2 : v.x 2 = ptr c.args.dst history.size := (buildRegs 2 (by decide)).trans u2
      have v10 : v.x 10 = ptr c.args.dst (history.size + len) := (buildRegs 10 (by decide)).trans u10
      have vStable : Stable u v := by intro r hr; exact buildRegs r (by omega)
      obtain ⟨t, k, positive, bound, tail, endPC, correct, keep⟩ :=
        repeat16_loop c history off len 0 v vImage buildPC pattern (by omega) (by simp)
          margin vBytes vector (by simpa using v2) v10
      let firstCount := 5 + (dispatchWords off).length + (builderWords off).length
      have first : Segment c s v firstCount :=
        segment_trans c s u v (5 + (dispatchWords off).length) _ prefixSegment build
      refine ⟨t, firstCount+k, by dsimp [firstCount]; omega, by dsimp [firstCount]; omega,
        segment_trans c s v t firstCount k first tail, endPC, correct,
        stable_trans qStable (stable_trans uStable (stable_trans vStable (kept_stable keep))),
        (keep 10 (by decide) (by decide) (by decide) (by decide) (by decide)).trans v10⟩
    · have seed : off = 3 ∨ off = 5 ∨ off = 6 ∨ off = 7 := by omega
      have uPC : u.pc = pc c 163 := by
        have ne1 : off ≠ 1 := by omega
        have ne2 : off ≠ 2 := by omega
        have ne4 : off ≠ 4 := by omega
        simpa [builderPC, ne1, ne2, ne4] using dispatchPC
      let v := execWords seedWords u
      have build := seed_segment c u history.size off uImage uPC seed hh (by omega) u2 u9 u8
      have nw8 : NoWrap c.args.dst (history.size + 8) := by
        have nw := c.contract.dstNoWrap
        unfold NoWrap at *
        omega
      obtain ⟨vBytes, v2, v9, vPC⟩ := seed_machine u c.args.dst history off seed hh nw8 uBytes u2 u9 u8
      have vPC : v.pc = pc c 183 := by
        rw [vPC, uPC]
        simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
      have vKeep : Kept u v := seed_kept u
      have v10 : v.x 10 = ptr c.args.dst (history.size + len) :=
        (vKeep 10 (by decide) (by decide) (by decide) (by decide) (by decide)).trans u10
      have vImage := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint uImage build.frame
      obtain ⟨t, k, positive, bound, tail, endPC, correct, keep⟩ :=
        copy8_loop c history off len (seedDistance off) 8 v vImage vPC (seed_distance_valid off seed)
          hh (seed_read_phase history.size off seed hh).2 (by omega) margin vBytes v2 v9 v10
      let firstCount := 5 + (dispatchWords off).length + 20
      have first : Segment c s v firstCount :=
        segment_trans c s u v (5 + (dispatchWords off).length) 20 prefixSegment build
      refine ⟨t, firstCount+k, by dsimp [firstCount]; omega, by dsimp [firstCount]; omega,
        segment_trans c s v t firstCount k first tail, endPC, correct,
        stable_trans qStable (stable_trans uStable (stable_trans (kept_stable vKeep) (kept_stable keep))),
        (keep 10 (by decide) (by decide) (by decide) (by decide) (by decide)).trans v10⟩

end Lz4W.Paths.P
