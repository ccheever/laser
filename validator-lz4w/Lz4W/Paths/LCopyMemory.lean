import Lz4W.Paths.LArithmetic

/-! [inferred] The physical copied prefix may exceed the logical literal run.
Only its logical prefix is retained when rebuilding the shared invariant.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — discard wild suffixes.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure LiteralMemory (c : Context) (a : Abstract.State) (m : Mem) (copied : Nat) : Prop where
  history : bytes m c.args.dst a.out.size = a.out
  copied : ∀ i, i < copied → m (ptr c.args.dst (a.out.size+i)) =
    c.entry.mem (ptr c.args.src (a.pos+i))

theorem literalMemory_zero (c : Context) (a : Abstract.State) (s : State)
    (hh : bytes s.mem c.args.dst a.out.size = a.out) : LiteralMemory c a s.mem 0 :=
  ⟨hh, by intro i hi; omega⟩

theorem literalMemory_transfer (c : Context) (a : Abstract.State) (size : Size) (s : State)
    (copied : Nat) (hm : LiteralMemory c a s.mem copied)
    (hf : MemoryFrame c.args c.entry s)
    (hx0 : s.x 0 = ptr c.args.src (a.pos+copied))
    (hx2 : s.x 2 = ptr c.args.dst (a.out.size+copied))
    (hin : a.pos + copied + size.bytes ≤ c.args.n)
    (hout : a.out.size + copied + size.bytes ≤ c.args.cap) :
    LiteralMemory c a (literalTransfer size s).mem (copied+size.bytes) := by
  have hprefix := literalTransfer_prefix c size s (a.out.size+copied) hx2 hout
  refine ⟨?_, ?_⟩
  · calc
      bytes (literalTransfer size s).mem c.args.dst a.out.size =
          bytes s.mem c.args.dst a.out.size := by
        apply bytes_congr
        intro i hi
        exact hprefix i (by omega)
      _ = a.out := hm.history
  · intro i hi
    by_cases old : i < copied
    · rw [hprefix (a.out.size+i) (by omega)]
      exact hm.copied i old
    · have hi' : i-copied < size.bytes := by omega
      have hd : ptr c.args.dst (a.out.size+i) = ptr (s.x 2) (i-copied) := by
        rw [hx2, ptr_ptr]; congr 1; omega
      rw [hd, literalTransfer_byte size s (i-copied) hi', hx0, ptr_ptr]
      have he : a.pos+copied+(i-copied) = a.pos+i := by omega
      rw [he]
      exact hf _ (c.contract.dataDisjoint _
        (contains_ptr _ _ _ c.contract.srcNoWrap (by omega)))

theorem literalMemory_finish (c : Context) (a : Abstract.State) (m : Mem) (copied len : Nat)
    (hm : LiteralMemory c a m copied) (hle : len ≤ copied)
    (hin : a.pos + len ≤ c.args.n) :
    bytes m c.args.dst (a.out.size+len) = a.out ++ c.input.extract a.pos (a.pos+len) := by
  have hsize : c.input.size = c.args.n := by simp [Context.input]
  have hs : (c.input.extract a.pos (a.pos+len)).size = len := by
    simp only [ByteArray.size_extract, hsize, Nat.min_eq_left hin]
    omega
  apply ByteArray.ext_getElem
  · simp [hs]
  · intro i hi hj
    have hi' : i < a.out.size+len := by simpa using hi
    rw [bytes_get _ _ _ i hi']
    by_cases old : i < a.out.size
    · rw [ByteArray.getElem_append_left old]
      simpa only [hm.history] using (bytes_get m c.args.dst a.out.size i old).symm
    · rw [ByteArray.getElem_append_right (by omega)]
      rw [ByteArray.getElem_extract]
      have hb := hm.copied (i-a.out.size) (by omega)
      rw [show a.out.size+(i-a.out.size) = i by omega] at hb
      rw [hb]
      exact (bytes_get c.entry.mem c.args.src c.args.n (a.pos+(i-a.out.size)) (by omega)).symm

def LiteralStable (s t : State) : Prop :=
  ∀ r : Fin 31, r.val ∈ [1,3,4,5,6,10,11,16,17] → t.x r = s.x r

theorem literalStable_refl (s : State) : LiteralStable s s := by intro r hr; rfl

theorem literalStable_trans {s t u : State} (h : LiteralStable s t)
    (g : LiteralStable t u) : LiteralStable s u := by
  intro r hr
  exact (g r hr).trans (h r hr)

theorem literalTransfer_stable (size : Size) (s : State) :
    LiteralStable s (literalTransfer size s) := by
  intro r hr
  apply literalTransfer_other
  all_goals simp only [List.mem_cons, List.not_mem_nil, or_false] at hr; omega

end Lz4W.Paths.L
