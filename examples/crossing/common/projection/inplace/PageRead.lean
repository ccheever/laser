-- @ref LLP 0049.017.014#chunk-contracts
import InPlacePolicy
import SplitRead

namespace InPlace
open ReaderISA ReaderISA.Sample O2.ISA LaserP.Settlement Arm.Forward
set_option maxHeartbeats 1800000

variable {t : Arm.S} {m : Mem} {x y n : Nat} {c : Split.Caller} {a : IndexRead.Code}

theorem slice (h : Region t m x n) (size : I) (fit : 4*size.toNat = 32*n) :
    Split.Slice m (uv x) size (Staging.bytes (StageISA.octets m) (uv x) (32*n)) := by
  have room := h.room
  have start : (uv x).toNat = x := by rw [uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]
  have len : (Staging.bytes (StageISA.octets m) (uv x) (32*n)).size = 32*n := by
    simp [Staging.bytes,ByteArray.size]
  refine ⟨len.trans fit.symm,by rw [start,len]; exact room,?_,?_⟩
  · intro i _
    simp only [Staging.bytes,ByteArray.getElem_eq_getElem_data,Array.getElem_ofFn]
    rfl
  intro i ok
  rw [len] at ok
  rw [start]
  exact h.read i ok

-- Both regions stay readable in the post-state. The host must supply
-- separation even on rejection. Nothing here grants the host a write.
theorem preserve {s : K} {q final : CPU} {v : U} (out : Split.Exit c a s v q final)
    (h : Region t s.mem x n) (away : ∀ i, i < 32*n → ¬Within (s.x 7) 8 (uv (x+i))) :
    Region t final.mem x n := by
  obtain ⟨w,rfl,_,_,_,_,_,fixed,_,ext⟩ := out
  change Region t w.mem x n
  refine ⟨h.room,?_,fun i ok => (fixed.read _ _).trans (h.read i ok)⟩
  intro i ok
  rw [StageISA.octets,read8Same _ (ext _ (away i ok))]
  exact h.data i ok

-- The host supplies the correspondence between physical memory and
-- the reference worker. The callee's region selection is derived.
theorem access {s : K} (f : Split.Front c a) (proof : Checked a) (sites : Split.Mapped c a s.mem)
    (first : Region t s.mem x n) (second : Region t s.mem y n)
    (base : s.x 0 = uv x) (other : s.x 2 = uv y)
    (l : 4*(s.w 1).toNat = 32*n) (r : 4*(s.w 3).toNat = 32*n)
    (wr : s.mem.canWrite (s.x 7) 8) :
    let src := arrays t x y n
    Split.Runs c a s (Split.logical s src.incoming src.across) := by
  rw [← observed first second]
  apply Split.fetch f proof sites wr
  · rw [base]
    exact slice first _ l
  rw [other]
  exact slice second _ r

def snapshot (t : Arm.S) :=
  Owned.proposed initial (Receipt.reply OneRow.prev OneRow.keys (proposal t (arrays t 24576 28672 1)))

def Retained (snap : Snapshot) (replacement : Snapshot) :=
  let table := after snap replacement
  Pins.Valid table ∧ Accepted OneRow.keys snap ∧ table.heap.data 0 = some snap ∧ table.heap.freed 0 = 0 ∧
    Owners.current table.heap = none ∧ seed+1 ∈ table.names 0 ∧ (∀ i, seed ∉ table.names i)

theorem held (ok : Published t m) (replacement : Snapshot) :
    Retained (snapshot t) replacement := by
  let calls := one OneRow.prev (proposal t (arrays t 24576 28672 1))
  have init : (Owned.execute OneRow.keys calls).storage = issued (snapshot t) :=
    firstPublication OneRow.keys _ _ ok.2.2
  have root : (Owned.execute OneRow.keys calls).storage.root = some 0 := by rw [init]; rfl
  have now : (Owned.visible (Owned.execute OneRow.keys calls)).current = snapshot t := by
    rw [Owned.visible,init]; rfl
  obtain ⟨_,path,_,id,gone,closed⟩ := Across.schedule root (by decide : seed-1+2 < 2^64) replacement
  have valid := Pins.safe path (Pins.validStart root (by decide : seed-1+1 < 2^64))
  have proof := acquire Images.scaled root (by decide : seed-1+1 < 2^64) path id (fun _ => 0)
  dsimp only at proof
  rw [now,init] at proof
  rw [init] at gone closed valid
  exact ⟨valid,proof.1,proof.2.1,proof.2.2.1,closed,live _ _,gone⟩

#print axioms held
#print axioms access
#print axioms preserve
end InPlace
