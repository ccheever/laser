import Validator.Showcase.Utf8ProofLoop
import Validator.Showcase.Utf8ProofFinish

/-!
[inferred] Fragment-level UTF-8 correctness, for arbitrary memory and padding.
Lookup is an intermediate proved model; the public result names Spec.valid.
The machine-word refinement is a separate lane and is not assumed here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — kernel-checked source boundary.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt Validator.Utf8

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

def setup : FragmentExt.Stmt := FragmentExt.block [constants,
  .inst (.andImm 3 1 ⟨57,58⟩), i (.bin .add 3 0 (.reg 3)),
  .inst (.andImm 1 1 ⟨5,0⟩)]

theorem round_mask : LogicalImm64.value ⟨57,58⟩ = (18446744073709551552#64) := by decide
theorem rem_mask : LogicalImm64.value ⟨5,0⟩ = (63#64) := by decide

theorem setup_correct (f : Nat) (m : Mem) (a : Args) (hn : a.n < 2^64) : ∃ s,
    FragmentExt.exec f setup (initial m a) = some s ∧
    s.x 0 = a.src ∧ s.x 1 = BitVec.ofNat 64 (a.n%64) ∧
    s.x 3 = a.src + BitVec.ofNat 64 (64*(a.n/64)) ∧ s.mem = m ∧ Ready s ∧ Good s ∧
    (∀ bs, Accept s bs = scanByte 0 0 0 bs) := by
  obtain ⟨u,hu,hux,hum,hur,hup,hue,hui⟩ := constants_correct f (initial m a)
  have hround : BitVec.ofNat 64 a.n &&& (18446744073709551552#64) =
      BitVec.ofNat 64 (64*(a.n/64)) := by
    apply BitVec.eq_of_toNat_eq
    rw [Utf8Layer.high_mask_nat]
    simp only [BitVec.toNat_ofNat, Nat.mod_eq_of_lt hn]
    have hb : 64*(a.n/64) < 2^64 := by omega
    rw [Nat.mod_eq_of_lt hb]
  have hrem : BitVec.ofNat 64 a.n &&& (63#64) = BitVec.ofNat 64 (a.n%64) := by
    apply BitVec.eq_of_toNat_eq
    have hh := Utf8Layer.low_mask (BitVec.ofNat 64 a.n)
    change (BitVec.ofNat 64 a.n &&& (63#64)).toNat = (BitVec.ofNat 64 a.n).toNat%64 at hh
    rw [hh]
    simp [Nat.mod_eq_of_lt hn, Nat.mod_eq_of_lt (show a.n%64 < 2^64 by omega)]
  let s := (u.setX 3 (a.src + BitVec.ofNat 64 (64*(a.n/64)))).setX 1 (BitVec.ofNat 64 (a.n%64))
  have hs : FragmentExt.exec f setup (initial m a) = some s := by
    simp only [setup,FragmentExt.block,List.foldr_cons,List.foldr_nil,FragmentExt.exec,hu,Option.bind_some]
    simp [FragmentExt.exec,i,FragmentExt.Instr.eval,
      Showcase.Instr.eval,Arg.eval,IntOp.eval,State.setX,hux,initial,round_mask,rem_mask,hround,hrem,s]
    funext r
    by_cases h1 : r = 1 <;> by_cases h3 : r = 3 <;> simp [h1,h3]
  refine ⟨s,hs,?_,?_,?_,hum,?_,?_,?_⟩
  · simp [s,State.setX,hux,initial]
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
theorem correct_with_fuel (f : Nat) (m : Mem) (a : Args) (readable : Addr → Prop)
    (contract : Contract readable a) (hf : a.n/64 < f) : ∃ t,
    FragmentExt.exec f program (initial m a) = some t ∧ t.mem = m ∧
    t.x 0 = if Spec.valid (Utf8Layer.bytes m a.src a.n) then 1 else 0 := by
  have hn : a.n < 2^64 := by have := contract.noWrap; omega
  have hend : a.src.toNat + 64*(a.n/64) < 2^64 := by have := contract.noWrap; omega
  obtain ⟨s,hs,hs0,hs1,hs3,hsm,hsr,hsg,hsa⟩ := setup_correct f m a hn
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
      (initial m a) = some t
    rw [Utf8Layer.exec_block_append]
    change (FragmentExt.exec f setup (initial m a)).bind
      (FragmentExt.exec f (.seq fullBlocks tail)) = some t
    rw [hs,Option.bind_some,FragmentExt.exec,hu,Option.bind_some,ht]
  · rw [ht0,hua,hsa]
    have hinput : Utf8Layer.bytes s.mem (s.x 0) (64*(a.n/64)) ++ tailBytes u.mem (u.x 0) (a.n%64) =
        Utf8Layer.bytes m a.src a.n ++ List.replicate (64-a.n%64) 0 := by
      rw [hsm,hs0,hum,hsm,hu0,hs3,tailBytes]
      rw [← List.append_assoc,← Utf8Layer.bytes_add]
      congr 2
      omega
    rw [hinput]
    let padded := Utf8Layer.bytes m a.src a.n ++ List.replicate (64-a.n%64) 0
    have halign : padded.length%16 = 0 := by
      simp only [padded,List.length_append,Utf8Layer.bytes_length,List.length_replicate]
      omega
    have hlookup : scanByte 0 0 0 padded = Lookup.valid padded := by
      rw [Lookup.valid,Lookup.blocks_scalar,Utf8Layer.flatten_aligned padded halign]
      simp [lane_splat]
    rw [hlookup,Lookup.correct,spec_append_zeros]

/-- [inferred] Fixed API fuel n/64+1 terminates and returns exactly 0 or 1. -/
theorem correct_state (m : Mem) (a : Args) {readable : Addr → Prop}
    (contract : Contract readable a) : ∃ t,
    runState m a = some t ∧ t.mem = m ∧
    t.x 0 = if Spec.valid (Utf8Layer.bytes m a.src a.n) then 1 else 0 :=
  correct_with_fuel (a.n/64+1) m a readable contract (by omega)

/-- [inferred] Every contractual input, including arbitrary padding contents.
This public statement contains the independent byte grammar directly. -/
theorem correct (m : Mem) (a : Args) {readable : Addr → Prop}
    (contract : Contract readable a) :
    run m a = some (Spec.valid (Utf8Layer.bytes m a.src a.n)) := by
  obtain ⟨t,ht,hm,h0⟩ := correct_state m a contract
  rw [run,ht,Option.map_some]
  congr 1
  rw [observe,h0]
  cases Spec.valid (Utf8Layer.bytes m a.src a.n) <;> decide

#print axioms correct
#print axioms correct_state
#print axioms correct_with_fuel
end Validator.Showcase.Utf8Program
