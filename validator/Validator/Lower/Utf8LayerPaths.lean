import Validator.Lower.Utf8LayerLoops
import Validator.Lower.AccessTrace

/-!
[inferred] Image-parametric versions of S1's segment certificates. All addresses
are checked on the evolving machine state, rather than on a static instruction list.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fetch and access certificates.
-/
namespace Validator.Lower.Utf8Layer
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def At (image : List Arm64.Instr) (base : Addr) (i : Arm64.Instr) (s : Arm64.State) : Prop :=
  ∃ j : Fin image.length, s.pc = point base j.val ∧ image[j] = i

def Segment (image : List Arm64.Instr) (pc : Nat) (xs : List Arm64.Instr) : Prop :=
  ∀ j : Fin xs.length, ∃ k : Fin image.length, k.val = pc+j.val ∧ image[k] = xs[j]

instance (image : List Arm64.Instr) (pc : Nat) (xs : List Arm64.Instr) :
    Decidable (Segment image pc xs) := by unfold Segment; infer_instance

theorem segment_tail (image : List Arm64.Instr) (pc : Nat) (i : Arm64.Instr) (xs : List Arm64.Instr)
    (h : Segment image pc (i::xs)) : Segment image (pc+1) xs := by
  intro j
  obtain ⟨k,hk,hi⟩ := h ⟨j.val+1,by simpa using Nat.succ_lt_succ j.isLt⟩
  exact ⟨k,by change k.val = pc+(j.val+1) at hk; omega,hi⟩

theorem segment_path (image : List Arm64.Instr) (base : Addr) (pc : Nat)
    (xs : List Arm64.Instr) (hl : Segment image pc xs) (hs : xs.all Straight = true)
    (s : Arm64.State) (hpc : s.pc = point base pc) : Certified (At image base) xs s := by
  induction xs generalizing pc s with
  | nil => trivial
  | cons i xs ih =>
    have hplain : Straight i = true ∧ xs.all Straight = true := by simpa using hs
    obtain ⟨k,hk,hi⟩ := hl ⟨0,by simp⟩
    refine ⟨⟨k,by simpa [hk] using hpc,hi⟩,
      ih (pc+1) (segment_tail _ _ _ _ hl) hplain.2 _ ?_⟩
    rw [straight_pc i hplain.1, hpc]
    exact point_add base pc 1

theorem singleton_path (image : List Arm64.Instr) (base : Addr) (pc : Nat)
    (i : Arm64.Instr) (hl : Segment image pc [i])
    (s : Arm64.State) (hpc : s.pc = point base pc) : Certified (At image base) [i] s := by
  obtain ⟨k,hk,hi⟩ := hl ⟨0,by simp⟩
  exact ⟨⟨k,by simpa [hk] using hpc,hi⟩,trivial⟩

theorem certified_mono (P Q : Arm64.Instr → Arm64.State → Prop)
    (xs : List Arm64.Instr) (s : Arm64.State) (h : Certified P xs s)
    (pq : ∀ i t, P i t → Q i t) : Certified Q xs s := by
  induction xs generalizing s with
  | nil => trivial
  | cons i xs ih => exact ⟨pq i s h.1,ih _ h.2⟩

theorem certified_and (P Q : Arm64.Instr → Arm64.State → Prop)
    (xs : List Arm64.Instr) (s : Arm64.State) :
    Certified (fun i s => P i s ∧ Q i s) xs s ↔ Certified P xs s ∧ Certified Q xs s := by
  induction xs generalizing s with
  | nil => simp [Certified]
  | cons i xs ih => simp [Certified, ih, and_assoc, and_left_comm, and_comm]

def AccessSafe (source image : Region) (i : Arm64.Instr) (s : Arm64.State) : Prop :=
  ∀ e ∈ accesses i s, e.load = true ∧ ∀ k, k < e.bytes →
    (match i with | .literal .. => image | _ => source).Contains (e.addr+BitVec.ofNat 64 k)

def NoAccess (i : Arm64.Instr) : Bool :=
  match i with | .memory .. | .pair .. | .literal .. => false | _ => true

theorem noAccess_safe (source image : Region) (i : Arm64.Instr) (hi : NoAccess i = true)
    (s : Arm64.State) : AccessSafe source image i s := by
  intro e he
  cases i <;> simp_all [NoAccess, accesses]

theorem noAccess_path (source image : Region) (xs : List Arm64.Instr)
    (h : xs.all NoAccess = true) (s : Arm64.State) : Certified (AccessSafe source image) xs s := by
  induction xs generalizing s with
  | nil => trivial
  | cons i xs ih =>
    have hh : NoAccess i = true ∧ xs.all NoAccess = true := by simpa using h
    exact ⟨noAccess_safe source image i hh.1 s, ih hh.2 _⟩

#print axioms segment_path
end Validator.Lower.Utf8Layer
