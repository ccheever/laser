-- @ref LLP 0049.017.014#chunk-contracts
import Exchange
import Direct

namespace Handoff
open Return Route Lap Rows Pause Walking

-- Keep the observed value with each operation. A memory cell in
-- this view is four bytes. Wide accesses occupy two adjacent cells.
inductive Op where
  | read (a v : Word)
  | write (a v : Word)
  deriving DecidableEq, Repr

structure View where
  mem : Memory
  events : List Op := []

def save (l : View) (a w : Word) :=
  View.mk (put l.mem a w) (.write a w :: l.events)

def read (l : View) (a : Word) :=
  {l with events:=.read a (low (l.mem a)) :: l.events}

def savePair (l : View) (a w : Word) :=
  save (save l a (low w)) (a+4) (low (w >>> 32))

def readPair (l : View) (a : Word) := read (read l a) (a+4)

-- Handle the SP-relative W load and SUB Xd, Xn, XZR locally.
-- SP and XZR have different meanings. No shift, flags or SP value
-- in the copy. The load uses the existing effective-address rule.
def parse (pc w : Nat) : Option Route.Op := do
  guard (pc % 4 == 0 && w < 2^32)
  if w &&& 0xffc003e0 == 0xb94003e0 && dst w != 31 then
    return .loadOffset (dst w) 31 (w / 1024 % 4096 * 4) 0
  if w &&& 0xfffffc00 == 0xcb1f0000 && dst w != 31 && base w != 31 then
    return .copy (dst w) (base w)
  extended pc w

abbrev Result := State × Word × View

def policy : Policy View Result where
  fetch := parse
  call _ _ _ _ := none
  done s l dst := some (s,dst,l)
  load a l := some (l.mem a,read l a)
  store a v l := some (save l a v)
  load64 a l := some (Slot.load64 l.mem a,readPair l a)
  store64 a w l := some (savePair l a w)

structure Sites where
  start : Nat
  call : Nat
  entry : Nat
  leaf : Nat
  before : Nat
  after : Nat

-- Run to a BL, follow its actual dest and link, then run up to
-- the consumer. The same operation works when a helper was inlined.
abbrev Cut := Point View

def body (a : Image) (b : Sites) (n : Nat) : Direct.Body View := fun s v =>
  execute (code a) policy (n+b.after) b.entry s v

def table (a : Image) (b : Sites) (n : Nat) : Direct.Table View :=
  fun j => if j = ↑b.entry then some (body a b n) else none

def live (a : Image) (b : Sites) (n : Nat) :=
  Direct.install policy (table a b n)

def point (b : Sites) (x : Cut) : Cut :=
  ⟨b.entry,x.s.set 30 (Direct.link b.call),x.data⟩

def arrive (a : Image) (b : Sites) (s : State) (v : View) (n : Nat) : Option Cut := do
  let x ← execute (code a) (before (live a b n) [b.call]) (b.before+1) b.start s v
  guard (x.pc == b.call)
  (point b x).run (code a) (before policy [b.leaf]) (b.after+1)

structure Gates (a : Image) (b : Sites) : Prop where
  site : Direct.Site (code a) policy b.call b.entry
  -- Bounds are exact. A shorter budget cannot reach either cut.
  initial : ∀ n s l, execute (code a) (before (live a b n) [b.call])
    b.before b.start s l = none
  reader : ∀ s l, execute (code a) (before policy [b.leaf]) b.after b.entry s l = none

variable {a : Image} {b : Sites} {s t : State} {v u : View} {n : Nat}

def invoke (a : Image) (b : Sites) (n : Nat) (s : State) (v : View) (rest : Nat) :=
  execute (code a) (live a b n) (rest+1+b.before) b.start s v

theorem continueAt {q : Cut} (g : Gates a b)
    (hit : arrive a b s v n = some q)
    (run : q.run (code a) policy n = some (t,Direct.link b.call,u)) (k : Nat) :
    invoke a b n s v k =
      execute (code a) (live a b n) k (↑(b.call+4 : Nat)) t u := by
  unfold arrive at hit
  cases first : execute (code a) (before (live a b n) [b.call]) (b.before+1) b.start s v with
  | none => rw [first] at hit;  cases hit
  | some x =>
    rw [first] at hit
    have pc : x.pc = b.call := by
      by_cases h : x.pc = b.call
      · exact h
      simp [guard,h,failure,Option.bind] at hit
    simp only [pc,beq_self_eq_true,guard,ite_true,bind,pure,Option.bind] at hit
    change (point b x).run (code a) (before policy [b.leaf]) (b.after+1) = some q at hit
    obtain ⟨i,lt,resume,extra⟩ := sound (code a) (live a b n) [b.call] (b.before+1)
      b.start s v _ first
    have cost : i = b.before := by
      apply Classical.byContradiction
      intro h
      have r := extra (b.before - 1 - i)
      dsimp only at r
      rw [show b.before - 1 - i + 1 + i = b.before by omega,g.initial] at r
      cases r
    obtain ⟨j,lt',step,again⟩ := sound (code a) policy [b.leaf] (b.after+1)
      b.entry (point b x).s x.data q hit
    have after : j = b.after := by
      apply Classical.byContradiction
      intro h
      have r := again (b.after - 1 - j)
      dsimp only at r
      rw [show b.after - 1 - j + 1 + j = b.after by omega,g.reader] at r
      cases r
    subst i j
    have target : table a b n b.entry = some (body a b n) := by simp [table]
    have ran : body a b n (point b x).s x.data = some (t,Direct.link b.call,u) :=
      (step n).trans run
    have call := Direct.invoke (s:=x.s) g.site target ran
    exact (resume (k+1)).trans (by rw [pc]; exact call.2 k)

end Handoff
