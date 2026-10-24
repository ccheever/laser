import Validator.Lower.Variant.StepMachine

/-!
[inferred] Every prefix is an actual fetch/decode run. The final return PC is
handled separately from in-image instruction locations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — PC alignment and unused SP.
-/
namespace Validator.Lower.Variant
set_option maxRecDepth 8192
set_option maxHeartbeats 1000000

theorem prefix_at (base : Addr) (out : Region) (xs : List Arm64.Instr) (s : Arm64.State)
    (hf : Fetches xs s) (hp : FramedPath base out xs s)
    (k : Nat) (hk : k < xs.length) (t : Arm64.State) (ht : Arm64.run k s = some t) :
    ∃ i, At base i t := by
  induction xs generalizing s k with
  | nil => simp at hk
  | cons i xs ih =>
    cases k with
    | zero => have he : s = t := Option.some.inj ht
              exact ⟨i,he ▸ hp.1⟩
    | succ k =>
      have hn : Arm64.run k (Arm64.exec i s) = some t := by
        simpa [Arm64.run,Arm64.step,hf.1] using ht
      exact ih _ hf.2 hp.2.2 k (by simpa using hk) hn

theorem prefix_sp (base : Addr) (out : Region) (xs : List Arm64.Instr) (s : Arm64.State)
    (hf : Fetches xs s) (hp : FramedPath base out xs s)
    (k : Nat) (hk : k ≤ xs.length) (t : Arm64.State) (ht : Arm64.run k s = some t) :
    t.sp = s.sp := by
  induction xs generalizing s k with
  | nil => have h0 : k = 0 := by simpa using hk
           subst k
           exact congrArg Arm64.State.sp (Option.some.inj ht).symm
  | cons i xs ih =>
    cases k with
    | zero => exact congrArg Arm64.State.sp (Option.some.inj ht).symm
    | succ k =>
      have hn : Arm64.run k (Arm64.exec i s) = some t := by
        simpa [Arm64.run,Arm64.step,hf.1] using ht
      obtain ⟨j,_,hi⟩ := hp.1
      have hi' := (image_keeps j s).1
      rw [hi] at hi'
      exact (ih _ hf.2 hp.2.2 k (by simpa using hk) hn).trans hi'

theorem at_location (base : Addr) (i : Arm64.Instr) (s : Arm64.State)
    (ha : base.toNat % 4 = 0) (hn : (imageRegion base).NoWrap) (hp : At base i s) :
    s.pc.toNat % 4 = 0 ∧ (codeRegion base).Contains s.pc := by
  obtain ⟨j,hpc,_⟩ := hp
  change base.toNat + 4*Image.words.length < 2^64 at hn
  have hj := j.isLt
  have sizes := Image.sizes
  rw [hpc]
  have hx := add_toNat base (4*j.val) (by omega)
  rw [hx]
  constructor
  · omega
  · change base.toNat ≤ (base+BitVec.ofNat 64 (4*j.val)).toNat ∧
      (base+BitVec.ofNat 64 (4*j.val)).toNat < base.toNat+4*Image.intended.length
    rw [hx]
    omega

def LegalRun (base ret : Addr) (s : Arm64.State) (n : Nat) : Prop :=
  ∀ k, k ≤ n → ∀ t, Arm64.run k s = some t →
    (k < n → t.pc.toNat % 4 = 0 ∧ (codeRegion base).Contains t.pc ∧ t.pc ≠ ret) ∧
    (k = n → t.pc = ret ∧ t.pc.toNat % 4 = 0) ∧ t.sp = s.sp

theorem legal_of_path (base ret : Addr) (out : Region) (xs : List Arm64.Instr) (s : Arm64.State)
    (ha : base.toNat % 4 = 0) (hr : ret.toNat % 4 = 0) (hn : (imageRegion base).NoWrap)
    (hout : ¬ (codeRegion base).Contains ret)
    (hf : Fetches xs s) (hp : FramedPath base out xs s) (he : (execList xs s).pc = ret) :
    LegalRun base ret s xs.length := by
  intro k hk t ht
  have hs := prefix_sp base out xs s hf hp k hk t ht
  refine ⟨?_,?_,hs⟩
  · intro hlt
    obtain ⟨i,hi⟩ := prefix_at base out xs s hf hp k hlt t ht
    have hl := at_location base i t ha hn hi
    exact ⟨hl.1,hl.2,fun heq => hout (heq ▸ hl.2)⟩
  · intro hlast
    subst k
    have ht' : t = execList xs s := Option.some.inj (ht.symm.trans (run_of_fetches xs s hf))
    have htpc : t.pc = ret := by rw [ht',he]
    exact ⟨htpc,by rw [htpc]; exact hr⟩

#print axioms prefix_at
#print axioms prefix_sp
#print axioms at_location
#print axioms legal_of_path
end Validator.Lower.Variant
