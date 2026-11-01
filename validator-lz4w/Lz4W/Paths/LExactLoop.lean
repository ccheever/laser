import Lz4W.Paths.LExact

/-! [inferred] The unbounded exact-Q loop is justified by its remaining
literal count. The short tail is kernel checked for each selected bit.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact literal loop.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 800000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literal_exact16_loop (c : Context) (a : Abstract.State) (original s : State)
    (copied rem : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 88) (hx7 : s.x 7 = BitVec.ofNat 64 rem)
    (hr : 16 ≤ rem) (hb : rem < 2^64)
    (hin : a.pos+copied+rem ≤ c.args.n) (hout : a.out.size+copied+rem ≤ c.args.cap) :
    ∃ t k used rest, used+rest = rem ∧ rest < 16 ∧ 0 < k ∧ k ≤ used ∧
      Segment c s t k ∧ LiteralState c a original t (copied+used) ∧
      t.pc = pc c 93 ∧ t.x 7 = BitVec.ofNat 64 rest := by
  obtain ⟨u,hs,hu,hupc,hu7⟩ := literal_exact16_round c a original s copied rem h hpc hx7 hr hb hin hout
  by_cases more : 16 ≤ rem-16
  · have upc : u.pc = pc c 88 := by simpa only [more, ↓reduceIte] using hupc
    obtain ⟨t,k,used,rest,hsum,hrst,hkp,hkb,ht,hi,htpc,ht7⟩ :=
      literal_exact16_loop c a original u (copied+16) (rem-16) hu upc hu7 more
        (by omega) (by omega) (by omega)
    refine ⟨t,5+k,16+used,rest,by omega,hrst,by omega,by omega,
      segment_trans c s u t 5 k hs ht,?_,htpc,ht7⟩
    simpa only [Nat.add_assoc] using hi
  · refine ⟨u,5,16,rem-16,by omega,by omega,by decide,by decide,hs,hu,?_,hu7⟩
    simpa only [more, ↓reduceIte] using hupc
termination_by rem
decreasing_by omega

theorem exact_start_eq (s : State) (rem : Nat) (hb : rem < 2^64)
    (hx7 : s.x 7 = BitVec.ofNat 64 rem) :
    execute [86,87] s =
      {s with flags := cmpFlags (BitVec.ofNat 64 rem) 16, pc := if rem < 16 then s.pc+28 else s.pc+8} := by
  have hflag : condition (addWithCarry (BitVec.ofNat 64 rem)
      18446744073709551599#64 true).2 3#4 = decide (rem < 16) := by
    simpa [Nat.mod_eq_of_lt hb] using condition_lo (BitVec.ofNat 64 rem) 16
  simp only [execute, Machine.execWords, word_86, word_87, exec_cmp, Lower.exec_branchCond]
  simp [operandSP, cmpFlags, operand, State.read, State.readX, Width.bits, hx7,
    hflag, BitVec.add_assoc]

theorem exact_start_segment (c : Context) (s : State)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 86) :
    Segment c s (execute [86,87] s) 2 := by
  apply follows_segment c [86,87] s hp
  simp [Follows, Machine.WordsSafe, and_assoc, exec_cmp, hpc, AccessSafe, accesses, pc, ptr, BitVec.add_assoc]

theorem literal_exact_copy (c : Context) (a : Abstract.State) (original s : State)
    (copied rem : Nat) (h : LiteralState c a original s copied)
    (hpc : s.pc = pc c 86) (hx7 : s.x 7 = BitVec.ofNat 64 rem) (hb : rem < 2^64)
    (hin : a.pos+copied+rem ≤ c.args.n) (hout : a.out.size+copied+rem ≤ c.args.cap) :
    ∃ t k, 0 < k ∧ k ≤ rem+14 ∧ Segment c s t k ∧
      LiteralState c a original t (copied+rem) ∧ t.pc = pc c 105 := by
  let u := execute [86,87] s
  have hs := exact_start_segment c s h.image hpc
  have he := exact_start_eq s rem hb hx7
  have hu : LiteralState c a original u copied := by
    apply h.forward hs
    · rw [he]
    · rw [he]
    · rw [he]
    · intro r hr; rw [he]
  have hu7 : u.x 7 = BitVec.ofNat 64 rem := by
    change (execute [86,87] s).x 7 = _
    rw [he]; exact hx7
  by_cases short : rem < 16
  · have upc : u.pc = pc c 93 := by
      change (execute [86,87] s).pc = _
      rw [he]; simp [short,hpc,pc,ptr,BitVec.add_assoc]
    obtain ⟨t,k,hkp,hkb,ht,hi,htpc,_⟩ := literal_exact_tail c a original u copied rem
      hu upc hu7 short hin hout
    exact ⟨t,2+k,by omega,by omega,segment_trans c s u t 2 k hs ht,hi,htpc⟩
  · have upc : u.pc = pc c 88 := by
      change (execute [86,87] s).pc = _
      rw [he]; simp [short,hpc,pc,ptr,BitVec.add_assoc]
    obtain ⟨v,k,used,rest,hsum,hrst,hkp,hkb,ht,hi,htpc,ht7⟩ := literal_exact16_loop
      c a original u copied rem hu upc hu7 (by omega) hb hin hout
    obtain ⟨t,n,hnp,hnb,hn,hni,hnpc,_⟩ := literal_exact_tail c a original v (copied+used)
      rest hi htpc ht7 hrst (by omega) (by omega)
    refine ⟨t,2+k+n,by omega,by omega,
      segment_trans c s v t (2+k) n (segment_trans c s u v 2 k hs ht) hn,?_,hnpc⟩
    have hcount : copied+used+rest = copied+rem := by omega
    simpa only [hcount] using hni

end Lz4W.Paths.L
