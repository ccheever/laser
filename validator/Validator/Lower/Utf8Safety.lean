import Validator.Lower.Utf8Source
import Validator.Lower.Utf8LayerABI

/-!
[inferred] Literal accesses are distinguished from source loads. All 64 bytes
loaded at a cursor are authorized even for the final partial block; padding is
readable but its value is unrestricted.
-- @ref LLP 0002.003#113-s1-the-crux — every addressed byte is in its contract region.
-/
namespace Validator.Lower.Utf8Lower
open Showcase Showcase.Utf8Program
open Utf8Layer
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def Good (a : Args) (base : Addr) (i : Arm64.Instr) (s : Arm64.State) : Prop :=
  Utf8Layer.At instructions base i s ∧ Utf8Layer.AccessSafe (sourceRegion a) (imageRegion base) i s

def NoBuffer : Arm64.Instr → Bool
  | .memory .. | .pair .. => false
  | _ => true

def LiteralFits (pc : Nat) : Arm64.Instr → Bool
  | .literal true _ off => decide (4*pc + off.toNat + 16 ≤ 976)
  | .literal false .. => false
  | _ => true

theorem image_static : instructions.all Utf8Layer.ABISafe = true ∧
    (instructions.zipIdx.all fun (i,j) => LiteralFits j i) = true := by decide

theorem image_readOnly (j : Fin instructions.length) : Utf8Layer.ReadOnly instructions[j] = true :=
  Utf8Layer.abiSafe_readOnly _ (List.all_eq_true.mp image_static.1 _ (List.getElem_mem _))

theorem image_byte (base : Addr) (hn : (imageRegion base).NoWrap) (j : Nat) (hj : j < 976) :
    (imageRegion base).Contains (base+BitVec.ofNat 64 j) := by
  have h := Lower.add_toNat base j (by change base.toNat+976 < 2^64 at hn; omega)
  simp only [Region.Contains, imageRegion, sizes.1, Nat.reduceMul, h]
  omega

theorem source_byte (a : Args) (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (j k : Nat) (hj : j ≤ a.n/64) (hk : k < 64) :
    (sourceRegion a).Contains (cursor a j + BitVec.ofNat 64 k) := by
  have hb := Nat.mod_add_div a.n 64
  have he : (cursor a j + BitVec.ofNat 64 k).toNat = a.src.toNat + (64*j+k) := by
    unfold cursor
    rw [BitVec.add_assoc, ← BitVec.ofNat_add]
    apply Lower.add_toNat
    omega
  simp only [Region.Contains, sourceRegion, he]
  omega

theorem image_only_safe (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (i : Arm64.Instr) (s : Arm64.State) (ha : Utf8Layer.At instructions base i s)
    (hb : NoBuffer i = true) : Utf8Layer.AccessSafe (sourceRegion a) (imageRegion base) i s := by
  obtain ⟨j,hpc,hi⟩ := ha
  have hf : LiteralFits j.val i = true := by
    have hh := List.all_eq_true.mp image_static.2 (instructions[j],j.val)
      (List.mk_mem_zipIdx_iff_getElem?.mpr (List.getElem?_eq_getElem j.isLt))
    simpa only [hi] using hh
  cases i with
  | literal vec d off =>
    cases vec <;> simp_all only [LiteralFits, Bool.false_eq_true, decide_eq_true_eq]
    intro e he
    simp only [accesses,List.mem_singleton] at he
    subst e
    refine ⟨rfl,?_⟩
    intro k hk
    change k < 16 at hk
    change (imageRegion base).Contains (s.pc+off+BitVec.ofNat 64 k)
    have hoff : off = BitVec.ofNat 64 off.toNat := by simp
    rw [hpc, point, hoff, BitVec.add_assoc, ← BitVec.ofNat_add,
      BitVec.add_assoc, ← BitVec.ofNat_add]
    exact image_byte base hn _ (by omega)
  | _ =>
    apply Utf8Layer.noAccess_safe
    all_goals simp_all [NoBuffer,Utf8Layer.NoAccess]

theorem image_only_path (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (xs : List Arm64.Instr) (s : Arm64.State)
    (hp : Utf8Layer.Certified (Utf8Layer.At instructions base) xs s)
    (hb : xs.all NoBuffer = true) : Utf8Layer.Certified (Good a base) xs s := by
  induction xs generalizing s with
  | nil => trivial
  | cons i xs ih =>
    have hh : NoBuffer i = true ∧ xs.all NoBuffer = true := by simpa using hb
    exact ⟨⟨hp.1,image_only_safe a base hn i s hp.1 hh.1⟩,ih _ hp.2 hh.2⟩

def qloads : List Arm64.Instr :=
  [.memory true .q 0 0 (.offset 0), .memory true .q 1 0 (.offset 16),
   .memory true .q 2 0 (.offset 32), .memory true .q 3 0 (.offset 48)]

theorem qloads_safe (a : Args) (base : Addr) (hn : a.src.toNat+a.n+64 ≤ 2^64)
    (s : Arm64.State) (j : Nat) (hj : j ≤ a.n/64) (hs : s.x 0 = cursor a j) :
    Utf8Layer.Certified (Utf8Layer.AccessSafe (sourceRegion a) (imageRegion base)) qloads s := by
  have hh (off k : Nat) (ho : off+k < 64) :
      (sourceRegion a).Contains (s.x 0 + BitVec.ofNat 64 off + BitVec.ofNat 64 k) := by
    rw [hs,BitVec.add_assoc,← BitVec.ofNat_add]
    exact source_byte a hn j (off+k) hj ho
  simp [qloads, Utf8Layer.Certified, Utf8Layer.AccessSafe, accesses, List.mem_singleton,
    forall_eq, Arm64.address, Arm64.State.readX, BitVec.toNat_ofNat, Nat.reduceMod,
    Nat.reduceLT, ↓reduceDIte, Arm64.Size.bytes, true_and, and_true,
    Lower.exec_memory, Arm64.execMemory, Arm64.writeback, Arm64.State.writeV]
  all_goals repeat' constructor
  all_goals intro k hk
  all_goals first
    | (simpa using hh 0 k (by omega))
    | exact hh 16 k (by omega)
    | exact hh 32 k (by omega)
    | exact hh 48 k (by omega)

theorem buffer_block_safe (a : Args) (base : Addr) (hn : (imageRegion base).NoWrap)
    (hdata : a.src.toNat+a.n+64 ≤ 2^64) (pc rest : Nat)
    (hload : codeAt pc (4+rest) = qloads ++ codeAt (pc+4) rest)
    (hb : (codeAt (pc+4) rest).all NoBuffer = true)
    (s : Arm64.State) (j : Nat) (hj : j ≤ a.n/64) (hsrc : s.x 0 = cursor a j)
    (hp : Utf8Layer.Certified (Utf8Layer.At instructions base) (codeAt pc (4+rest)) s) :
    Utf8Layer.Certified (Good a base) (codeAt pc (4+rest)) s := by
  rw [hload,Utf8Layer.certified_append] at hp ⊢
  refine ⟨?_,image_only_path a base hn _ _ hp.2 hb⟩
  exact (Utf8Layer.certified_and _ _ _ _).mpr ⟨hp.1,qloads_safe a base hdata s j hj hsrc⟩

theorem block_locations (base : Addr) (pc count : Nat) (h : pc+count ≤ 196)
    (hs : (codeAt pc count).all Utf8Layer.Straight = true)
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    Utf8Layer.Certified (Utf8Layer.At instructions base) (codeAt pc count) s :=
  Utf8Layer.segment_path instructions base pc _ (codeAt_segment pc count (by have := sizes; omega)) hs s hpc

theorem pair_locations (base : Addr) (pc : Nat) (i k : Arm64.Instr)
    (hl : Utf8Layer.Segment instructions pc [i,k]) (hs : Utf8Layer.Straight i = true)
    (s : Arm64.State) (hpc : s.pc = point base pc) :
    Utf8Layer.Certified (Utf8Layer.At instructions base) [i,k] s := by
  obtain ⟨a,ha,hia⟩ := hl ⟨0,by simp⟩
  obtain ⟨b,hb,hib⟩ := hl ⟨1,by simp⟩
  refine ⟨⟨a,by simpa [ha] using hpc,hia⟩,⟨b,?_,hib⟩,trivial⟩
  rw [Utf8Layer.straight_pc i hs,hpc]
  simpa [hb] using Utf8Layer.point_add base pc 1

#print axioms qloads_safe
#print axioms image_only_safe
end Validator.Lower.Utf8Lower
