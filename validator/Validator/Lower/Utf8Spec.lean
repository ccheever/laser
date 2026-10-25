import Validator.Lower.Utf8Theorem
import Validator.Showcase.Utf8Proof

/-!
[inferred] Compose with the parallel source proof. Its generic constants, loop,
and tail lemmas also discharge arbitrary entry scratch; the canonical run theorem
is retained explicitly in the headline. This import becomes local after merge.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — independent source and word proofs compose.
-/
namespace Validator.Lower.Utf8Composition
open Showcase Showcase.Utf8Program Showcase.FragmentExt Validator.Utf8
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false
theorem arbitrary_setup (f : Nat) (m : Mem) (a : Args) (s0 : State)
    (hmem : s0.mem = m) (h0 : s0.x 0 = a.src) (h1 : s0.x 1 = BitVec.ofNat 64 a.n)
    (hn : a.n < 2^64) : ∃ s,
    FragmentExt.exec f Utf8Program.setup s0 = some s ∧
    s.x 0 = a.src ∧ s.x 1 = BitVec.ofNat 64 (a.n%64) ∧
    s.x 3 = a.src + BitVec.ofNat 64 (64*(a.n/64)) ∧ s.mem = m ∧ Ready s ∧ Utf8Program.Good s ∧
    (∀ bs, Accept s bs = scanByte 0 0 0 bs) := by
  obtain ⟨u,hu,hux,hum,hur,hup,hue,hui⟩ := constants_correct f s0
  have hround : BitVec.ofNat 64 a.n &&& (18446744073709551552#64) =
      BitVec.ofNat 64 (64*(a.n/64)) := by
    apply BitVec.eq_of_toNat_eq
    rw [Showcase.Utf8Layer.high_mask_nat]
    simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hn]
    have hb : 64*(a.n/64) < 2^64 := by omega
    rw [Nat.mod_eq_of_lt hb]
  have hrem : BitVec.ofNat 64 a.n &&& (63#64) = BitVec.ofNat 64 (a.n%64) := by
    apply BitVec.eq_of_toNat_eq
    have hh := Showcase.Utf8Layer.low_mask (BitVec.ofNat 64 a.n)
    change (BitVec.ofNat 64 a.n &&& (63#64)).toNat = (BitVec.ofNat 64 a.n).toNat%64 at hh
    rw [hh]
    simp [Nat.mod_eq_of_lt hn, Nat.mod_eq_of_lt (show a.n%64 < 2^64 by omega)]
  let s := (u.setX 3 (a.src + BitVec.ofNat 64 (64*(a.n/64)))).setX 1 (BitVec.ofNat 64 (a.n%64))
  have hs : FragmentExt.exec f Utf8Program.setup s0 = some s := by
    simp only [Utf8Program.setup,FragmentExt.block,List.foldr_cons,List.foldr_nil,FragmentExt.exec,hu,Option.bind_some]
    simp [FragmentExt.exec,i,FragmentExt.Instr.eval,
      Showcase.Instr.eval,Arg.eval,IntOp.eval,State.setX,hux,h0,h1,round_mask,rem_mask,hround,hrem,s]
    funext r
    by_cases h1 : r = 1 <;> by_cases h3 : r = 3 <;> simp [h1,h3]
  refine ⟨s,hs,?_,?_,?_,hum.trans hmem,?_,?_,?_⟩
  · simp [s,State.setX,hux,h0]
  · simp [s,State.setX]
  · simp [s,State.setX]
  · exact hur
  · have hi : Lookup.incomplete (splat 0) = splat 0 := by decide
    refine ⟨?_,?_⟩
    · change u.v inc = Lookup.incomplete (u.v prev)
      rw [hui,hup,hi]
    · intro _
      change Safe (u.v prev)
      rw [hup]
      exact ⟨0,by decide⟩
  · intro bs
    change (Lookup.allZero (u.v err) && scanByte (lane (u.v prev) 13)
      (lane (u.v prev) 14) (lane (u.v prev) 15) bs) = _
    rw [hue,hup]
    simp [lane_splat,show Lookup.allZero (splat (0#8)) = true from by decide]

/-- [inferred] General sufficient-fuel form, including exact x0 and memory.
The fuel counts full-block iterations; tail operations require no loop fuel. -/
theorem arbitrary_correct (f : Nat) (m : Mem) (a : Args) (s0 : State)
    (hmem : s0.mem = m) (h0 : s0.x 0 = a.src) (h1 : s0.x 1 = BitVec.ofNat 64 a.n)
    (readable : Addr → Prop) (contract : Contract readable a) (hf : a.n/64 < f) : ∃ t,
    FragmentExt.exec f program s0 = some t ∧ t.mem = m ∧
    t.x 0 = if Spec.valid (Showcase.Utf8Layer.bytes m a.src a.n) then 1 else 0 := by
  have hn : a.n < 2^64 := by have := contract.noWrap; omega
  have hend : a.src.toNat + 64*(a.n/64) < 2^64 := by have := contract.noWrap; omega
  obtain ⟨s,hs,hs0,hs1,hs3,hsm,hsr,hsg,hsa⟩ := arbitrary_setup f m a s0 hmem h0 h1 hn
  have hp : (s.x 0).toNat = a.src.toNat := by rw [hs0]
  have he : (s.x 3).toNat = a.src.toNat + 64*(a.n/64) := by
    rw [hs3,BitVec.toNat_add,BitVec.toNat_ofNat]
    have hlen : 64*(a.n/64) < 2^64 := by omega
    rw [Nat.mod_eq_of_lt hlen,Nat.mod_eq_of_lt hend]
  obtain ⟨u,hu,hu0,hu1,hu3,hum,hur,hug,hua⟩ := fullBlocks_correct (a.n/64) f s
    a.src.toNat (a.src.toNat+64*(a.n/64)) hsr hsg hp he rfl hend hf
  obtain ⟨t,ht,htm,ht0⟩ := tail_correct f u (a.n%64) hur (hu1.trans hs1) (by omega)
  refine ⟨t,?_,htm.trans (hum.trans hsm),?_⟩
  · change FragmentExt.exec f (FragmentExt.block
      ([constants,.inst (.andImm 3 1 ⟨57,58⟩),i (.bin .add 3 0 (.reg 3)),
        .inst (.andImm 1 1 ⟨5,0⟩)] ++ [fullBlocks,loads,tailMasks,checkFour,finish]))
      s0 = some t
    rw [Showcase.Utf8Layer.exec_block_append]
    change (FragmentExt.exec f Utf8Program.setup s0).bind
      (FragmentExt.exec f (.seq fullBlocks Utf8Program.tail)) = some t
    rw [hs,Option.bind_some,FragmentExt.exec,hu,Option.bind_some,ht]
  · rw [ht0,hua,hsa]
    have hinput : Showcase.Utf8Layer.bytes s.mem (s.x 0) (64*(a.n/64)) ++ tailBytes u.mem (u.x 0) (a.n%64) =
        Showcase.Utf8Layer.bytes m a.src a.n ++ List.replicate (64-a.n%64) 0 := by
      rw [hsm,hs0,hum,hsm,hu0,hs3,tailBytes]
      rw [← List.append_assoc,← Showcase.Utf8Layer.bytes_add]
      congr 2
      omega
    rw [hinput]
    let padded := Showcase.Utf8Layer.bytes m a.src a.n ++ List.replicate (64-a.n%64) 0
    have halign : padded.length%16 = 0 := by
      simp only [padded,List.length_append,Showcase.Utf8Layer.bytes_length,List.length_replicate]
      omega
    have hlookup : scanByte 0 0 0 padded = Lookup.valid padded := by
      rw [Lookup.valid,Lookup.blocks_scalar,Showcase.Utf8Layer.flatten_aligned padded halign]
      simp [lane_splat]
    rw [hlookup,Lookup.correct,spec_append_zeros]


end Validator.Lower.Utf8Composition

namespace Validator.Lower.Utf8Lower
open Showcase.Utf8Program (Args)
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000

-- The Boolean iff/canonical run are correctness corollaries; SP/x30 follow from ABIFrame.
theorem encoded_refines_spec (readable : Addr → Prop) (a : Args)
    (base ret : Addr) (s : Arm64.State) (h : Entry readable a base ret s) :
    ∃ k u, k ≤ stepBound a ∧ Arm64.run k s = some u ∧ u.pc = ret ∧
      u.x 0 = (if Validator.Utf8.Spec.valid (Showcase.Utf8Layer.bytes s.mem a.src a.n) then 1 else 0) ∧
      (u.x 0 = 1 ↔ Validator.Utf8.Spec.valid (Showcase.Utf8Layer.bytes s.mem a.src a.n) = true) ∧
      Showcase.Utf8Program.run s.mem a = some (u.x 0 != 0) ∧
      u.sp = s.sp ∧ u.x 30 = s.x 30 ∧ Utf8Layer.ABIFrame s u ∧ u.mem = s.mem ∧
      LegalRun base ret s k ∧ MemorySafeRun readable a base s k := by
  obtain ⟨k,u,t,hk,hr,hpc,he,hv,hx,hsp,hlr,hab,hm,hl,hs⟩ := encoded_refines_fragment readable a base ret s h
  obtain ⟨t',he',_,hx'⟩ := Utf8Composition.arbitrary_correct (a.n/64+1) s.mem a
    (Utf8Layer.view s) rfl h.src h.length readable h.data (by omega)
  have ht : t = t' := Option.some.inj (he.symm.trans he')
  have hu : u.x 0 = (if Validator.Utf8.Spec.valid (Showcase.Utf8Layer.bytes s.mem a.src a.n) then 1 else 0) := by
    rw [hx,ht,hx']
  refine ⟨k,u,hk,hr,hpc,hu,?_,?_,hsp,hlr,hab,hm,hl,hs⟩
  · rw [hu]
    cases Validator.Utf8.Spec.valid (Showcase.Utf8Layer.bytes s.mem a.src a.n) <;> decide
  · rw [Showcase.Utf8Program.correct s.mem a h.data,hu]
    cases Validator.Utf8.Spec.valid (Showcase.Utf8Layer.bytes s.mem a.src a.n) <;> decide

#print axioms Utf8Composition.arbitrary_correct
#print axioms encoded_refines_spec
end Validator.Lower.Utf8Lower
