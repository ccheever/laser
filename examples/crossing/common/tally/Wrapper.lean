-- @ref LLP 0049.017.014#grouped-updates
import Stack

namespace Wrapper
open Route Lap Rows Slot Stack

def base (r : Regs) := r 31-80
def body (r : Regs) := change (change r 31 (base r)) 29 (base r+64)
def save (m : Memory) (atByte x y : Word) := put64 (put64 m atByte x) (atByte+8) y
def frame (r : Regs) (m : Memory) :=
  let sp := base r
  save (save (save m (sp+32) (r 22) (r 21)) (sp+48) (r 20) (r 19)) (sp+64) (r 29) (r 30)

def prologue (p : Image) (r : Regs) (m : Memory) : Stack.End :=
  let sp := base r
  ⟨body r,.atPC (p.pc 5),frame r m,
   [.write (sp+64+8) (r 30),.write (sp+64) (r 29),
    .write (sp+48+8) (r 19),.write (sp+48) (r 20),
    .write (sp+32+8) (r 21),.write (sp+32) (r 22)]⟩

def setPair (r : Regs) (m : Memory) (a : Word) (i j : Nat) :=
  change (change r i (load64 m a)) j (load64 m (a+8))

def restore (r : Regs) (m : Memory) :=
  let s := setPair r m (r 31+64) 29 30
  let t := setPair s m (r 31+48) 20 19
  change (setPair t m (r 31+32) 22 21) 31 (r 31+80)

def epilogue (r : Regs) (m : Memory) : Stack.End :=
  let sp := r 31
  ⟨restore r m,.back (load64 m (sp+64+8)),m,
    [.read (sp+32+8),.read (sp+32),.read (sp+48+8),.read (sp+48),.read (sp+64+8),.read (sp+64)]⟩

structure Checked (p : Image) : Prop where
  start : ∀ r m, visit p 0 5 [5] r m = some (prologue p r m)
  report : ∀ t dst, visit p 34 2 [36] t dst =
    some ⟨change t 0 0,.atPC (p.pc 36),put64 dst (t 19+0) (t 8),[.write (t 19+0) (t 8)]⟩
  done : ∀ t m, visit p 36 5 [] t m = some (epilogue t m)

def Intact (r : Regs) (m : Memory) :=
  let sp := base r
  load64 m (sp+32) = r 22 ∧ load64 m (sp+32+8) = r 21 ∧
  load64 m (sp+48) = r 20 ∧ load64 m (sp+48+8) = r 19 ∧
  load64 m (sp+64) = r 29 ∧ load64 m (sp+64+8) = r 30

theorem saved (r : Regs) (m : Memory) : Intact r (frame r m) := by
  have split (x : Word) : low (low x) ||| low (low (x >>> 32)) <<< 32 = x := by
    have put := Stack.back m 0 x
    simpa [load64,put64,Lap.put] using put
  simp only [Intact,frame,save,load64,put64,put,BitVec.add_assoc]
  simp [split]

def writes (sp : Word) : Zeros := [(sp+8,0),(sp+16+8,0),(sp+16,0)]
def initialized (sp : Word) (mem : Memory) :=
  (writes sp).foldr (fun w m => put64 m w.1 w.2) mem

theorem init {r m} (ok : Intact r m) : Intact r (initialized (base r) m) := by
  simp only [Intact,load64,BitVec.add_assoc] at *
  simpa [initialized,writes,put64,put,BitVec.add_assoc] using ok

theorem error {r m} (ok : Intact r m) (word : Word) :
    Intact r (put64 (put64 m (base r+16+0) word) (base r+16+0+8) 0) := by
  simp only [Intact,load64,BitVec.add_assoc] at *
  simpa [put64,put,BitVec.add_assoc] using ok

theorem success {r m} (ok : Intact r m) (lo hi : Word) :
    Intact r (record m (base r+16) lo hi) := by
  simp only [Intact,load64,BitVec.add_assoc] at *
  simpa [record,put64,put,BitVec.add_assoc] using ok

theorem spill {r m} (ok : Intact r m) (q : Regs) (sp : q 31 = base r) :
    Intact r (Stack.after q m) := by
  simp only [Intact,load64,BitVec.add_assoc] at *
  simpa [Stack.after,Stack.spill,down,sp,put64,put,BitVec.add_assoc] using ok

end Wrapper

namespace Wrapper
open Route Lap Rows Slot Stack

-- The output and stack are separate regions. Once the caller reaches
-- the report instruction, only x8, x19 and SP affect these observations.
def Returns (p : Image) (r : Regs) (m : Memory) (word : Word) :=
  ∀ t : Regs, t 8 = word → t 19 = r 3 → t 31 = base r → ∀ dst : Memory,
    ∃ u y, visit p 34 2 [36] t dst = some u ∧ u.stop = .atPC (p.pc 36) ∧
      u.log = [.write (r 3) word] ∧ u.mem = put64 dst (r 3) word ∧ load64 u.mem (r 3) = word ∧
      visit p 36 5 [] u.r m = some y ∧ y.stop = .back (r 30) ∧ y.mem = m ∧
      y.r 0 = 0 ∧ y.r 19 = r 19 ∧ y.r 20 = r 20 ∧ y.r 21 = r 21 ∧ y.r 22 = r 22 ∧
      y.r 29 = r 29 ∧ y.r 30 = r 30 ∧ y.r 31 = r 31

theorem returns {p r m} (check : Checked p) (ok : Intact r m) (word : Word) :
    Returns p r m word := by
  intro t result addr sp dst
  have report := check.report t dst
  rw [result,addr,show r 3+0 = r 3 by simp] at report
  let u := change t 0 0
  have frame : u 31 = base r := sp
  obtain ⟨a,b,c,d,e,f⟩ := ok
  refine ⟨_,_,report,rfl,rfl,rfl,Stack.back _ _ _,check.done u m,?_,rfl,rfl,?_,?_,?_,?_,?_,?_,?_⟩
  · change Stop.back (load64 m (u 31+64+8)) = _
    rw [frame,f]
  · change load64 m (u 31+48+8) = _
    rw [frame,d]
  · change load64 m (u 31+48) = _
    rw [frame,c]
  · change load64 m (u 31+32+8) = _
    rw [frame,b]
  · change load64 m (u 31+32) = _
    rw [frame,a]
  · change load64 m (u 31+64) = _
    rw [frame,e]
  · change load64 m (u 31+64+8) = _
    rw [frame,f]
  · change u 31+80 = _
    rw [frame,base,BitVec.sub_add_cancel]

def Room (r : Regs) := 96 ≤ (r 31).toNat ∧ (r 31).toNat%16 = 0
def InFrame (r : Regs) (ptr : Word) :=
  (r 31).toNat-96 ≤ ptr.toNat ∧ ptr.toNat + 8 ≤ (r 31).toNat
def Fits (r : Regs) :=
  let sp := base r
  Denial.Space sp ∧ (down sp).toNat%16 = 0 ∧
    ∀ a ∈ [down sp,down sp+8,sp+8,sp+32,sp+32+8,sp+48,sp+48+8,sp+64,sp+64+8], InFrame r a

theorem atOffset {r : Regs} {p delta : Word}
    (lo : (r 31).toNat - 96 ≤ p.toNat) (hi : p.toNat + delta.toNat + 8 ≤ (r 31).toNat) :
    InFrame r (p+delta) := by
  have cap := (r 31).isLt
  unfold InFrame
  rw [BitVec.toNat_add_of_lt (by omega : p.toNat + delta.toNat < 2^64)]
  omega

theorem enough {r : Regs} (room : Room r) : Fits r := by
  have cap := (r 31).isLt
  obtain ⟨space,aligned⟩ := room
  have start : (base r).toNat = (r 31).toNat-80 := by
    exact BitVec.toNat_sub_of_le (x:=r 31) (y:=80) (by rw [BitVec.le_def]; change 80 ≤ _;omega)
  have first : (down (base r)).toNat = (r 31).toNat-96 := by
    have sub : down (base r) = base r - 16 := by rw [BitVec.sub_eq_add_neg]; rfl
    rw [sub,BitVec.toNat_sub_of_le (by rw [BitVec.le_def];change 16 ≤ _;omega),start]
    rfl
  refine ⟨⟨by omega,by omega⟩,by omega,?_⟩
  have inBase {d : Word} (h : d.toNat ≤ 72) : InFrame r (base r+d) :=
    atOffset (by omega) (by omega)
  intro a h
  simp only [List.mem_cons,List.not_mem_nil,or_false,BitVec.add_assoc] at h
  rcases h with (rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl)
  · unfold InFrame;omega
  · apply atOffset (by omega)
    change (down (base r)).toNat+8+8 ≤ _
    omega
  all_goals exact inBase (by decide)

end Wrapper
