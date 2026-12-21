-- @ref LLP 0049.017.014#chunk-contracts
import SplitTail

namespace Split
open ReaderISA O2.ISA
set_option maxHeartbeats 1800000

-- Lengths are independent. Never add two u32 lengths in a register.
structure Slice (m : Mem) (p : U) (n : I) (data : ByteArray) : Prop where
  len : data.size = 4*n.toNat
  room : p.toNat+data.size < 2^64
  stored : Staging.holds (bytes m) p data
  readable : ∀ k, k+4 ≤ data.size → m.canRead (uv (p.toNat+k)) 4

def select (s : K) (a b : ByteArray) := if left s then a else b
def localIndex (s : K) :=
  if left s then (s.w 6).toNat else (s.w 6).toNat - (s.w 1).toNat

def answer (s : K) (a b : ByteArray) : U :=
  let data := select s a b
  let k := 4 * localIndex s
  if s.x 4 ≠ 0 ∧ s.x 4 = s.x 5 ∧ k+4 ≤ data.size then AccessAt.payload data k else miss


-- Independent client meaning. Index one logical list of words. There
-- is no test on the calling convention's split point in this definition.
def cells (b : ByteArray) : List U :=
  List.ofFn fun i : Fin (b.size/4) => AccessAt.payload b (4*i.val)

def logical (s : K) (a b : ByteArray) :=
  if s.x 4 ≠ 0 ∧ s.x 4 = s.x 5 then
    ((cells a ++ cells b)[(s.w 6).toNat]?).getD miss
  else miss

theorem lookup (d : ByteArray) (i : Nat) :
    ((cells d)[i]?).getD miss =
      if 4*i+4 ≤ d.size then AccessAt.payload d (4*i) else miss := by
  rw [cells,List.getElem?_ofFn]
  split
  · rw [ite_eq_left (by omega)]; rfl
  rw [ite_eq_right (by omega)]; rfl

theorem meaning (s : K) (a b : ByteArray) (l : a.size = 4*(s.w 1).toNat) :
    answer s a b = logical s a b := by
  have n : (cells a).length = (s.w 1).toNat := by rw [cells,List.length_ofFn,l]; omega
  have atWord : (cells a ++ cells b)[(s.w 6).toNat]? =
      (cells (select s a b))[localIndex s]? := by
    rw [select,localIndex]
    split <;> rename_i cmp <;> unfold left at cmp
    · exact List.getElem?_append_left (by omega)
    rw [List.getElem?_append_right (by omega),n]
  rw [logical,atWord,lookup]
  simp only [answer]
  by_cases h : s.x 4 ≠ 0 ∧ s.x 4 = s.x 5
  · simp only [h.2,ne_eq,show ¬s.x 5 = 0 from h.2 ▸ h.1,not_false_eq_true,
      and_self,true_and,ite_true]
  rw [ite_eq_right h,ite_eq_right (fun ok => h ⟨ok.1,ok.2.1⟩)]

#print axioms meaning

variable {s : K} {a : IndexRead.Code} {c : Caller} {u v : ByteArray}

theorem posValue (s : K) : (pos s).toNat = localIndex s := by
  rw [pos,localIndex]
  split
  · rfl
  next h =>
    unfold left at h
    rw [offset,BitVec.toNat_sub]
    have := (s.w 6).isLt
    have := (s.w 1).isLt
    omega

theorem chosen {t : K} (h : Input s t)
    (l : Slice s.mem (s.x 0) (s.w 1) u) (r : Slice s.mem (s.x 2) (s.w 3) v) :
    Slice t.mem (t.x 0) (t.w 1) (select s u v) := by
  rw [h.mem,h.base,h.size,select]
  split
  · exact l
  exact r

theorem readOne {d : ByteArray} (check : Executes (words a) a.scratch)
    (wr : s.mem.canWrite (s.x 5) 8) (slice : Slice s.mem (s.x 0) (s.w 1) d) :
    Installed a s (if s.x 2 ≠ 0 ∧ s.x 2 = s.x 3 ∧ AccessAt.offset (regs s)+4 ≤ d.size
      then AccessAt.payload d (AccessAt.offset (regs s)) else miss) := by
  have off : AccessAt.offset (regs s) = 4*(s.w 4).toNat := by rw [width]; rfl
  have test : pass s ↔ s.x 2 ≠ 0 ∧ s.x 2 = s.x 3 ∧ AccessAt.offset (regs s)+4 ≤ d.size := by
    rw [pass,off,slice.len]
    exact and_congr_right fun _ => and_congr_right fun _ => by omega
  by_cases ok : pass s
  · have inRange := (test.mp ok).2.2
    have eq := location s rfl (by have := slice.room; omega)
    have rd := slice.readable _ inRange
    rw [← eq,uv,BitVec.ofNat_toNat] at rd
    have call := installed (a:=a) check (s:=s) ⟨wr,fun _ => rd⟩
    rw [value,ite_eq_left ok,ReaderISA.read,loadValue _ _ (by have := slice.room; omega),eq,
      AccessAt.value slice.stored inRange] at call
    rwa [ite_eq_left (test.mp ok)]
  have call := installed (a:=a) check (s:=s) ⟨wr,fun yes => (ok yes).elim⟩
  rw [value,ite_eq_right ok] at call
  rwa [ite_eq_right (mt test.mpr ok)]

theorem fetch (front : Front c a) (proof : Checked a) (sites : Mapped c a s.mem)
    (wr : s.mem.canWrite (s.x 7) 8)
    (l : Slice s.mem (s.x 0) (s.w 1) u) (r : Slice s.mem (s.x 2) (s.w 3) v) :
    Runs c a s (logical s u v) := by
  rw [← meaning s u v l.len]
  apply compose front sites
  intro t h
  have atByte : AccessAt.offset (regs t) = 4*localIndex s := by
    change 4 * Staging.count (t.x 4) = _
    rw [← ReaderISA.width,h.index,posValue]
  have wr' : t.mem.canWrite (t.x 5) 8 := by rw [h.mem,h.reply]; exact wr
  have call := readOne proof.arm wr' (chosen h l r)
  rw [atByte,h.live,h.wanted] at call
  exact call

-- Any failing guard works with neither region mapped.
theorem refuse (front : Front c a) (proof : Checked a) (sites : Mapped c a s.mem)
    (wr : s.mem.canWrite (s.x 7) 8) (no : ∀ t, Input s t → ¬pass t) :
    Runs c a s miss := by
  apply compose front sites
  intro t h
  have wr' : t.mem.canWrite (t.x 5) 8 := by rw [h.mem,h.reply]; exact wr
  have call := installed (a:=a) proof.arm (s:=t) ⟨wr',fun yes => (no t h yes).elim⟩
  rw [value,ite_eq_right (no t h)] at call
  exact call

theorem stale (front : Front c a) (proof : Checked a) (sites : Mapped c a s.mem)
    (wr : s.mem.canWrite (s.x 7) 8) (bad : s.x 4 = 0 ∨ s.x 4 ≠ s.x 5) :
    Runs c a s miss := by
  apply refuse front proof sites wr
  intro t h yes
  rw [pass,h.live,h.wanted] at yes
  exact bad.elim yes.1 (fun ne => ne yes.2.1)

#print axioms refuse
#print axioms fetch
#print axioms stale
end Split
