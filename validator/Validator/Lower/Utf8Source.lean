import Validator.Lower.Utf8Blocks

/-!
[inferred] Termination and cursor bounds use only scalar bookkeeping. No UTF-8
validity lemma, padding value, or fragment correctness theorem is assumed.
-- @ref LLP 0002.003#113-s1-the-crux — finite runs and contract-bounded loads.
-/
namespace Validator.Lower.Utf8Lower
open Showcase Showcase.Utf8Program
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem high_mask (x : BitVec 64) : x &&& 0xffffffffffffffc0#64 = (x >>> 6) <<< 6 := by
  have hm : ∀ j : Fin 64, (0xffffffffffffffc0#64).getLsbD j.val = decide (6 ≤ j.val) := by decide
  apply BitVec.eq_of_getLsbD_eq
  intro j hj
  rw [BitVec.getLsbD_and, hm ⟨j,hj⟩]
  simp only [BitVec.getLsbD_shiftLeft, BitVec.getLsbD_ushiftRight]
  by_cases h : 6 ≤ j
  · simp [h, hj, show 6+(j-6) = j by omega]
  · simp [h, show ¬6 ≤ j by omega]

theorem high_nat (n : Nat) (hn : n < 2^64) :
    BitVec.ofNat 64 n &&& 0xffffffffffffffc0#64 = BitVec.ofNat 64 (64*(n/64)) := by
  rw [high_mask]
  apply BitVec.eq_of_toNat_eq
  simp [BitVec.toNat_shiftLeft, BitVec.toNat_ushiftRight, BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt hn, Nat.shiftLeft_eq, Nat.shiftRight_eq_div_pow, Nat.mul_comm]

theorem low_nat (n : Nat) (hn : n < 2^64) :
    BitVec.ofNat 64 n &&& 63#64 = BitVec.ofNat 64 (n%64) := by
  apply BitVec.eq_of_toNat_eq
  have h : 63 = 2^6-1 := by decide
  simp only [BitVec.toNat_and, BitVec.toNat_ofNat, Nat.mod_eq_of_lt hn]
  rw [show 63 % 2^64 = 63 by decide, h, Nat.and_two_pow_sub_one_eq_mod]
  omega

def cursor (a : Args) (j : Nat) : Addr := a.src + BitVec.ofNat 64 (64*j)

def Cursor (a : Args) (j : Nat) (s : Showcase.State) : Prop :=
  j ≤ a.n/64 ∧ s.x 0 = cursor a j ∧ s.x 3 = cursor a (a.n/64)

theorem cursor_nat (a : Args) (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (j : Nat) (hj : j ≤ a.n/64) : (cursor a j).toNat = a.src.toNat + 64*j := by
  apply Lower.add_toNat
  have := Nat.mod_add_div a.n 64
  omega

theorem cursor_next (a : Args) (j : Nat) : cursor a j + 64 = cursor a (j+1) := by
  simp [cursor, Nat.mul_add, BitVec.ofNat_add, BitVec.add_assoc]

theorem loop_cursor (a : Args) (j : Nat) (s : Showcase.State) (h : Cursor a j s)
    (hj : j < a.n/64) : Cursor a (j+1) (Utf8Layer.eval loopBody s) := by
  have hs := loop_scalars s
  exact ⟨by omega, by rw [hs.1,h.2.1,cursor_next], hs.2.2.1.trans h.2.2⟩

def loopCond : Showcase.Cond := ⟨.lo,0,.reg 3⟩

theorem loop_test (a : Args) (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (j : Nat) (s : Showcase.State) (h : Cursor a j s) :
    loopCond.eval s = decide (j < a.n/64) := by
  simp only [loopCond, Showcase.Cond.eval, Showcase.Arg.eval, h.2.1,h.2.2,
    BitVec.lt_def, cursor_nat a hn j h.1, cursor_nat a hn (a.n/64) (by omega)]
  apply Bool.eq_iff_iff.mpr
  simp only [decide_eq_true_eq]
  omega

theorem source_loop (a : Args) (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (f j : Nat) (s : Showcase.State) (h : Cursor a j s)
    (hj : j < a.n/64) (hf : a.n/64-j ≤ f) :
    ∃ t, FragmentExt.exec f (.doWhile loopCond loopBody) s = some t ∧
      Cursor a (a.n/64) t := by
  induction f generalizing j s with
  | zero => omega
  | succ f ih =>
    let u := Utf8Layer.eval loopBody s
    have hu : Cursor a (j+1) u := loop_cursor a j s h hj
    have ht := loop_test a hn (j+1) u hu
    by_cases hmore : j+1 < a.n/64
    · obtain ⟨t,he,hc⟩ := ih (j+1) u hu hmore (by omega)
      refine ⟨t,?_,hc⟩
      rw [FragmentExt.exec, Utf8Layer.simple_exec loopBody loop_simple, Option.bind_some]
      change (if loopCond.eval u then _ else _) = _
      rw [ht]
      simpa [hmore] using he
    · have heq : j+1 = a.n/64 := by have := hu.1; omega
      refine ⟨u,?_,heq ▸ hu⟩
      rw [FragmentExt.exec, Utf8Layer.simple_exec loopBody loop_simple, Option.bind_some]
      change (if loopCond.eval u then _ else _) = _
      rw [ht]
      simp [hmore,u]

theorem setup_cursor (a : Args) (s : Showcase.State)
    (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 a.n) :
    Cursor a 0 (Utf8Layer.eval setup s) := by
  have hsmall : a.n < 2^64 := by omega
  have h0' : (Utf8Layer.eval setup s).x 0 = s.x 0 := rfl
  have h3' : (Utf8Layer.eval setup s).x 3 = s.x 0 + (s.x 1 &&& 0xffffffffffffffc0#64) := by rfl
  refine ⟨by omega,?_,?_⟩
  · rw [h0',h0]; simp [cursor]
  · rw [h3',h0,h1,high_nat a.n hsmall]
    rfl

theorem fullBlocks_exec (f : Nat) (s : Showcase.State) :
    FragmentExt.exec f fullBlocks s =
      if (⟨Cmp.eq,0,Arg.reg 3⟩ : Cond).eval s then some s
      else FragmentExt.exec f (.doWhile loopCond loopBody) s := by
  rw [fullBlocks,FragmentExt.exec,exec_skip]
  rfl

theorem source_terminates (a : Args) (s : Showcase.State)
    (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (h0 : s.x 0 = a.src) (h1 : s.x 1 = BitVec.ofNat 64 a.n) :
    ∃ t, FragmentExt.exec (a.n/64+1) program s = some t := by
  let u := Utf8Layer.eval setup s
  have hu : Cursor a 0 u := setup_cursor a s hn h0 h1
  have hs : Utf8Layer.Simple setup = true := by decide
  have ht : Utf8Layer.Simple tail = true := by decide
  have hg : (⟨Cmp.eq,0,Arg.reg 3⟩ : Cond).eval u = decide (a.n/64 = 0) := by
    simp only [Showcase.Cond.eval, Showcase.Arg.eval, hu.2.1,hu.2.2, BEq.beq]
    apply Bool.eq_iff_iff.mpr
    simp only [decide_eq_true_eq]
    rw [← BitVec.toNat_inj, cursor_nat a hn 0 (by omega), cursor_nat a hn (a.n/64) (by omega)]
    omega
  by_cases hz : a.n/64 = 0
  · refine ⟨Utf8Layer.eval tail u,?_⟩
    rw [program_decomposition, exec_seq, Utf8Layer.simple_exec setup hs, Option.bind_some,
      exec_seq]
    change (FragmentExt.exec (a.n/64+1) fullBlocks u).bind _ = _
    rw [fullBlocks_exec,hg]
    simp only [hz, decide_true, ↓reduceIte, Option.bind_some]
    exact Utf8Layer.simple_exec tail ht _ u
  · obtain ⟨v,hv,hcv⟩ := source_loop a hn (a.n/64+1) 0 u hu (by omega) (by omega)
    refine ⟨Utf8Layer.eval tail v,?_⟩
    rw [program_decomposition, exec_seq, Utf8Layer.simple_exec setup hs, Option.bind_some,
      exec_seq]
    change (FragmentExt.exec (a.n/64+1) fullBlocks u).bind _ = _
    rw [fullBlocks_exec,hg]
    simp only [hz, decide_false, Bool.false_eq_true, ↓reduceIte]
    rw [hv,Option.bind_some,Utf8Layer.simple_exec tail ht]

#print axioms source_terminates
end Validator.Lower.Utf8Lower
