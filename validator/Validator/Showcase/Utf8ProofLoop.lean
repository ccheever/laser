import Validator.Showcase.Utf8ProofBody
import Validator.Showcase.Utf8LayerLoop

/-!
[inferred] Full-block loop invariant and explicit linear fuel bound. The
quantified suffix in `Accept` composes the loop with the unconditional tail.
-- @ref LLP 0002.003#113-s1-the-crux — program loop, distinct from the ISA proof.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt Validator.Utf8

set_option maxRecDepth 10000
set_option maxHeartbeats 4000000
set_option linter.unusedSimpArgs false

theorem fullBlocks_correct (k f : Nat) (s : State) (p e : Nat)
    (hr : Ready s) (hg : Good s) (hp : (s.x 0).toNat = p) (he : (s.x 3).toNat = e)
    (hend : e = p+64*k) (hb : e < 2^64) (hf : k < f) : ∃ t,
    FragmentExt.exec f fullBlocks s = some t ∧ t.x 0 = s.x 3 ∧ t.x 1 = s.x 1 ∧
    t.x 3 = s.x 3 ∧ t.mem = s.mem ∧ Ready t ∧ Good t ∧
    (∀ bs, Accept t bs = Accept s (Utf8Layer.bytes s.mem (s.x 0) (64*k) ++ bs)) := by
  induction k generalizing f s p with
  | zero =>
    have hx : s.x 0 = s.x 3 := by apply BitVec.eq_of_toNat_eq; omega
    refine ⟨s,?_,hx,rfl,rfl,rfl,hr,hg,?_⟩
    · simp [fullBlocks,FragmentExt.exec,Cond.eval,Arg.eval,hx]
    · intro bs; simp [Utf8Layer.bytes]
  | succ k ih =>
    cases f with
    | zero => omega
    | succ f =>
      obtain ⟨u,hu,hu0,hu1,hu3,hum,hur,hug,hua⟩ := loopBody_correct f s hr hg
      have hup : (u.x 0).toNat = p+64 := by
        rw [hu0,BitVec.toNat_add,hp]
        have hh : p+64 < 2^64 := by omega
        change (p+64)%2^64 = p+64
        exact Nat.mod_eq_of_lt hh
      have hue : (u.x 3).toNat = e := by rw [hu3,he]
      obtain ⟨t,ht,ht0,ht1,ht3,htm,htr,htg,hta⟩ := ih f u (p+64) hur hug hup hue (by omega) (by omega)
      have resume :
          (if (⟨.lo,0,.reg 3⟩ : Cond).eval u then
            FragmentExt.exec f (.doWhile ⟨.lo,0,.reg 3⟩ loopBody) u else some u) =
          FragmentExt.exec f fullBlocks u := by
        by_cases hk : k = 0
        · have hx : u.x 0 = u.x 3 := by apply BitVec.eq_of_toNat_eq; omega
          simp [fullBlocks,FragmentExt.exec,Cond.eval,Arg.eval,hx,BitVec.lt_irrefl]
        · have hlt : u.x 0 < u.x 3 := by change (u.x 0).toNat < (u.x 3).toNat; omega
          have hne : u.x 0 ≠ u.x 3 := by intro hh; have := congrArg BitVec.toNat hh; omega
          simp [fullBlocks,FragmentExt.exec,Cond.eval,Arg.eval,hlt,hne]
      have hc : (⟨.eq,0,.reg 3⟩ : Cond).eval s = false := by
        have hn : s.x 0 ≠ s.x 3 := by intro hh; have := congrArg BitVec.toNat hh; omega
        simp [Cond.eval,Arg.eval,hn]
      refine ⟨t,?_,ht0.trans hu3,ht1.trans hu1,ht3.trans hu3,htm.trans hum,htr,htg,?_⟩
      · rw [fullBlocks,FragmentExt.exec,hc]
        simp only [Bool.false_eq_true,↓reduceIte]
        rw [FragmentExt.exec,hu,Option.bind_some,resume]
        exact ht
      · intro bs
        rw [hta,hua]
        have hs : Utf8Layer.bytes s.mem (s.x 0) (64*(k+1)) =
            Utf8Layer.bytes s.mem (s.x 0) 64 ++ Utf8Layer.bytes u.mem (u.x 0) (64*k) := by
          rw [show 64*(k+1) = 64+64*k by omega,Utf8Layer.bytes_add]
          rw [hum,hu0]
          rfl
        rw [hs,List.append_assoc]

end Validator.Showcase.Utf8Program
