-- @ref LLP 0049.017.014#chunk-contracts
import Returned

namespace Grant
open Route Lap Walking Regions PublicCall

-- A caller grants four-byte cells, including both halves of a wide
-- access. The two frame bases are relative to the incoming SP.
def localCells (r : Regs) :=
  let b := Wrapper.base r
  let d := Stack.down b
  [d,d+4,d+8,d+8+4,b+8,b+8+4,b+16,b+16+4,b+24,b+24+4,
   b+32,b+32+4,b+32+8,b+32+8+4,b+48,b+48+4,b+48+8,b+48+8+4,
   b+64,b+64+4,b+64+8,b+64+8+4]

def permits (r : Regs) (status : Word) : Event → Prop
  | .read a => a ∈ localCells r ∨ (packet r).has a
  | .write a _ => a ∈ localCells r ∨ (status = 0 ∧ (packet r).has a ∧
      (r 0).toNat + (low (r 2)).toNat * 4 ≤ a.toNat)

-- Account for *new* events even if an identical older event exists.
def Extends (allow : Event → Prop) (prior now : List Event) :=
  ∃ recent, now = recent ++ prior ∧ ∀ e ∈ recent, allow e

variable {r q : Regs} {m : Memory} {l : Log} {p : Mapped.Images}
  {allow : Event → Prop} {a b c : List Event}

theorem refl (l : List Event) : Extends allow l l := ⟨[],rfl,by simp⟩
theorem cons {e} (ok : allow e) (h : Extends allow a b) : Extends allow a (e::b) := by
  obtain ⟨xs,rfl,safe⟩ := h
  exact ⟨e::xs,rfl,by simpa using And.intro ok safe⟩

theorem append (ok : ∀ e ∈ c, allow e) (h : Extends allow a b) : Extends allow a (c++b) := by
  obtain ⟨xs,rfl,safe⟩ := h
  refine ⟨c++xs,by simp,?_⟩
  intro e he
  exact (List.mem_append.mp he).elim (ok e) (safe e)

theorem trans (h : Extends allow a b) (g : Extends allow b c) : Extends allow a c := by
  obtain ⟨_,rfl,ok⟩ := g
  exact append ok h

theorem scan {g : Chain.Program} (layout : Layout r)
    (valid : ¬low (r 1) < low (r 2))
    (sent : Slot.Transport (Chain.entry g r) m q)
    (n : Nat) (enough : n ≤ len q) (ok : Rights q l.mem)
    (start : ∀ e ∈ l.events, permits r 0 e) : ∀ e ∈ (walk q n l).events, permits r 0 e := by
  induction n generalizing l with
  | zero => exact start
  | succ n ih =>
    let i := len q-(n+1)
    obtain ⟨key,bin,keep,_⟩ := Segment.single (i:=i) ok (show i < len q by unfold i;omega)
    rw [walk]
    apply ih (l:=push q i l) (by omega) keep
    have base : (r 0).toNat + (low (r 2)).toNat*4 ≤ (q 2).toNat := by
      have count : low (q 1) = low (r 2) := sent.split.size.trans (Calls.low_low _)
      have ptr : q 0 = r 0 := sent.split.ptr
      rw [←count,←ptr]
      exact ok.split
    have size : low (q 1) = low (r 2) := sent.split.size.trans (Calls.low_low _)
    have ptr : q 0 = r 0 := sent.split.ptr
    have inside : (packet r).has (Envelope.addr (q 0) i) := by
      rw [BitVec.lt_def] at valid
      rw [size,ptr] at key
      rw [ptr]
      simp only [Range.has,packet]
      unfold Within at key
      omega
    have hit := LocalStep.inPacket layout valid sent bin
    simp only [push,Segment.event,List.cons_append,List.nil_append,List.forall_mem_cons]
    exact ⟨.inr ⟨rfl,hit,Nat.le_trans base bin.1⟩,.inr hit,.inr inside,start⟩

set_option maxHeartbeats 1500000

theorem prologue (word : Word) (r : Regs) (l : Log) :
    Extends (permits r word) l.events (start r l).events := by
  simp only [start,Framed.save]
  repeat' first | exact refl _ | apply cons
  all_goals apply Or.inl; simp [localCells,BitVec.add_assoc]

-- The slot is fresh. No report reads before publication, no packet
-- writes on rejection, and only restore reads after the status store.
def before (r : Regs) (word : Word) : Event → Prop
  | .read a => (stack r).has a ∨ (packet r).has a
  | .write a _ => (stack r).has a ∨ (word = 0 ∧ (packet r).has a ∧
      (r 0).toNat + (low (r 2)).toNat * 4 ≤ a.toNat)

def reload (r : Regs) : Event → Prop
  | .read a => (stack r).has a
  | .write .. => False

def Published (r : Regs) (prior : List Event) (word : Word) (now : List Event) :=
  ∃ past, Extends (before r word) prior past ∧
    Extends (reload r)
      (.write (r 3+4) (low (word >>> 32)) :: .write (r 3) (low word) :: past) now

theorem frame (ok : Layout r) {x} (h : x ∈ localCells r) : (stack r).has x := by
  have space := ok.frame.1
  have cap := (r 31).isLt
  have base : (Wrapper.base r).toNat = (r 31).toNat-80 :=
    BitVec.toNat_sub_of_le (x:=r 31) (y:=80) (by rw [BitVec.le_def];change 80 ≤ _;omega)
  have first : (Stack.down (Wrapper.base r)).toNat = (r 31).toNat-96 := by
    have sub : Stack.down (Wrapper.base r) = Wrapper.base r - 16 := by rw [BitVec.sub_eq_add_neg]; rfl
    rw [sub,BitVec.toNat_sub_of_le (by rw [BitVec.le_def];change 16 ≤ _;omega),base]
    rfl
  have span {p d : Word} (lo : (r 31).toNat-96 ≤ p.toNat)
      (hi : p.toNat + d.toNat + 4 ≤ (r 31).toNat) : (stack r).has (p+d) := by
    rw [Range.has,stack,BitVec.toNat_add_of_lt (by omega : p.toNat + d.toNat < 2^64)]
    dsimp only;omega
  have fromBase {d : Word} (h : d.toNat ≤ 76) : (stack r).has (Wrapper.base r+d) :=
    span (by omega) (by omega)
  have fromSp {d : Word} (h : d.toNat ≤ 12) : (stack r).has (Stack.down (Wrapper.base r)+d) :=
    span (by omega) (by omega)
  simp only [localCells,List.mem_cons,List.not_mem_nil,or_false,BitVec.add_assoc] at h
  rcases h with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl
  · exact (by simpa using fromSp (d:=0) (by decide))
  · exact fromSp (by decide)
  · exact fromSp (by decide)
  · exact fromSp (by decide)
  all_goals exact fromBase (by decide)

theorem finish {word : Word} {z : Option Outcome} {trail : List Event} (layout : Layout r)
    (h : Final r word m trail z) (all : Extends (permits r word) a trail) :
    ∀ t pc u, z = some (.done t pc u) →
      Published r a (Slot.load64 u.mem (r 3)) u.events := by
  intro t pc u eq
  obtain ⟨_,run,_,_,_,_,_,_,_,_,stored,_⟩ := h
  have fields := (Outcome.done.inj (Option.some.inj (eq.symm.trans run))).2.2
  rw [fields]
  dsimp only
  rw [stored]
  refine ⟨trail,?_,?_⟩
  · obtain ⟨xs,past,ok⟩ := all
    refine ⟨xs,past,?_⟩
    intro e he
    cases e <;> exact Or.imp_left (frame layout) (ok _ he)
  simp only [endEvents,List.cons_append,List.nil_append]
  repeat' first | exact refl _ | apply cons
  all_goals apply frame layout; simp [localCells]

theorem validation (word : Word) {ws : List (Word × Word)} {rs : List Word}
    (writes : ws.map Prod.fst = Slot.cells (Wrapper.base r+16))
    (reads : ∀ x ∈ rs, ¬low (r 1) < low (r 2) ∧ Within (r 0) (low (r 2)) x)
    (l : Log) : Extends (permits r word) l.events (Returned.history ws rs ++ (start r l).events) := by
  apply append _ (prologue word r l)
  intro e inList
  rcases List.mem_append.mp inList with w|k
  · obtain ⟨x,hx,rfl⟩ := List.mem_map.mp w
    apply Or.inl
    have hw := List.mem_map_of_mem (f:=Prod.fst) hx
    rw [writes] at hw
    simp only [Slot.cells,BitVec.add_assoc,List.mem_cons,List.not_mem_nil,or_false] at hw
    rcases hw with v|v|v|v <;> rw [v] <;> simp [localCells,BitVec.add_assoc]
  obtain ⟨x,hx,rfl⟩ := List.mem_map.mp k
  obtain ⟨ok,within⟩ := reads x hx
  rw [BitVec.lt_def] at ok
  apply Or.inr
  unfold Within at within
  simp only [Range.has,packet]
  omega

theorem linked {e : List Event} {out : Slot.Output} {z : Option Outcome}
    (layout : Layout r) (sp : out.r 31 = Wrapper.base r)
    (admit : ∀ w, Extends (permits r w) l.events (e ++ (start r l).events))
    (ans : Returned.Answer p r l out e z) :
    ∀ t pc u, z = some (.done t pc u) → Published r l.events (Slot.load64 u.mem (r 3)) u.events := by
  rcases ans with ⟨valid,_,body,hist,_,ref,_,_,writes,final,_,_,_,given,base,slot,_⟩|
    ⟨word,_,_,_,final⟩
  · apply finish layout final
    let input := loadArgs out.r ⟨out.stack,e ++ (start r l).events⟩
    have update : ∀ ev ∈ hist.events, permits r 0 ev := by
      rw [ref]
      exact scan (l:=⟨input.mem,[]⟩) layout valid given _ (Nat.le_refl _) given.rights (by simp)
    simp only [Framed.read,writes,Framed.leave,Framed.save,Framed.saved,Stack.pushed,
      show ∀ (r : Regs) v, change r 31 v 6 = r 6 from fun _ _ => rfl,
      show ∀ (r : Regs) v, change r 31 v 31 = v from fun _ _ => rfl,slot,base]
    repeat' first | apply cons | apply append update
    all_goals first | exact admit _ | apply Or.inl; simp [localCells,BitVec.add_assoc,sp]
  · apply finish layout final
    simp only [Framed.read,sp]
    repeat' first | exact admit _ | apply cons
    all_goals apply Or.inl; simp [localCells]


-- Equal final memory misses a restored write. Subtracting a set of
-- earlier events also misses a second read of the same address.
theorem restored (m : Memory) :
    put (put m 92 2) 92 (m 92) = m ∧
    ¬ Extends (permits Framed.Example.publicArgs 0) []
      [.write 92 (m 92),.write 92 2] ∧
    ¬ Extends (permits Framed.Example.publicArgs 0) [.read 92] [.read 92,.read 92] := by
  refine ⟨?_,?_,?_⟩
  · funext x
    by_cases h : x = 92 <;> simp only [put,h,↓reduceIte]
  · rintro ⟨xs,eq,safe⟩
    rw [List.append_nil] at eq
    subst xs
    have bad : ¬ permits Framed.Example.publicArgs 0 (.write 92 2) := by
      simp only [permits,localCells,Range.has,packet]
      decide +kernel
    exact bad (safe _ (by simp))
  · rintro ⟨xs,eq,safe⟩
    have h : [.read 92] = xs := List.append_cancel_right eq
    subst xs
    have bad : ¬ permits Framed.Example.publicArgs 0 (.read 92) := by
      simp only [permits,localCells,Range.has,packet]
      decide +kernel
    exact bad (safe _ (by simp))

-- Try to omit publication when the old slot already happens to be
-- right. Also try to read the uninitialized slot, or edit bin 1 before
-- reporting failure. The same bin is writable on a successful call.
theorem required :
    (∀ w, ¬ Published Framed.Example.publicArgs [] w []) ∧
    ¬ before Framed.Example.publicArgs 0 (.read 1024) ∧
    ¬ before Framed.Example.publicArgs 0x100000000 (.write 140 7) ∧
    before Framed.Example.publicArgs 0 (.write 140 7) := by
  constructor
  · rintro w ⟨_,_,xs,eq,_⟩
    have h := congrArg List.length eq
    simp at h
  simp only [before,Range.has,stack,packet]
  decide +kernel

end Grant
