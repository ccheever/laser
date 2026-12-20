-- @ref LLP 0049.017.014#chunk-contracts
import Bulk
import Extend
import Shared
import PacketView

namespace Framed
open Route Pause Lap Rows Walking

-- A wide read or write contributes two little-endian word events.
def save (l : Log) (a v : Word) : Log :=
  ⟨Slot.put64 l.mem a v,
    .write (a+4) (low (v >>> 32)) :: .write a (low v) :: l.events⟩

def read (l : Log) (a : Word) : Log :=
  {l with events := .read (a+4) :: .read a :: l.events}

def full : Policy Log Outcome :=
  {tracing 0 true with
    exits := []
    obs := fun _ _ _ => none
    store64 := fun a v l => some (save l a v)
    load64 := fun a l => some (Slot.load64 l.mem a,read l a)}

def endsAt (a : Image) (z : Outcome) (y : Point Log) :=
  y.pc = a.pc 100 ∧ z = .done y.s.r (BitVec.ofNat 64 (a.pc 100)) y.data

theorem widen (a : Image) :
    Extension (policy a .k) (before full [a.pc 100]) (endsAt a) := by
  constructor
  · intro _ _ _ eq;exact eq
  · rfl
  · rfl
  · intro pc s l cut u h
    change [a.pc 100].contains pc = true at cut
    simp at cut
    subst pc
    exact ⟨⟨_,s,l⟩,rfl,rfl,Option.some.inj h.symm⟩
  · intros;exact Route.empty
  · intros;exact Route.empty
  all_goals intros;intro u h;first | exact h | cases h

def saved (q : Regs) (l : Log) :=
  let b := Stack.down (q 31)
  save (save l b (q 41)) (b+8) (q 40)

def leave (r : Regs) (l : Log) :=
  read (read (save l (r 6+0) 0) (r 31)) (r 31+8)

def finish (r : Regs) (l : Log) :=
  let m := leave r l
  Outcome.done (Stack.loaded r m.mem) (r 30) m

structure Ends (a : Image) : Prop where
  push : ∀ s l, (mark a 0 s l).run (code a) (before full [a.pc 1]) (1+1) =
    some (mark a 1 {s with r := Stack.pushed s.r} (saved s.r l))
  pop : ∀ s l n, (mark a 100 s l).run (code a) full (n+4) = some (finish s.r l)

variable {a b : Image} {s : State} {q r : Regs} {l : Log}

structure Checked (a : Image) : Prop where
  frame : Ends a
  entry : Bulk.Entry a
  groups : Bulk.Blocks a
  scalar : Kernel a

def budget (q : Regs) := 1+(8+Bulk.due (Stack.pushed q)+4)

-- Start at the first instruction. Observe only the actual return.
-- The old region policy could never return or access wide cells.
theorem core (v : Checked a) (ok : Rights (Stack.pushed s.r) (saved s.r l).mem)
    (uses : Bulk.Uses (Stack.pushed s.r)) :
    Meets (code a) full (mark a 0 s l) (budget s.r) (fun answer =>
      ∃ t, Groups.Keep (Stack.pushed s.r) t ∧
        answer = some (finish t (walk (Stack.pushed s.r) (len (Stack.pushed s.r)) (saved s.r l)))) := by
  refine link (fuel:=1) (rest:=8+Bulk.due (Stack.pushed s.r)+4) (v.frame.push s l) ?_
  let u := {s with r := Stack.pushed s.r}
  let m := saved s.r l
  let due := 8+Bulk.due u.r
  obtain ⟨_,eq,t,rfl,keep⟩ :=
    Bulk.through (s:=u) (l:=m) v.entry v.groups v.scalar ok uses 0
  rw [Nat.zero_add,show 9+Bulk.due u.r = due+1 by unfold due;omega] at eq
  obtain ⟨⟨pc,w,f⟩,hit,atEnd,finished⟩ :=
    (widen a).run (code a) (due+1) (a.pc 1) u m _ eq
  change pc = a.pc 100 at atEnd
  subst pc
  obtain ⟨same,_,hist⟩ := Outcome.done.inj finished
  change t = w.r at same
  change walk u.r (len u.r) m = f at hist
  subst f
  refine link (fuel:=due) (rest:=4) (x:=mark a 1 u m) hit ?_
  intro n
  exact ⟨w.r,same ▸ keep,v.frame.pop _ _ n⟩

open LocalStep Regions

-- An unrelated storage layer can be inserted before the update and
-- carried through it, preserving the exact event order and older log.
def overlayLog (layer : Layer) (older : List Event) (l : Log) : Log :=
  ⟨layer.apply l.mem,l.events ++ older⟩

theorem inside {layer : Layer} (off : Away layer q) (ok : Rights q l.mem) :
    Rights q (layer.apply l.mem) := by
  refine ⟨ok.keys,ok.bins,ok.split,?_⟩
  intro i lt
  rw [unchanged (off.keys _ (offset ok.keys lt))]
  exact ok.valid i lt

theorem carry {layer : Layer} (off : Away layer q) (ok : Rights q l.mem)
    (older : List Event) {n : Nat} (room : n ≤ len q) :
    walk q n (overlayLog layer older l) = overlayLog layer older (walk q n l) := by
  induction n generalizing l with
  | zero => rfl
  | succ n ih =>
    let i := len q - (n+1)
    obtain ⟨key,bin,next,_⟩ := Segment.single ok (i:=i) (by change i < len q;unfold i;omega)
    have tx : layer.push (Segment.event q l.mem i) = Segment.event q (layer.apply l.mem) i :=
      (transaction (off.keys _ key) (off.bins _ bin)).2
    have one : push q i (overlayLog layer older l) = overlayLog layer older (push q i l) := by
      simp only [push,overlayLog,←tx,Layer.push,List.append_assoc]
    rw [walk,walk,one]
    exact ih (l:=push q i l) next (by omega)

-- Interface in the caller's coordinate system. The condition on
-- the scratch layer follows from the existing validated handoff.
structure Placed (r q : Regs) (m : Memory) : Prop where
  layout : Layout r
  sp : q 31 = Wrapper.base r
  slot : q 6 = q 31+8
  off : ∀ mem, Away (privateCells r mem) q
  valid : Rights q m

theorem fromCall {g : Chain.Program} {m} (layout : Layout r)
    (valid : ¬low (r 1) < low (r 2)) (given : Slot.Transport (Chain.entry g r) m q)
    (sp : q 31 = Wrapper.base r) (slot : q 6 = q 31+8) : Placed r q m :=
  ⟨layout,sp,slot,fits layout valid given,given.rights⟩

def begin (r : Regs) (m mem : Memory) (older : List Event) : Log :=
  ⟨join r m mem,older⟩

def log (r q : Regs) (m mem : Memory) (older : List Event) : Log :=
  let packet := walk q (len q) ⟨m,[]⟩
  let prior := saved q (begin r m mem older)
  ⟨Stack.spill q (join r packet.mem mem),packet.events ++ prior.events⟩

theorem region {m} (p : Placed r q m) (mem : Memory) (older : List Event) :
    let start := saved q (begin r m mem older)
    Rights (Stack.pushed q) start.mem ∧
    walk (Stack.pushed q) (len (Stack.pushed q)) start = log r q m mem older := by
  let layer := privateCells r (Stack.spill q mem)
  let entry := saved q (begin r m mem older)
  have start : entry = overlayLog layer entry.events ⟨m,[]⟩ := by
    have eq : Stack.spill q (join r m mem) = layer.apply m :=
      (onStack p.layout p.sp mem m).1.trans (combine r m (Stack.spill q mem)).symm
    exact congrArg (fun u => Log.mk u entry.events) eq
  have off : Away layer q := p.off _
  have live : Segment.Live q (Stack.pushed q) := by
    intro d h; simp [Stack.pushed,change,show d ≠ 31 by omega]
  have ok : Rights q entry.mem := by
    rw [start];exact inside (l:=⟨m,[]⟩) off p.valid
  refine ⟨Segment.live live ok,?_⟩
  change walk (Stack.pushed q) (len q) entry = _
  rw [sameWalk live,start,carry (l:=⟨m,[]⟩) off p.valid _ (Nat.le_refl _)]
  dsimp only [log,overlayLog,layer]
  rw [(onStack p.layout p.sp mem _).1,combine]

def intact (q u : Regs) := ∀ i, (0 < i ∧ i < 8) ∨ 12 < i → u i = q i

theorem registers {t : Regs} {m : Memory} (keep : Groups.Keep (Stack.pushed q) t)
    (sp : Stack.loaded t m 31 = q 31)
    (pair : Stack.loaded t m 41 = q 41 ∧ Stack.loaded t m 40 = q 40) :
    intact q (Stack.loaded t m) := by
  intro i h
  by_cases a : i = 31
  · subst i;exact sp
  by_cases b : i = 41
  · subst i;exact pair.1
  by_cases c : i = 40
  · subst i;exact pair.2
  have eq := keep i (by omega)
  simp [Stack.loaded,Stack.pushed,change,a,b,c,show i ≠ 0 by omega] at eq ⊢
  exact eq

def returned (r q : Regs) (m mem : Memory) (older : List Event) (z : Option Outcome) :=
  let packet := walk q (len q) ⟨m,[]⟩
  let final := join r packet.mem (Stack.after q mem)
  let events := (leave (Stack.pushed q) (log r q m mem older)).events
  ∃ u, z = some (.done u (q 30) ⟨final,events⟩) ∧
    u 0 = 0 ∧ u 31 = q 31 ∧ u 41 = q 41 ∧ u 40 = q 40 ∧ u 19 = q 19 ∧
    Slot.load64 final (u 31+8) = 0 ∧ intact q u

theorem returns {m} (v : Checked a) (p : Placed r s.r m)
    (uses : Bulk.Uses s.r) (mem : Memory) (older : List Event) :
    Meets (code a) full (mark a 0 s (begin r m mem older)) (budget s.r)
      (returned r s.r m mem older) := by
  obtain ⟨ok,same⟩ := region p mem older
  intro n
  obtain ⟨t,keep,eq⟩ := core (s:=s) (l:=begin r m mem older) v ok uses n
  rw [same] at eq
  let q := s.r
  let out := (walk q (len q) ⟨m,[]⟩).mem
  let source := join r out mem
  let l := log r q m mem older
  have ptr : t 6 = q 31+8 := (keep 6 (by decide)).trans p.slot
  have sp : t 31 = Stack.down (q 31) := keep _ (by decide)
  have state : (leave t l).mem = Stack.after q source := by
    change Slot.put64 (Stack.spill q source) (t 6+0) 0 = _
    rw [ptr];rfl
  have events : (leave t l).events = (leave (Stack.pushed q) l).events := by
    have slot : t 6 = Stack.pushed q 6 := keep _ (by decide)
    simp only [leave,read,save,slot,sp]
    rfl
  let u := Stack.loaded t (leave t l).mem
  have up : u 31 = q 31 := by
    change t 31+16 = q 31
    rw [sp,Stack.up]
  have restored : u 41 = q 41 ∧ u 40 = q 40 := by
    change Slot.load64 (leave t l).mem (t 31) = _ ∧ Slot.load64 (leave t l).mem (t 31+8) = _
    rw [state,sp];exact Stack.pair q source
  refine ⟨u,?_,rfl,up,restored.1,restored.2,keep 19 (by decide),?_,registers keep up restored⟩
  · rw [eq]
    have link : t 30 = q 30 := keep 30 (by decide)
    change some (Outcome.done u (t 30) (leave t l)) =
      some (Outcome.done u (q 30) ⟨join r out (Stack.after q mem),
        (leave (Stack.pushed q) l).events⟩)
    rw [link,←(onStack p.layout p.sp mem out).2,←state,←events]
  · change Slot.load64 (join r out (Stack.after q mem)) (u 31+8) = 0
    rw [up,←(onStack p.layout p.sp mem out).2,Stack.after]
    simpa using Stack.back (Stack.spill q source) (q 31+8) 0

open PacketView Scatter

-- The observer compares shared caller storage, not a K-only cursor.
-- K executes the frame and return. The O2 update is a leaf.
def Comparison (a b : Image) (r : Regs) (m mem : Memory)
    (s t : State) (older : List Event) :=
  ∀ i j, ∃ u l hist,
    (mark a 0 s ⟨mem,older⟩).run (code a) full (i+budget s.r) =
      some (.done u (s.r 30) l) ∧
    capture (orun b (mark b 0 t ⟨mem,[]⟩) (j+(1+bill .other (len t.r)))) =
      some (t.r 30,hist) ∧
    hist = walk s.r (len s.r) ⟨mem,[]⟩ ∧
    Result (projectTargets s.r mem) 0 (len s.r) mem hist.mem ∧
    l.mem = Regions.join r hist.mem (Stack.after s.r mem) ∧ intact s.r u ∧
    Updated r m l.mem ∧ Keys r m l.mem ∧ Same r hist.mem l.mem ∧
    u 0 = 0 ∧ u 31 = s.r 31 ∧ u 40 = s.r 40 ∧ u 41 = s.r 41 ∧
    u 19 = s.r 19 ∧ Slot.load64 l.mem (u 31+8) = 0 ∧
    l.events = (leave (Stack.pushed s.r)
      ⟨hist.mem,hist.events ++ (saved s.r ⟨mem,older⟩).events⟩).events

theorem compare {g : Chain.Program} {m mem} {t : State}
    (v : Checked a) (vo : Other b) (layout : Layout r) (valid : ¬low (r 1) < low (r 2))
    (initial : Same r m mem) (given : Slot.Transport (Chain.entry g r) mem s.r)
    (sp : s.r 31 = Wrapper.base r) (slot : s.r 6 = s.r 31+8)
    (uses : Bulk.Uses s.r) (args : Arguments s.r t.r) (older : List Event) :
    Comparison a b r m mem s t older := by
  have p := fromCall layout valid given sp slot
  have overlay : join r mem mem = mem := by funext x;simp [Regions.join,Regions.overlay]
  intro i j
  let hist := walk s.r (len s.r) ⟨mem,[]⟩
  have matchBoth := Bulk.matchUpdates v.entry v.groups v.scalar vo s t ⟨mem,[]⟩ args given.rights uses 0 j
  obtain ⟨_,peer,_,_,result,_⟩ := matchBoth
  have same : Same r hist.mem (join r hist.mem (Stack.after s.r mem)) :=
    fun _ inside => miss layout.localData inside _ _
  obtain ⟨u,answer,zero,rest,high,lowReg,keep,out,regs⟩ := returns v p uses mem older i
  have start : begin r mem mem older = ⟨mem,older⟩ := by rw [begin,overlay]
  rw [start] at answer
  refine ⟨u,_,hist,answer,peer,rfl,result,rfl,regs,?_,?_,same,zero,rest,lowReg,high,keep,out,?_⟩
  · exact PacketView.update layout valid initial given.split result same
  · exact PacketView.stable layout valid initial given result same
  · dsimp only [log]
    rw [start];rfl

namespace Example

-- A contiguous caller packet, with repeated hits spanning the join.
-- The initial temporary result is nonzero. Both saved values exercise
-- their high and low words. The caller has an older event.
def publicArgs : Regs := fun i => match i with
  | 0 => 100
  | 1 => 14
  | 2 => 9
  | 3 => 1024
  | 31 => 4096
  | _ => 0

def caller (link : Word) : State :=
  {r := fun i => match i with
    | 0 => 100
    | 1 => 9
    | 2 => 136
    | 3 => 5
    | 6 => 4024
    | 19 => 1024
    | 30 => link
    | 31 => 4016
    | 40 => 0x13579bdf00000041
    | 41 => 0x7654321000000042
    | _ => 0
   zero := some true}

def ram : Memory := fun p =>
  if p < 136 then 1 else if p == 140 then 0xfffffffe else 99

def prior := [Event.read 1040]

theorem layout : Layout publicArgs := by
  constructor
  · unfold Wrapper.Room;decide
  · decide
  · decide
  · decide
  all_goals unfold Range.away;decide

theorem transport (g : Chain.Program) :
    Slot.Transport (Chain.entry g publicArgs) ram (caller 77).r := by
  constructor
  · refine ⟨rfl,rfl,rfl,?_⟩
    change low 5 = low (low (low 14 - 9));decide
  · have fit : Fits 100 (low 9) := by unfold Fits;decide
    refine ⟨fit,by unfold Fits;decide,by decide,?_⟩
    intro i h
    have inside := (offset fit h).2
    change (100+i*4 : Word).toNat + 4 ≤ 100 + 9*4 at inside
    have lt : (100+i*4 : Word) < 136 := by rw [BitVec.lt_def];change _ < 136;omega
    change low (ram (100+i*4)) < low 5
    rw [ram,ite_eq_left lt];decide
  · intro large
    exact False.elim ((by decide : ¬(63 : Word) < low 9) large)

theorem witness (g : Chain.Program) (v : Checked a) (vo : Other b) :
    Comparison a b publicArgs ram ram (caller 77) (caller 99) prior :=
  compare (t:=caller 99) v vo layout (by decide) (fun _ _ => rfl) (transport g) rfl rfl
    (Or.inr (by unfold Cross.Takes;decide)) ⟨rfl,rfl,rfl,rfl⟩ prior


def run (a : Image) (n : Nat) :=
  (mark a 0 (caller 77) ⟨ram,prior⟩).run (code a) full n

def inspect (z : Option Outcome) :=
  match z with
  | some (.done r pc l) => some (pc,r 0,r 31,r 40,r 41,
      Slot.load64 l.mem 4024,l.mem 140,l.events.length)
  | _ => none

def values (x y out : Word) :=
  some ((77 : Word),(0 : Word),(4016 : Word),x,y,out,(7 : Word),(38 : Nat))

def check (a : Image) :=
  let q := (caller 77).r
  let want := values (q 40) (q 41) 0
  let flip := {a with words := a.words.set 102 0x6cc127e8}
  let bad := {a with words := a.words.set 100 0xf90000c1}
  (krun a (mark a 0 (caller 77) ⟨ram,prior⟩) 80).isNone &&
    (run a 79).isNone && inspect (run a 80) == want && inspect (run a 97) == want &&
    inspect (run flip 80) == values (q 41) (q 40) 0 &&
    inspect (run bad 80) == values (q 40) (q 41) 9

def forged : Policy Log Outcome := {full with load := fun _ l => some (99,l)}

theorem rejected (a : Image) :
    ¬ Extension (policy a .k) (before forged [a.pc 100]) (endsAt a) := by
  intro h
  have bad := h.read 100 ⟨ram,prior⟩ (u:=(1,⟨ram,.read 100::prior⟩)) rfl
  have eq : (99 : Word) = 1 := congrArg Prod.fst (Option.some.inj bad)
  exact absurd eq (by decide)


-- Nine writes in reverse log order. Keep a literal oracle independent
-- of the fold, address calculations, frame helpers and linked words.
def packetEvents : List Event :=
  [.write 140 7,.read 140,.read 132,.write 140 6,.read 140,.read 128,
   .write 140 5,.read 140,.read 124,.write 140 4,.read 140,.read 120,
   .write 140 3,.read 140,.read 116,.write 140 2,.read 140,.read 112,
   .write 140 1,.read 140,.read 108,.write 140 0,.read 140,.read 104,
   .write 140 0xffffffff,.read 140,.read 100]

def allEvents : List Event :=
  [.read 4012,.read 4008,.read 4004,.read 4000,.write 4028 0,.write 4024 0] ++
  packetEvents ++ [.write 4012 0x13579bdf,.write 4008 0x41,.write 4004 0x76543210,
    .write 4000 0x42,.read 1040]

def ordered (a b : Image) :=
  let o := orun b (mark b 0 (caller 99) ⟨ram,[]⟩) 77
  let project := fun z => (capture z).map (fun (pc,l) => (pc,l.events))
  project o == some (99,packetEvents) && project (run a 80) == some (77,allEvents) &&
    project (run {a with words := a.words.set 0 0x6dbf27e8} 80) != some (77,allEvents) &&
    inspect (run {a with words := a.words.set 0 0x6dbfa3e9} 80) ==
      some (77,0,4024,0x13579bdf00000041,0x7654321000000042,0,7,38) &&
    project (run {a with words := a.words.set 103 0xd65f0260} 80) == some (1024,allEvents)

def large (a : Image) :=
  let s := Bulk.Samples.source 64 77
  let q := change (change s.r 31 4016) 6 4024
  let z := (mark a 0 {s with r := q} Bulk.Samples.data).run (code a) full
  match z 451 with
  | some (.done u pc l) =>
    (z 450).isNone && pc == 77 && u 31 == 4016 && u 40 == 77 && u 41 == 77 &&
      l.mem 2048 == 30 && l.mem 2064 == 30 && l.events.length == 203
  | _ => false


-- A second, contiguous public packet. The minimum and maximum both
-- occur. The caller now owes a real extrema fact at the dispatch.
def args65 : Regs := change (change publicArgs 1 70) 2 65
def ram65 : Memory := fun a => if a = 100 then 0 else if a = 104 then 4 else 1
def wide (link : Word) : State :=
  {caller link with r := change (change (change (caller link).r 1 65) 2 360) 5 4}

theorem layout65 : Layout args65 := by
  constructor
  · unfold Wrapper.Room;decide
  · decide
  · decide
  · decide
  all_goals unfold Range.away;decide

set_option maxRecDepth 3000 in
theorem transport65 (g : Chain.Program) :
    Slot.Transport (Chain.entry g args65) ram65 (wide 77).r := by
  constructor
  · refine ⟨rfl,rfl,rfl,?_⟩
    change low 5 = low (low (low 70 - 65));decide
  · refine ⟨by unfold Fits;decide,by unfold Fits;decide,by decide,?_⟩
    intro i _
    change low (ram65 (100+i*4)) < low 5
    unfold ram65;split
    · decide
    split <;> decide
  · intro _
    change Envelope.Part (Envelope.data ram65 100) 0 65 0 4 ∧ (4 : Word) < low (low 70-65)
    refine ⟨⟨?_,⟨0,by decide,rfl⟩,⟨1,by decide,rfl⟩⟩,by decide⟩
    intro i _
    unfold Envelope.data ram65;split
    · decide
    split <;> decide

-- Entry differs from the original image at the temporary result.
def original65 := put ram65 4024 0x12345678

theorem separate65 : Same args65 original65 ram65 ∧ original65 4024 ≠ ram65 4024 := by
  refine ⟨?_,by unfold original65 put ram65;decide⟩
  intro a inside
  have off : a ≠ 4024 := by
    intro eq;subst a
    exact (by unfold Range.has packet;decide : ¬ (packet args65).has 4024) inside
  exact (Lap.frame _ _ _ _ off).symm

theorem witness65 (g : Chain.Program) (v : Checked a) (vo : Other b) :
    Comparison a b args65 original65 ram65 (wide 77) (wide 99) prior :=
  compare (t:=wide 99) v vo layout65 (by decide) separate65.1 (transport65 g) rfl rfl
    (Or.inr (by unfold Cross.Takes;decide)) ⟨rfl,rfl,rfl,rfl⟩ prior


-- Extra recognized words can extend a policy. Erasing even a single
-- successful decode in the other direction breaks the obligation.
def opaqueCode : Policy Log Outcome := {full with fetch := fun _ _ => none}

theorem decoding : Extension opaqueCode full Eq ∧ ¬ Extension full opaqueCode Eq := by
  constructor
  · constructor
    · intro _ _ _ eq;cases eq
    · rfl
    · rfl
    · intro _ _ _ _ x h;exact ⟨x,h,rfl⟩
    · intro _ _ _ _ x h;exact ⟨x,h,rfl⟩
    · intro _ _ _ x h;exact ⟨x,h,rfl⟩
    all_goals intros;intro _ eq;exact eq
  · intro h
    have bad := h.fetch 0 0xd65f03c0 (u:=.ret 30) rfl
    cases bad

theorem missingEvent : ¬ Extension full
    {full with load := fun a l => some (l.mem a,l)} Eq := by
  intro h
  have bad := h.read 100 ⟨ram,[]⟩ (u:=(1,⟨ram,[.read 100]⟩)) rfl
  have eq : [] = [Event.read 100] := congrArg (fun x => x.2.events) (Option.some.inj bad)
  cases eq

theorem truncated : ¬ Extension full
    {full with store64 := fun a v l => some (save l a (low v))} Eq := by
  intro h
  have bad := h.save 4000 0x100000000 ⟨ram,[]⟩
    (u:=save ⟨ram,[]⟩ 4000 0x100000000) rfl
  have eq : (0 : Word) = 1 := congrArg (fun x => x.mem 4004) (Option.some.inj bad)
  exact absurd eq (by decide)

def join65 (a b : Image) :=
  let k := (mark a 0 (wide 77) ⟨ram65,prior⟩).run (code a) full
  let o := orun b (mark b 0 (wide 99) ⟨ram65,[]⟩) 525
  let counts := fun l : Log => (l.mem 360,l.mem 364,l.mem 376,l.events.length)
  (k 461).isNone &&
    (capture (k 462)).map (fun (pc,l) => (pc,counts l)) == some (77,2,64,2,206) &&
    (capture o).map (fun (pc,l) => (pc,counts l)) == some (99,2,64,2,195)

end Example

end Framed
