-- @ref LLP 0049.017.014#one-memory-at-validation
import Writes
import Shared

namespace Stores
open Route Lap Slot Regions Writes

-- Wide stores from the caller have a log of address/value pairs.
-- Normalize that log to the same cell footprint as the validator.
def wide (ws : Zeros) (m : Memory) :=
  ws.foldr (fun w after => put64 after w.1 w.2) m

theorem fold {s : Range} (ws : Zeros) (m : Memory)
    (inside : ∀ a ∈ ws.flatMap (fun w => [w.1,w.1+4]), s.has a) :
    Outside s.has m (wide ws m) := by
  induction ws with
  | nil => exact fun _ _ => rfl
  | cons w ws ih =>
    simp only [List.flatMap_cons,List.cons_append,List.nil_append,List.mem_cons] at inside
    refine (ih (fun a h => inside a (.inr (.inr h)))).trans ?_
    intro a miss
    have left : a ≠ w.1 := fun eq => miss (inside a (.inl eq))
    have right : a ≠ w.1+4 := fun eq => miss (inside a (.inr (.inl eq)))
    change put64 (wide ws m) w.1 w.2 a = _
    rw [put64,Lap.frame _ _ _ _ right,Lap.frame _ _ _ _ left]

theorem field {r a} (fit : Wrapper.InFrame r a) :
    (stack r).has a ∧ (stack r).has (a+4) := by
  have cap := (r 31).isLt
  unfold Wrapper.InFrame at fit
  have inc : (a+4).toNat = a.toNat+4 :=
    BitVec.toNat_add_of_lt (by change a.toNat+4 < 2^64;omega)
  simp only [stack,Range.has,inc]; omega

def saved (r : Regs) : Zeros :=
  let b := Wrapper.base r
  [(b+64+8,r 30),(b+64,r 29),(b+48+8,r 19),(b+48,r 20),(b+32+8,r 21),(b+32,r 22)]

theorem prologue {r} (room : Wrapper.Room r) (m : Memory) :
    Outside (stack r).has m (Wrapper.frame r m) := by
  apply fold (s:=stack r) (saved r) m
  have enough := (Wrapper.enough room).2.2
  have savedOK (w : Word × Word) (mem : w ∈ saved r) : Wrapper.InFrame r w.1 := by
    apply enough
    simp only [saved,List.mem_cons,List.not_mem_nil,or_false] at mem
    rcases mem with (rfl|rfl|rfl|rfl|rfl|rfl) <;> simp
  intro a h
  obtain ⟨w,mem,index⟩ := List.mem_flatMap.mp h
  have both := field (savedOK w mem)
  simp only [List.mem_cons,List.not_mem_nil,or_false] at index
  rcases index with rfl|rfl
  · exact both.1
  · exact both.2

theorem localCell {r} (room : Wrapper.Room r) {a}
    (inside : Within (Wrapper.base r) 20 a) : (stack r).has a := by
  have start : (Wrapper.base r).toNat = (r 31).toNat - 80 :=
    BitVec.toNat_sub_of_le (by rw [BitVec.le_def]; change 80 ≤ _;have := room.1;omega)
  unfold Within at inside
  rw [start] at inside
  change _ ∧ a.toNat+4 ≤ _ + 20*4 at inside
  simp only [stack,Range.has]
  have := room.1
  omega

theorem setup {r} (room : Wrapper.Room r) (m : Memory) :
    Outside (stack r).has m (Chain.stack r m) := by
  refine (prologue room m).trans (fold (Wrapper.writes (Wrapper.base r)) _ ?_)
  intro a h
  exact localCell room (Denial.inside (Wrapper.enough room).1 _ (List.mem_append_right _ h))

def Logged (f : Denial.Writer) :=
  ∀ {t m out}, f t m = some out → Outside (fun a => a ∈ out.writes) m out.stack

theorem writer (a : Rows.Image) (i n : Nat) : Logged (Mapped.writer a i n) := by
  intro t m out h
  exact Writes.outside (code:=a.code i n) (n:=n) (pc:=a.pc i) (r:={r := t}) h

theorem reject (p : Mapped.Images) (k : Producer.Reason) :
    Logged ((Mapped.program p).failure k) := by
  change Logged (Mapped.reject p.validator k)
  cases k <;> apply writer

theorem slot {f : Denial.Writer} {r t m out}
    (room : Wrapper.Room r) (proof : Logged f) (run : f t m = some out)
    (log : out.writes = Slot.cells (Wrapper.base r+16)) :
    Outside (stack r).has m out.stack := by
  apply (proof run).widen
  intro a h
  rw [log] at h
  exact localCell room (Denial.inside (Wrapper.enough room).1 _
    (List.mem_append_left _ (List.mem_append_left _ (List.mem_append_left _ h))))

theorem accepted {p : Mapped.Images} {r t q m out}
    (room : Wrapper.Room r)
    (ok : Delivered (Mapped.port p) (Chain.entry (Mapped.program p) r) t q
      (Wrapper.base r) (Chain.stack r m) out) :
    Outside (stack r).has (Chain.stack r m) out.stack := by
  obtain ⟨run,_,_,log,_⟩ := ok
  split at run
  · exact slot (f:=(Mapped.port p).full) (t:=t) room (writer p.validator 46 4) run log
  · exact slot (f:=(Mapped.port p).short) (t:=t) room (writer p.validator 17 3) run log

end Stores
