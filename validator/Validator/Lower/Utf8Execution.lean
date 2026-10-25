import Validator.Lower.Utf8Safety

/-!
[inferred] Reconstruct actual fetch/decode execution, retaining the S1 first-return
condition. Prefix safety quantifies over states of Arm64.run, not a separate model.
-- @ref LLP 0002.003#113-s1-the-crux — return, PC, SP, ABI, and byte access guarantees.
-/
namespace Validator.Lower.Utf8Lower
open Utf8Layer
open Showcase.Utf8Program (Args)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem path_keeps (base : Addr) (xs : List Arm64.Instr) (s : Arm64.State)
    (h : Utf8Layer.Certified (Utf8Layer.At instructions base) xs s) :
    Utf8Layer.ABIFrame s (execList xs s) ∧ (execList xs s).mem = s.mem := by
  apply Utf8Layer.certified_keeps
  apply Utf8Layer.certified_mono _ _ xs s h
  intro i t hi
  obtain ⟨j,_,he⟩ := hi
  rw [←he]
  exact List.all_eq_true.mp image_static.1 _ (List.getElem_mem _)

theorem path_fetches (base : Addr) (xs : List Arm64.Instr) (s : Arm64.State)
    (hp : Placed s.mem base) (h : Utf8Layer.Certified (Utf8Layer.At instructions base) xs s) :
    Fetches xs s := by
  induction xs generalizing s with
  | nil => trivial
  | cons i xs ih =>
    obtain ⟨j,hpc,hi⟩ := h.1
    have hm : (Arm64.exec i s).mem = s.mem := hi ▸ Utf8Layer.readOnly_mem _ (image_readOnly j) s
    refine ⟨?_,ih _ (hm ▸ hp) h.2⟩
    rw [hpc,point,placed_decode _ _ hp j.val j.isLt]
    exact congrArg some hi

theorem prefix_property (P : Arm64.Instr → Arm64.State → Prop)
    (xs : List Arm64.Instr) (s : Arm64.State) (hf : Fetches xs s)
    (hp : Utf8Layer.Certified P xs s) (k : Nat) (hk : k < xs.length)
    (t : Arm64.State) (ht : Arm64.run k s = some t) :
    ∃ i, Arm64.decode (t.mem.readLE t.pc 4) = some i ∧ P i t := by
  induction xs generalizing s k with
  | nil => simp at hk
  | cons i xs ih =>
    cases k with
    | zero =>
      have he : s = t := Option.some.inj ht
      exact ⟨i,he ▸ hf.1,he ▸ hp.1⟩
    | succ k =>
      have hn : Arm64.run k (Arm64.exec i s) = some t := by
        simpa [Arm64.run,Arm64.step,hf.1] using ht
      exact ih _ hf.2 hp.2 k (by simpa using hk) hn

theorem prefix_keeps (base : Addr) (xs : List Arm64.Instr) (s : Arm64.State)
    (hf : Fetches xs s) (hp : Utf8Layer.Certified (Utf8Layer.At instructions base) xs s)
    (k : Nat) (hk : k ≤ xs.length) (t : Arm64.State) (ht : Arm64.run k s = some t) :
    Utf8Layer.ABIFrame s t ∧ t.mem = s.mem := by
  induction xs generalizing s k with
  | nil =>
    have h0 : k = 0 := by simpa using hk
    subst k
    have he : s = t := Option.some.inj ht
    subst t
    exact ⟨⟨rfl,by intros; rfl,by intros; rfl⟩,rfl⟩
  | cons i xs ih =>
    cases k with
    | zero =>
      have he : s = t := Option.some.inj ht
      subst t
      exact ⟨⟨rfl,by intros; rfl,by intros; rfl⟩,rfl⟩
    | succ k =>
      have hn : Arm64.run k (Arm64.exec i s) = some t := by
        simpa [Arm64.run,Arm64.step,hf.1] using ht
      obtain ⟨j,_,hi⟩ := hp.1
      have hs := List.all_eq_true.mp image_static.1 _ (List.getElem_mem j.isLt)
      change Utf8Layer.ABISafe instructions[j] = true at hs
      rw [hi] at hs
      obtain ⟨ha,hm⟩ := ih _ hf.2 hp.2 k (by simpa using hk) hn
      exact ⟨Utf8Layer.abiFrame_trans _ _ _ (Utf8Layer.abiSafe_keeps i hs s) ha,
        hm.trans (Utf8Layer.readOnly_mem i (Utf8Layer.abiSafe_readOnly i hs) s)⟩

theorem at_location (base : Addr) (i : Arm64.Instr) (s : Arm64.State)
    (ha : base.toNat % 4 = 0) (hn : (imageRegion base).NoWrap)
    (hp : Utf8Layer.At instructions base i s) :
    s.pc.toNat % 4 = 0 ∧ (codeRegion base).Contains s.pc ∧
      ∀ k, k < 4 → (imageRegion base).Contains (s.pc+BitVec.ofNat 64 k) := by
  obtain ⟨j,hpc,_⟩ := hp
  have hj : j.val < 196 := by have := sizes; have := j.isLt; omega
  have hb : base.toNat+976 < 2^64 := hn
  have hx := Lower.add_toNat base (4*j.val) (by omega)
  rw [hpc]
  refine ⟨?_,?_,?_⟩
  · unfold point
    rw [hx]
    omega
  · change base.toNat ≤ (point base j.val).toNat ∧ (point base j.val).toNat < base.toNat+784
    simp only [point,hx]
    omega
  · intro k hk
    simp only [point,BitVec.add_assoc,←BitVec.ofNat_add]
    exact image_byte base hn _ (by omega)

def LegalRun (base ret : Addr) (s : Arm64.State) (n : Nat) : Prop :=
  ∀ k, k ≤ n → ∀ t, Arm64.run k s = some t →
    (k < n → t.pc.toNat % 4 = 0 ∧ (codeRegion base).Contains t.pc ∧ t.pc ≠ ret) ∧
    (k = n → t.pc = ret ∧ t.pc.toNat % 4 = 0) ∧ t.sp = s.sp

/-- [inferred] Source loads satisfy the caller's readable predicate; literals use the image. -/
def MemorySafeRun (readable : Addr → Prop) (a : Args) (base : Addr) (s : Arm64.State) (n : Nat) : Prop :=
  ∀ k, k < n → ∀ t i, Arm64.run k s = some t →
    Arm64.decode (t.mem.readLE t.pc 4) = some i →
    (∀ b, b < 4 → (imageRegion base).Contains (t.pc+BitVec.ofNat 64 b)) ∧
      Utf8Layer.AccessSafe (sourceRegion a) (imageRegion base) i t ∧
      (∀ e ∈ accesses i t, ∀ b, b < e.bytes →
        match i with
        | .literal .. => True
        | _ => readable (e.addr+BitVec.ofNat 64 b))

theorem path_safety (readable : Addr → Prop) (a : Args)
    (hdata : Showcase.Utf8Program.Contract readable a) (base ret : Addr) (s : Arm64.State)
    (xs : List Arm64.Instr) (hp : Placed s.mem base)
    (ha : base.toNat % 4 = 0) (hr : ret.toNat % 4 = 0)
    (hn : (imageRegion base).NoWrap) (hout : ¬(imageRegion base).Contains ret)
    (hg : Utf8Layer.Certified (Good a base) xs s) (he : (execList xs s).pc = ret) :
    LegalRun base ret s xs.length ∧ MemorySafeRun readable a base s xs.length := by
  have hat := Utf8Layer.certified_mono _ _ xs s hg (by intros i t h; exact h.1)
  have hf := path_fetches base xs s hp hat
  refine ⟨?_,?_⟩
  · intro k hk t ht
    refine ⟨?_,?_,(prefix_keeps base xs s hf hat k hk t ht).1.1⟩
    · intro hlt
      obtain ⟨i,_,hi⟩ := prefix_property _ xs s hf hat k hlt t ht
      obtain ⟨halign,hcode,_⟩ := at_location base i t ha hn hi
      refine ⟨halign,hcode,?_⟩
      intro hret
      apply hout
      rw [←hret]
      change base.toNat ≤ t.pc.toNat ∧ t.pc.toNat < base.toNat+976
      have hc : base.toNat ≤ t.pc.toNat ∧ t.pc.toNat < base.toNat+784 := hcode
      omega
    · intro hlast
      subst k
      have ht' : t = execList xs s := Option.some.inj (ht.symm.trans (run_of_fetches xs s hf))
      exact ⟨ht' ▸ he,by rw [ht',he]; exact hr⟩
  · intro k hk t i ht hd
    obtain ⟨i',hi,hgood⟩ := prefix_property _ xs s hf hg k hk t ht
    have hsame : i' = i := Option.some.inj (hi.symm.trans hd)
    subst i'
    refine ⟨(at_location base i t ha hn hgood.1).2.2,hgood.2,?_⟩
    intro e he b hb
    have hs := (hgood.2 e he).2 b hb
    cases i <;> first | trivial | exact source_contains_readable readable a hdata _ hs

#print axioms path_safety
end Validator.Lower.Utf8Lower
