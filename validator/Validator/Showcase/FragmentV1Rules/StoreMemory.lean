import Validator.Showcase.FragmentV1Rules.Stores
import Validator.Lower.FragmentV1.Memory

/-!
[inferred] Typed stores preserve immutable regions and compose byte footprints.
The bounds are mathematical addresses; wrapping is ruled out explicitly.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — writable regions and initialized bytes.
-/
namespace Validator.Showcase.FragmentV1.Hoare
open Validator.Lower
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000

 theorem typed_write_frame (ty : Ty) (v : Value) (m : Mem) (addr x : Addr)
    (typed : ty.accepts v = true)
    (outside : ∀ j, j < ty.bytes → x ≠ addr + BitVec.ofNat 64 j) :
    (v.write m addr) x = m x := by
  cases ty with
  | bool =>
    cases v with
    | bool b =>
      change (m.writeLE addr 1 (if b then 1 else 0)) x = m x
      exact Showcase.writeLE_frame m addr x 1 _ outside
    | bits => contradiction
    | lane128 => contradiction
  | int w sign source =>
    cases v with
    | bool => contradiction
    | lane128 => contradiction
    | bits w' value =>
      have hw : w = w' := by
        cases w <;> cases w' <;> simp_all [Ty.accepts,BEq.beq,instBEqWidth.beq,Width.ctorIdx]
      subst w'
      change (m.writeLE addr (w.bits/8) (value.setWidth (8*(w.bits/8)))) x = m x
      exact Showcase.writeLE_frame m addr x _ _ outside
  | lane128 =>
    cases v with
    | bool => contradiction
    | bits => contradiction
    | lane128 value =>
      change (m.writeLE addr 16 value) x = m x
      exact Showcase.writeLE_frame m addr x 16 value outside

 theorem store_immutable_of_allowed (p : Program) (a : EntryInput) (s : State)
    (b : Buffer) (fld : Field) (addr : Addr) (v : Value) (site : Site)
    (compat : ∀ r ∈ entryRegions p a, ∀ q ∈ entryRegions p a, r ≠ q → r.Compatible q)
    (allowed : AccessAllowed p a s ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩)
    (typed : fld.ty.accepts v = true) : ImmutablePreserved p a s.mem (v.write s.mem addr) := by
  rcases allowed with ⟨r,hr,_,_,nowrap,hlo,hhi,hw,_,_⟩
  change r.base.toNat ≤ addr.toNat at hlo
  change addr.toNat+fld.ty.bytes ≤ r.base.toNat+r.bytes at hhi
  intro q hq hreadonly x hx
  have ne : r ≠ q := by intro he; subst q; simp_all
  have disjoint : r.Disjoint q := by
    rcases compat r hr q hq ne with hd | hp | hp
    · exact hd
    · exact False.elim (by have hf := hp.2.2.2.1; simp_all)
    · exact False.elim (by have hf := hp.2.2.2.2.1; simp_all)
  apply typed_write_frame fld.ty v s.mem addr x typed
  intro j hj he
  have hn : addr.toNat+j < 2^64 := by unfold Region.NoWrap at nowrap; omega
  have hnat := congrArg BitVec.toNat he
  rw [add_toNat _ _ hn] at hnat
  rcases hx with ⟨hxl,hxh⟩
  unfold Region.Disjoint at disjoint
  rcases disjoint with hd | hd <;> omega

def ByteEffect (writes : Addr → Prop) (s t : State) : Prop :=
  (∀ x, ¬ writes x → t.mem x = s.mem x ∧ t.initialized x = s.initialized x) ∧
  (∀ x, s.initialized x = true → t.initialized x = true) ∧
  ∃ delta, t.accesses = delta ++ s.accesses ∧
    ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes → writes (e.addr+BitVec.ofNat 64 j)

theorem ByteEffect.refl (writes : Addr → Prop) (s : State) : ByteEffect writes s s :=
  ⟨fun _ _ => ⟨rfl,rfl⟩,fun _ h => h,[],rfl,by simp⟩

theorem ByteEffect.trans (h : ByteEffect writes s t) (k : ByteEffect writes t u) : ByteEffect writes s u := by
  rcases h with ⟨hout,hinit,ds,hds,hs⟩
  rcases k with ⟨kout,kinit,dt,hdt,ht⟩
  refine ⟨fun x hx => ⟨(kout x hx).1.trans (hout x hx).1,(kout x hx).2.trans (hout x hx).2⟩,
    fun x hx => kinit x (hinit x hx),dt++ds,by simp [hdt,hds,List.append_assoc],?_⟩
  intro e he hw j hj
  rcases List.mem_append.mp he with he | he
  · exact ht e he hw j hj
  · exact hs e he hw j hj

theorem ByteEffect.store (s : State) (b : Buffer) (fld : Field) (addr : Addr) (v : Value) (site : Site)
    (typed : fld.ty.accepts v = true) (nowrap : addr.toNat+fld.ty.bytes ≤ 2^64)
    (covered : ∀ x, addr.toNat ≤ x.toNat → x.toNat < addr.toNat+fld.ty.bytes → writes x) :
    ByteEffect writes s (storedState s b fld addr v site) := by
  refine ⟨?_,?_,[⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩],rfl,?_⟩
  · intro x hx
    have hfalse : ¬ (addr.toNat ≤ x.toNat ∧ x.toNat < addr.toNat+fld.ty.bytes) := by
      rintro ⟨hl,hu⟩; exact hx (covered x hl hu)
    refine ⟨typed_write_frame fld.ty v s.mem addr x typed ?_,?_⟩
    · intro j hj he
      have hn : addr.toNat+j < 2^64 := by omega
      have hnat := congrArg BitVec.toNat he
      rw [add_toNat _ _ hn] at hnat
      exact hfalse ⟨by omega,by omega⟩
    · simp only [storedState,recordAccess,State.markInitialized]
      have hf : (decide (addr.toNat ≤ x.toNat) && decide (x.toNat < addr.toNat+fld.ty.bytes)) = false := by
        apply Bool.eq_false_iff.mpr
        intro he
        exact hfalse ⟨of_decide_eq_true (Bool.and_eq_true_iff.mp he).1,of_decide_eq_true (Bool.and_eq_true_iff.mp he).2⟩
      simp only [hf,Bool.false_or]
  · intro x hx
    simp only [storedState,recordAccess,State.markInitialized,hx,Bool.or_true]
  · intro e he hw j hj
    simp only [List.mem_singleton] at he
    subst e
    change j < fld.ty.bytes at hj
    change writes (addr+BitVec.ofNat 64 j)
    apply covered
    · rw [add_toNat _ _ (by omega)]; omega
    · rw [add_toNat _ _ (by omega)]; omega

#print axioms typed_write_frame
#print axioms store_immutable_of_allowed
#print axioms ByteEffect.store
end Validator.Showcase.FragmentV1.Hoare
