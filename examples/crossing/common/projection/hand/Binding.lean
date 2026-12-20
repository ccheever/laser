-- @ref LLP 0049.017.014#chunk-contracts
import Decision

namespace Binding
open Route Lap Rows Pause Walking Handoff
set_option maxRecDepth 12000
set_option maxHeartbeats 1600000

structure Layout where
  offset : Nat
  count : Nat

def bottom (r : Regs) := r 31 - 48
def pos (r : Regs) (l : Layout) (i : Nat) :=
  bottom r + BitVec.ofNat 64 (l.offset+4*i)
def writeArgs (r : Regs) (l : Layout) (v : View) : Nat → View
  | 0 => save (savePair v (bottom r+40) (r 30)) (bottom r+32) (low (r 3))
  | i+1 => save (writeArgs r l v i) (pos r l i) (low (r i))

def issued (r : Regs) (l : Layout) (v : View) : Nat → View
  | 0 => writeArgs r l v l.count
  | i+1 =>
    let u := issued r l v i
    ⟨u.mem,.read (pos r l i) (low (r i)) :: u.events⟩
def passed (r : Regs) (l : Layout) (v : View) := issued r l v l.count

def Fields (r t : Regs) := ∀ i, i < 8 → t i = low (r i)
def keeps (r t : Regs) := ∀ i, 19 ≤ i → i < 30 → t i = r i
def Gave (b : Sites) (l : Layout) (s : State) (v : View) (q : Cut) :=
  q.pc = b.leaf ∧ q.s.r 30 = Direct.link b.call ∧ q.s.r 31 = bottom s.r ∧
    Fields s.r q.s.r ∧ keeps s.r q.s.r ∧ q.data = passed s.r l v

def Hands (a : Image) (b : Sites) (l : Layout) :=
  ∀ s v n, ∃ q, arrive a b s v n = some q ∧ Gave b l s v q

theorem eight {r t : Regs} (h0 : t 0 = low (r 0)) (h1 : t 1 = low (r 1))
    (h2 : t 2 = low (r 2)) (h3 : t 3 = low (r 3)) (h4 : t 4 = low (r 4))
    (h5 : t 5 = low (r 5)) (h6 : t 6 = low (r 6)) (h7 : t 7 = low (r 7)) : Fields r t := by
  intro i hi
  have : i = 0 ∨ i = 1 ∨ i = 2 ∨ i = 3 ∨ i = 4 ∨ i = 5 ∨ i = 6 ∨ i = 7 := by omega
  rcases this with rfl|rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> assumption

def stack (l : Layout) (s : State) : State :=
  let u := (s.set 31 (bottom s.r)).set 0 (bottom s.r + BitVec.ofNat 64 l.offset)
  if l.count = 7 then u.set 1 (low (s.r 7)) else u

def loc (r : Regs) (l : Layout) (i : Nat) :=
  bottom r + BitVec.ofNat 64 l.offset + BitVec.ofNat 64 (4*i)

def pickup (r : Regs) (l : Layout) (m : Memory) (t : State) : Nat → State
  | 0 =>
    let u := t.set 9 (t.r 0)
    if l.count = 7 then u.set 7 (low (t.r 1)) else u
  | j+1 => (pickup r l m t j).set j (low (m (loc r l j)))

def touched (r : Regs) (l : Layout) (v : View) : Nat → View
  | 0 => v
  | j+1 => read (touched r l v j) (loc r l j)

def pulls (t : State) (l : Layout) (v : View) : Nat → State × View
  | 0 =>
    let u := t.set 9 (t.r 0)
    (if l.count = 7 then u.set 7 (low (t.r 1)) else u,v)
  | j+1 =>
    let p := t.r 0 + BitVec.ofNat 64 (4*j)
    let result := pulls t l v j
    (result.1.set j (low (v.mem p)),Handoff.read result.2 p)

def Reader (a : Image) (b : Sites) (l : Layout) :=
  ∀ t v, execute (code a) (before policy [b.leaf]) (b.after+1) b.entry t v =
    some ⟨b.leaf,(pulls t l v l.count).1,(pulls t l v l.count).2⟩

def prep (b : Sites) (l : Layout) (s : State) (v : View) : Cut :=
  let w := writeArgs s.r l v l.count
  let t := stack l s
  if b.after = 0 then
    ⟨b.call,pickup s.r l w.mem t l.count,touched s.r l w l.count⟩
  else ⟨b.call,t,w⟩

def entry (b : Sites) (l : Layout) (s : State) (v : View) : Cut :=
  let w := writeArgs s.r l v l.count
  let x := point b (prep b l s v)
  if b.after = 0 then x else
    ⟨b.leaf,pickup s.r l w.mem x.s l.count,touched s.r l w l.count⟩

def Pre (a : Image) (b : Sites) (l : Layout) :=
  ∀ s v n, execute (code a) (before (live a b n) [b.call]) (b.before+1) b.start s v =
    some (prep b l s v)

def Post (a : Image) (b : Sites) (l : Layout) :=
  ∀ s v, (point b (prep b l s v)).run (code a) (before policy [b.leaf]) (b.after+1) =
    some (entry b l s v)

theorem forward {a b l} (p : Pre a b l) (r : Post a b l)
    (args : ∀ s v, Gave b l s v (entry b l s v)) : Hands a b l := by
  intro s v n
  refine ⟨_,?_,args s v⟩
  rw [arrive,p s v n]
  have pc : (prep b l s v).pc = b.call := by unfold prep;  dsimp only;  split <;> rfl
  simp only [bind,Option.bind,pc,beq_self_eq_true,guard,ite_true,pure]
  exact r s v

def finish (l : Layout) (sp : Word) (v : View) :=
  save (Handoff.read v (sp+32)) (sp+BitVec.ofNat 64 (l.offset+12)) (low (low (v.mem (sp+32))))

def restore (l : Layout) (s : State) (v : View) : Result :=
  let sp := s.r 31
  let mem := finish l sp v
  let lr := Slot.load64 mem.mem (sp+40)
  let w := low (v.mem (sp+32))
  let t := (((s.set 8 w).set 3 (low w)).set 30 lr).set 31 (sp+48)
  (t,lr,readPair mem (sp+40))

def Footer (a : Image) (b : Sites) (l : Layout) :=
  ∀ s v n k, execute (code a) (live a b n) (k+6) (↑(b.call+4 : Nat)) s v = some (restore l s v)

def Valid (l : Layout) :=
  ∀ r v, let sp := bottom r
    let u := passed r l v
    low (u.mem (sp+32)) = low (r 3) ∧
      Slot.load64 (finish l sp u).mem (sp+40) = r 30

structure Proof (a : Image) (b : Sites) (l : Layout) : Prop where
  ok : Gates a b
  hands : Hands a b l
  decision : Decides a b
  footer : Footer a b l
  layout : Valid l

-- The exact event list survives, including the values read before
-- the saved delta is put back. No leaf output is assumed.
def Correct (a : Image) (b : Sites) (l : Layout) :=
  ∀ s v n k,
    (∃ q, arrive a b s v (n+24) = some q ∧ Gave b l s v q) ∧
    ∃ t, invoke a b (n+24) s v (k+6) =
      some (t,s.r 30,readPair (finish l (bottom s.r) (passed s.r l v)) (bottom s.r+40)) ∧
      (t.r 0).toNat = answer s.r ∧ t.r 3 = low (s.r 3) ∧
      t.r 31 = s.r 31 ∧ t.r 30 = s.r 30 ∧ keeps s.r t.r

theorem verified {a b l} (h : Proof a b l) : Correct a b l := by
  intro s v n k
  have delivered := h.hands s v (n+24)
  refine ⟨delivered,?_⟩
  obtain ⟨q,hit,pc,link,sp,fields,saved,data⟩ := delivered
  obtain ⟨t,leaf,result⟩ := h.decision q.s q.data n
  have run : q.run (code a) policy (n+24) = some (t,Direct.link b.call,q.data) := by
    rw [Point.run,pc,leaf,link]
  have here : t.r 31 = bottom s.r := by rw [result]; exact sp
  have call := continueAt h.ok hit run (k+6)
  obtain ⟨delta,lr⟩ := h.layout s.r v
  rw [call,h.footer,data,restore,here,lr]
  refine ⟨_,rfl,?_,?_,?_,?_,?_⟩
  · change (t.r 0).toNat = _
    rw [result]; exact value fields
  · change low (low _) = _
    rw [Calls.low_low]; exact delta
  · change bottom s.r+48 = s.r 31
    simp [bottom,BitVec.sub_eq_add_neg,BitVec.add_assoc]
  · rfl
  intro i lo hi
  simp [State.set,result,change,show i ≠ 0 by omega,show i ≠ 3 by omega,show i ≠ 8 by omega,
    show i ≠ 30 by omega,show i ≠ 31 by omega,saved i lo hi]

-- Return into the real batch at the instruction following BL.
def service (a : Image) (b : Sites) (n k : Nat) : Direct.Body View :=
  fun s v => invoke a b (n+24) s v (k+6)

def services (a : Image) (b : Sites) (n k : Nat) : Direct.Table View :=
  fun j => if j = ↑b.start then some (service a b n k) else none

def reply (l : Layout) (pc : Nat) (s : State) (v : View) :=
  let r := (s.set 30 (Direct.link pc)).r
  readPair (finish l (bottom r) (passed r l v)) (bottom r+40)

def Client (a : Image) (b : Sites) (l : Layout) (pc : Nat) :=
  ∀ s v n k, ∃ t,
    Cycle.Edge (code a) (Direct.install policy (services a b n k))
      ⟨pc,s,v⟩ ⟨pc+4,t,reply l pc s v⟩ 1 ∧
    execute (code a) (before (Direct.install policy (services a b n k)) [pc+4])
      2 pc s v = some ⟨pc+4,t,reply l pc s v⟩ ∧
    (t.r 0).toNat = answer s.r ∧ t.r 3 = low (s.r 3) ∧
    t.r 31 = s.r 31 ∧ t.r 30 = Direct.link pc ∧ keeps s.r t.r

theorem client {a b l pc} (p : Correct a b l) (site : Direct.Site (code a) policy pc b.start) :
    Client a b l pc := by
  intro s v n k
  obtain ⟨t,ran,answer',delta,sp,lr,saved⟩ := (p (s.set 30 (Direct.link pc)) v n k).2
  have target : services a b n k b.start = some (service a b n k) := by simp [services]
  refine ⟨t,Direct.invoke (s:=s) site target ran,?_,answer',delta,sp,lr,?_⟩
  · have atCall : Direct.Site (code a) (before policy [pc+4]) pc b.start := by
      exact ⟨site.fits,by simp [before,Handoff.policy],site.fetch⟩
    have arrived := (Direct.invoke (s:=s) atCall target ran).2 1
    refine arrived.trans ?_
    simp only [Point.run,execute,Direct.install,before,Int.natCast_nonneg,Int.not_lt.mpr,
      ite_false,Int.toNat_natCast,List.cons_append,List.nil_append,List.contains_cons,
      beq_self_eq_true,Bool.true_or]
    rfl
  intro i lo hi
  simpa [State.set,show i ≠ 30 by omega] using saved i lo hi

end Binding
