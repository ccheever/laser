import Lz4W.Paths.TBytes

/-! [inferred] Offset and remaining-length tests select exact copy widths.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — no load beyond initialized history.
-/
namespace Lz4W.Paths.T
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option linter.unusedSimpArgs false

theorem chunk_test (c : Context) (a : Abstract.State) (off len k : Nat) (wide : Bool)
    (s : State) (hr : CopyRegs c a off len k s) (hh : off ≤ a.out.size) (hk : k ≤ len)
    (hc : a.out.size+len ≤ c.args.cap) (hlim : c.args.cap ≤ Lz4Spec.maxBytes)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c (chunkWord wide-5)) :
    ∃ t count, count ≤ 5 ∧ 0 < count ∧ Segment c s t count ∧
      CopyRegs c a off len k t ∧ t.mem = s.mem ∧
      t.pc = pc c (if chunkWidth wide ≤ off ∧ k+chunkWidth wide ≤ len
        then chunkWord wide else chunkWord wide+5) := by
  let js := if chunkWidth wide ≤ off then
    [chunkWord wide-5,chunkWord wide-4,chunkWord wide-3,chunkWord wide-2,chunkWord wide-1]
    else [chunkWord wide-5,chunkWord wide-4]
  let t := execs js s
  have he : s.x 10 - s.x 2 = BitVec.ofNat 64 (len-k) := by
    rw [hr.matchEnd,hr.output,ptr_sub_ptr _ _ _ (by omega)]
    congr 1; omega
  have hn : len-k < 2^64 := by
    have := c.contract.dstNoWrap
    unfold NoWrap at this; omega
  have hoff : off < 2^32 := by unfold Lz4Spec.maxBytes at hlim; omega
  have offGuard : ((BitVec.ofNat 64 off).setWidth 32 <
      (BitVec.ofNat 64 (chunkWidth wide)).setWidth 32) ↔ off < chunkWidth wide := by
    simp only [BitVec.setWidth_ofNat_of_le (by decide : 32 ≤ 64),BitVec.lt_def,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt hoff, Nat.mod_eq_of_lt (show chunkWidth wide < 2^32 by cases wide <;> decide)]
  have remGuard : (BitVec.ofNat 64 (len-k) < BitVec.ofNat 64 (chunkWidth wide)) ↔
      len < k+chunkWidth wide := by
    rw [BitVec.lt_def,nat64 _ hn,nat64 _ (by cases wide <;> decide)]
    omega
  have offLow : off < chunkWidth wide ↔ ¬chunkWidth wide ≤ off := by omega
  have remLow : len-k < chunkWidth wide ↔ ¬k+chunkWidth wide ≤ len := by omega
  have chain : Chain c js s := by
    by_cases enough : chunkWidth wide ≤ off <;> cases wide <;>
      simp only [chunkWidth,chunkSize,Size.bytes,Bool.false_eq_true,ite_false,ite_true] at enough offGuard offLow ⊢ <;>
      simp [-Lower.exec_add,js,Chain, Machine.WordsSafe, and_assoc,ops,chunkWord,chunkWidth,chunkSize,Size.bytes,State.readX,State.writeX,hpc,hr.offset,
        AccessSafe,accesses,pc,ptr,BitVec.add_assoc,he,enough,Nat.mod_eq_of_lt hoff,offLow]
  have preserve : ∀ r : Fin 31, r ≠ 7 → r ≠ 12 → t.x r = s.x r := by
    intro r h7 h12
    have h7' : r.val ≠ 7 := fun h => h7 (Fin.ext h)
    by_cases enough : chunkWidth wide ≤ off <;> cases wide <;>
      simp only [chunkWidth,chunkSize,Size.bytes,Bool.false_eq_true,ite_false,ite_true] at enough <;>
      simp [-Lower.exec_add,t,js,execs, Machine.execWords,ops,chunkWord,chunkWidth,chunkSize,Size.bytes,
        State.readX,State.writeX,h7',enough]
  have mem : t.mem = s.mem := by
    by_cases enough : chunkWidth wide ≤ off <;> cases wide <;>
      simp only [chunkWidth,chunkSize,Size.bytes,Bool.false_eq_true,ite_false,ite_true] at enough <;>
      simp [-Lower.exec_add,t,js,execs, Machine.execWords,ops,chunkWord,chunkWidth,chunkSize,Size.bytes,
        State.readX,State.writeX,enough]
  have loc : t.pc = pc c (if chunkWidth wide ≤ off ∧ k+chunkWidth wide ≤ len
      then chunkWord wide else chunkWord wide+5) := by
    by_cases enough : chunkWidth wide ≤ off <;> by_cases more : k+chunkWidth wide ≤ len <;> cases wide <;>
      simp only [chunkWidth,chunkSize,Size.bytes,Bool.false_eq_true,ite_false,ite_true] at enough more offGuard remGuard offLow remLow ⊢ <;>
      simp [-Lower.exec_add,t,js,execs, Machine.execWords,ops,chunkWord,chunkWidth,chunkSize,Size.bytes,State.readX,State.writeX,
        hpc,hr.offset,he,enough,more,pc,ptr,BitVec.add_assoc,Nat.mod_eq_of_lt hoff,Nat.mod_eq_of_lt hn,offLow,remLow]
  refine ⟨t,js.length,?_,?_,chain_segment c js s hp chain,copyRegs_congr hr preserve,mem,loc⟩
  · unfold js; split <;> simp only [List.length_cons,List.length_nil] <;> omega
  · unfold js; split <;> simp only [List.length_cons,List.length_nil] <;> omega

-- [inferred] One tested width consumes as many chunks as possible, then rejoins
-- the next width's test. The loose count bound pays from bytes actually copied.
theorem chunks (c : Context) (a : Abstract.State) (off len k : Nat) (wide : Bool)
    (s : State) (ho : 0 < off) (hh : off ≤ a.out.size) (hk : k ≤ len)
    (hc : a.out.size+len ≤ c.args.cap) (hlim : c.args.cap ≤ Lz4Spec.maxBytes)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c (chunkWord wide-5))
    (hr : CopyRegs c a off len k s)
    (hb : Prefix s.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k)) :
    ∃ t k' count, k ≤ k' ∧ k' ≤ len ∧ count ≤ 5+5*(k'-k) ∧ Segment c s t count ∧
      CopyRegs c a off len k' t ∧
      Prefix t.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k') ∧
      t.pc = pc c (chunkWord wide+5) := by
  obtain ⟨v,steps,cost,pos,first,vr,vm,vpc⟩ := chunk_test c a off len k wide s hr hh hk hc hlim hp hpc
  have vb : Prefix v.mem c.args.dst (a.out ++ Lz4Spec.matchBytes a.out off len) (a.out.size+k) := by rw [vm]; exact hb
  by_cases copy : chunkWidth wide ≤ off ∧ k+chunkWidth wide ≤ len
  · have vp : Placed c.base v.mem := by rw [vm]; exact hp
    obtain ⟨t,k',count,lower,upper,tail,countCost,rest,tr,tb,tpc⟩ := chunk_loop c a off len k wide v
      ho hh copy.1 copy.2 hc vp (by simpa only [ite_eq_left copy] using vpc) vr vb
    exact ⟨t,k',steps+count,by omega,upper,by omega,
      segment_trans c s v t steps count first rest,tr,tb,tpc⟩
  · exact ⟨v,k,steps,by omega,hk,by omega,first,vr,vb,
      by simpa only [ite_eq_right copy] using vpc⟩

#print axioms chunk_test
#print axioms chunks
end Lz4W.Paths.T
