import Validator.Showcase.LexerCore.Rules.ReadExec

/-!
[inferred] Adapted from C1's in-progress rules (read 2026-10-25), for later deduplication.
[inferred] Byte-region fetch rules, shared by source and constant-pool reads.
The caller proves descriptor identity, no wrap, and initialized bytes once.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact byte regions and initialization.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic

def byteFetch (name : Name) (base : Addr) (length : Nat) (mem : Mem) : Fetch :=
  fun buf i field =>
    if buf = name ∧ field = "value" ∧ i < length then .ok (.bits .w8 (mem (base + BitVec.ofNat 64 i)))
    else .error "symbolic byte fetch outside region"

theorem read_byte (m : Mem) (addr : Addr) :
    (Ty.int .w8 .unsigned).read m addr = .bits .w8 (m addr) := by
  change Value.bits .w8 ((0#0) ++ m addr) = Value.bits .w8 (m addr)
  exact congrArg (Value.bits .w8) (BitVec.zero_width_append (0#0) (m addr))

theorem byteFetch_sound (p : Program) (a : EntryInput) (f : Frame) (m : Mem)
    (init : Addr → Bool) (name : Name) (r : Region)
    (buffer : f.buffer name = .ok ⟨name,r.name,r.role,r.base,r.bytes,"u8",false⟩)
    (layout : p.layout "u8" = .ok sourceLayout)
    (region : r ∈ entryRegions p a) (nowrap : r.NoWrap)
    (initialized : ∀ i, i < r.bytes → init (r.base + BitVec.ofNat 64 i) = true) :
    FetchSound p a f m init (byteFetch name r.base r.bytes m) := by
  intro s buf idx field i v check hm hi heval hfetch
  unfold byteFetch at hfetch
  split at hfetch
  next h =>
    rcases h with ⟨hbuf,hfield,hindex⟩
    subst buf
    subst field
    cases hfetch
    have hib : i < 2^64 := by unfold Region.NoWrap at nowrap; omega
    have hab : r.base.toNat+i < 2^64 := by unfold Region.NoWrap at nowrap; omega
    have hab1 : r.base.toNat+i+1 ≤ 2^64 := by omega
    let addr := BitVec.ofNat 64 (r.base.toNat+i)
    have ha : addr.toNat = r.base.toNat+i := by
      exact Nat.mod_eq_of_lt hab
    have ha' : addr = r.base + BitVec.ofNat 64 i := by
      simp only [addr,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    obtain ⟨vi,hvi,hni⟩ := bind_ok.mp heval
    have hinit : init (BitVec.ofNat 64 (r.base.toNat+i)) = true := by
      change init addr = true
      rw [ha']; exact initialized i hindex
    have hnwrap : r.base.toNat+r.bytes ≤ 2^64 := nowrap
    have haddr : accessAddress p f s name idx "value" false =
        .ok (⟨name,r.name,r.role,r.base,r.bytes,"u8",false⟩,
          ⟨"value",0,Ty.int .w8 .unsigned⟩,addr,true) := by
      simp only [accessAddress,buffer,layout,Bind.bind,Except.bind,
        show sourceLayout.valid = true from rfl]
      simp [sourceLayout,Ty.bytes,Width.bits,hvi,hni,Bind.bind,Except.bind,
        Pure.pure,Except.pure,Option.toExcept,hindex,hnwrap,hab1,initializedRange,hi,hinit,addr] <;> omega
    refine ⟨_,_,addr,haddr,?_,?_⟩
    · simpa only [read_byte,hm,ha']
    · refine ⟨r,region,rfl,rfl,nowrap,?_,?_,?_⟩
      · change r.base.toNat ≤ addr.toNat
        omega
      · change addr.toNat+1 ≤ r.base.toNat+r.bytes
        omega
      · intro j hj
        have hj0 : j = 0 := by change j < 1 at hj; omega
        subst j
        change s.initialized (addr+0) = true
        rw [show addr+0 = addr from BitVec.add_zero addr,hi,ha']; exact initialized i hindex
  next h => contradiction

#print axioms byteFetch_sound
end Validator.Showcase.FragmentV1.Hoare.CoreRules.Symbolic
