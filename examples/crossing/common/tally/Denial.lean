-- @ref LLP 0049.017.014#carrying-a-vector-result
import Slot

namespace Denial
open Route Lap Slot Producer

abbrev Writer := Regs → Memory → Option Output

def emitted (r : Regs) (m : Memory) (word : Word) : Memory :=
  put64 (put64 m (r 3+0) word) (r 3+0+8) 0

def Writes (f : Writer) (err : Regs → Word) :=
  ∀ r m, ∃ t, f r m = some ⟨t,r 30,emitted r m (err r),cells (r 3)⟩ ∧ t 0 = 0 ∧ t 31 = r 31 ∧ t 19 = r 19

theorem pair {f err} (run : ∀ r m, ∃ t, f r m =
    some (Output.mk t (r 30) (emitted r m (err r))
      [r 3+0+8+4,r 3+0+8,r 3+0+4,r 3+0]) ∧ t 0 = 0 ∧ t 31 = r 31 ∧ t 19 = r 19) : Writes f err := by
  intro r m
  obtain ⟨t,h,ok⟩ := run r m
  refine ⟨t,?_,ok⟩
  rw [h]
  simp [cells]

def Delivered (p : Interface) (f : Writer) (r t : Regs) (sp : Word) (stack : Memory)
    (word : Word) (out : Output) :=
  f t stack = some out ∧ out.link = r 30 ∧ out.r 31 = sp ∧ out.writes = cells (sp+16) ∧
    load64 out.stack (sp+16) = word ∧
    p.inspect out.r out.stack = some (Decision.stop p.report word (r 19) sp,status sp) ∧
    out.stack = put64 (put64 stack (sp+16+0) word) (sp+16+0+8) 0

def Reaches (p : Interface) (f : Writer) (r t : Regs) (sp : Word) (stack : Memory) (word : Word) :=
  ∃ out, Delivered p f r t sp stack word out

theorem readBack (m : Memory) (sp word : Word) :
    load64 (put64 (put64 m (sp+16+0) word) (sp+16+0+8) 0) (sp+16) = word := by
  simp only [load64,put64,put,BitVec.add_assoc]
  simp [low]
  ext i hi
  simp [BitVec.getElem_setWidth,BitVec.getElem_shiftLeft]
  by_cases h : i < 32
  · simp [h,BitVec.getLsbD_eq_getElem hi]
  · simp [h,show i-32 < 32 by omega,show 32+(i-32)=i by omega,BitVec.getLsbD_eq_getElem hi]

theorem stop {p : Interface} {f err} (check : Equations p) (writer : Writes f err)
    (r t : Regs) (sp : Word) (stack : Memory)
    (dest : t 19 = r 19) (stable : t 31 = sp) (slot : t 3 = sp+16) (saved : t 30 = r 30) (bad : err t ≠ 0) :
    Reaches p f r t sp stack (err t) := by
  obtain ⟨u,run,ok⟩ := writer t stack
  have stored : load64 (emitted t stack (err t)) (sp+16) = err t := by
    unfold emitted
    rw [slot]
    exact readBack _ _ _
  have original : u 31 = sp := ok.2.1.trans stable
  refine ⟨_,run,saved,original,congrArg cells slot,stored,?_,?_⟩
  · change p.inspect u (emitted t stack (err t)) = _
    rw [check.reload,original,ok.1,ite_eq_left (show low 0 = 0 from rfl),stored,ite_eq_right bad,ok.2.2,dest]
  change emitted t stack (err t) = _
  unfold emitted
  rw [slot]

theorem nonzero {r m value} (bad : Bad r m value) : value ≠ 0 := by
  obtain ⟨i,lt,_,_,tag⟩ := bad
  rw [Batch.low_nat] at lt
  rw [tag,ne_eq,←BitVec.toNat_inj,BitVec.toNat_add,BitVec.toNat_ofNat]
  change (8589934592 + i%2^64)%2^64 ≠ 0
  omega

theorem rejected {p : Interface} {site r m live t sp kind} {f : Reason → Writer}
    (link : Equations p) (proof : Producer.Checked site)
    (writer : ∀ k, Writes (f k) (code k)) (frame : Context r sp) (stack : Memory)
    (miss : Rejected site r m live t kind) (bad : Bad r m (code kind t)) :
    Reaches p (f kind) r t sp stack (code kind t) := by
  exact stop link (writer kind) _ _ _ _
    (Saved.rejected proof miss (i:=19) (by unfold Saved.Keep;decide))
    ((Saved.rejected proof miss (i:=31) (by unfold Saved.Keep;decide)).trans frame.stack)
    ((Saved.rejected proof miss (i:=3) (by unfold Saved.Keep;decide)).trans frame.slot)
    (Saved.rejected proof miss (i:=30) (by unfold Saved.Keep;decide)) (nonzero bad)

-- The result slot and the caller's three initializing stores stay
-- inside the private 80-byte frame. The packet uses separate memory.
def Space (sp : Word) := sp.toNat % 16 = 0 ∧ sp.toNat + 80 ≤ 2^64
def Footprint (sp : Word) (writes : Zeros) :=
  ∀ a ∈ cells (sp+16) ++ reads sp ++ status sp ++ writes.flatMap (fun x => [x.1,x.1+4]),
    Within sp 20 a

theorem inside {sp : Word} (room : Space sp) :
    Footprint sp [(sp+8,0),(sp+16+8,0),(sp+16,0)] := by
  intro a mem
  simp only [cells,reads,status,List.flatMap_cons,List.flatMap_nil,List.nil_append,List.cons_append,
    List.mem_cons,List.not_mem_nil,or_false,BitVec.add_assoc] at mem
  have cap := room.2
  unfold Within
  rcases mem with (_|_|_|_|_|_|_|_|_|_|_|_|_|_|_|_) <;> subst a <;>
    simp [BitVec.toNat_add] <;> omega
end Denial
