-- @ref LLP 0049.017.014#chunk-contracts
import HandoffSend

-- Grant only the two returned ranges and a private reply. The worker
-- model has whole cells. Project both regions into bytes at the same
-- addresses while preserving executable K text above the data.
namespace Handoff
open Arm O2.ISA ReaderISA ReaderISA.Sample InPlace
set_option maxHeartbeats 2000000
set_option maxRecDepth 10000

def rows (n : Nat) : Layout := ⟨Trial.inc,Trial.inc+n*32,n,uv 40000⟩

def viewAt (t : S) (n : Nat) : Mem :=
  ⟨fun p =>
    let k := p.toNat
    if 2^32 ≤ k then InPlace.static.cells p
    else if 40000 ≤ k ∧ k < 40008 then some (some (.rw,()),255)
    else if Trial.inc ≤ k ∧ k < Trial.inc+64*n then
      let b := if k < Trial.inc+n*32 then Trial.inc else Trial.inc+n*32
      some (some (.ro,()),(Graph.byteOf t b (k-b)).toBitVec)
    else none⟩

variable {t : S} {n : Nat}

theorem validRowCount {p pcs} (h : Trial.preflight p = some pcs) :
    0 < pcs.length ∧ pcs.length ≤ 2^23 := by
  unfold Trial.preflight at h
  cases eq : Decode.parse p p.code.size 0 with
  | none => simp [eq] at h
  | some xs =>
    simp only [eq,Option.bind_eq_bind,Option.bind_some] at h
    split at h
    case isFalse => contradiction
    rename_i test
    simp only [Bool.and_eq_true,decide_eq_true_eq,Trial.room] at test
    have same : xs = pcs := Option.some.inj h
    subst xs
    exact ⟨List.length_pos_iff.mpr test.1.1.1.1,test.1.1.2.1.1.2⟩

theorem cell (t : S) (size : n ≤ 2^23) (base : Nat)
    (which : base = Trial.inc ∨ base = Trial.inc+n*32)
    (i : Nat) (h : i < 32*n) :
    (viewAt t n).cells (uv (base+i)) = some (some (.ro,()),(Graph.byteOf t base i).toBitVec) := by
  unfold Trial.inc at which
  simp only [viewAt,uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (show base+i < 2^64 by omega),
    Trial.inc]
  rw [ite_eq_right (by omega),ite_eq_right (by omega),ite_eq_left (by omega)]
  rcases which with rfl|rfl
  · rw [ite_eq_left (by omega),Nat.add_sub_cancel_left]
  rw [ite_eq_right (by omega),Nat.add_sub_cancel_left]

theorem region (t : S) (size : n ≤ 2^23) (base : Nat)
    (which : base = Trial.inc ∨ base = Trial.inc+n*32) :
    Region t (viewAt t n) base n := by
  refine ⟨by unfold Trial.inc at which; omega,?_,?_⟩
  · intro i h
    rw [StageISA.octets,AsmCore.Mem.read8,cell t size base which i h]
  intro i h
  rw [AsmCore.Mem.canRead,Stable.allMeta,Bool.and_true]
  apply permitted
  intro j small
  rw [AsmCore.Mem.perm,uv,uv,←BitVec.ofNat_add,Nat.add_assoc]
  rw [show BitVec.ofNat 64 (base+(i+j)) = uv (base+(i+j)) from rfl,
      cell t size base which _ (by omega)]
  rfl

theorem ready (t : S) (size : n ≤ 2^23) : Ready (rows n) t (viewAt t n) := by
  refine ⟨region t size _ (.inl rfl),region t size _ (.inr rfl),by simp [rows]; omega,
    .inl (by simp only [rows]; omega),?_,by rfl,by rfl⟩
  intro b loc i small h
  obtain ⟨j,bound,bad⟩ := h
  simp only [rows,Trial.inc] at loc small bad
  have eq := congrArg BitVec.toNat bad
  rw [shifted (by omega),uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at eq
  omega

theorem above {w : List I} {pc : Nat} (h : Fetch w pc)
    (lo : 2^32 ≤ pc) (hi : pc + 4*w.length < 2^64) :
    Loaded w (viewAt t n) (uv pc) := by
  intro i small
  obtain ⟨aligned,can,get⟩ := h ⟨i,small⟩
  let a := loc (uv pc) i
  have eq (j : Nat) (bound : j < 4) :
      (viewAt t n).cells (a+uv j) = InPlace.static.cells (a+uv j) := by
    have next : uv (i*4)+uv j = uv (i*4+j) := (BitVec.ofNat_add _ _).symm
    have large : 2^32 ≤ (a+uv j).toNat := by
      rw [show a = uv pc + uv (i*4) from rfl,BitVec.add_assoc,next,shifted (by omega)]
      omega
    exact ite_eq_left large
  refine ⟨aligned,?_,?_⟩
  · apply permitted
    intro j hj
    rw [AsmCore.Mem.perm,eq j hj]
    exact atPerm (test := (·.x)) (a:=a) (n:=4) can _ ⟨j,hj,rfl⟩
  have rd (j : Nat) (h : j < 4) :
      (viewAt t n).read8 (a+uv j) = InPlace.static.read8 (a+uv j) := read8Same _ (eq j h)
  change (viewAt t n).read32 a = _
  rw [AsmCore.Mem.read32,rd 0 (by decide),rd 1 (by decide),rd 2 (by decide),rd 3 (by decide)]
  exact get

def LoadedChain (m : Mem) :=
  Loaded Split.relay.code m (uv Split.relay.base) ∧
    Split.Mapped Split.forked IndexRead.unfolded m

theorem loaded : LoadedChain (viewAt t n) :=
  ⟨above Relay.site (by decide) (by decide),
    above alternatives.2.1 (by decide) (by decide),
    above alternatives.2.2 (by decide) (by decide)⟩

#print axioms validRowCount
#print axioms ready
#print axioms loaded
end Handoff
