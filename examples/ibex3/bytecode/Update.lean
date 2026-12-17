import BlockStep

-- @ref LLP 0047.010.002#revision — the portable relation is a
-- function of the two words of each half, independently of the schedule.
namespace Update
open BlockStep

def combine (f : Word → Word → Word) (x y : Pair) : Pair :=
  ((f x.1.1 y.1.1, f x.1.2 y.1.2), f x.2.1 y.2.1, f x.2.2 y.2.2)
def union := combine (· ||| ·)
def minus := combine (fun x y => x &&& ~~~y)
def diff := combine (· ^^^ ·)

structure View where
  memory : Mem
  after : Nat
  incoming : Nat
  uses : Pair
  change : Pair
  first : Bool

def View.previous (r : View) := readPair r.memory (r.after/8)
def View.consistent (r : View) :=
  readPair r.memory (r.incoming/8) = union r.previous r.uses

def View.separated (r : View) :=
  r.after/8 + 4 ≤ r.incoming/8 ∨ r.incoming/8 + 4 ≤ r.after/8

def View.write (r : View) (out : Pair) : Mem :=
  writePair (writePair r.memory (r.after/8) out) (r.incoming/8) (union out r.uses)

theorem across {i j : Nat} (h : i+4 ≤ j ∨ j+4 ≤ i) (m r) :
    readPair (writePair m i r) j = readPair m j := by
  unfold readPair
  rw [outside (i:=i) (j:=j) (by omega), outside (i:=i) (j:=j+1) (by omega),
      outside (i:=i) (j:=j+2) (by omega), outside (i:=i) (j:=j+3) (by omega)]

theorem establishes (r : View) (out : Pair) (disjoint : r.separated) :
    readPair (r.write out) (r.after/8) = out ∧
    { r with memory := r.write out }.consistent := by
  have a : readPair (r.write out) (r.after/8) = out := by
    unfold View.write
    rw [across (Or.symm disjoint),read_write]
  refine ⟨a,?_⟩
  change readPair (r.write out) (r.incoming/8) = union (readPair (r.write out) (r.after/8)) r.uses
  rw [a,View.write,read_write]

theorem stays (r : View) (out : Pair) (i : Nat)
    (a : r.after/8+4 ≤ i ∨ i+4 ≤ r.after/8)
    (b : r.incoming/8+4 ≤ i ∨ i+4 ≤ r.incoming/8) :
    readPair (r.write out) i = readPair r.memory i := by
  unfold View.write
  rw [across b,across a]

-- If another row changes between visits, it preserves this row's
-- invariant whenever neither pair of destinations overlaps it.
def apart (r : View) (i : Nat) :=
  (r.after/8+4 ≤ i ∨ i+4 ≤ r.after/8) ∧
  (r.incoming/8+4 ≤ i ∨ i+4 ≤ r.incoming/8)

theorem preserves (r other : View) (out : Pair) (sameMemory : other.memory = r.memory)
    (a : apart other (r.after/8)) (b : apart other (r.incoming/8))
    (consistent : r.consistent) : {r with memory := other.write out}.consistent := by
  change readPair (other.write out) (r.incoming/8) =
    union (readPair (other.write out) (r.after/8)) r.uses
  rw [stays other out _ a.1 a.2, stays other out _ b.1 b.2, sameMemory]
  exact consistent

theorem idle (r : View) (consistent : r.consistent) :
    r.write r.previous = r.memory := by
  unfold View.write
  rw [← consistent,View.previous,unchanged,unchanged]

-- The entry map is an explicit premise about the real caller. Addresses
-- are byte positions. The index counts 64-bit words, four per row.
def view (s : State) : View :=
  ⟨s.mem, (addIndex (s.x 5) (s.x 8) 3).toNat, (addIndex (s.x 4) (s.x 8) 3).toNat,
   (s.v 6,s.v 7), (s.v 2,s.v 3), s.x 10 == 1⟩

def row (s : State) := (s.v 16,s.v 17)
-- @ref LLP 0047.010.003#revision — one pair at both boundaries.
def carryRegisters : Nat × Nat := (0,1)
def carry (s : State) := (s.v carryRegisters.1,s.v carryRegisters.2)
def masks (s : State) := (s.v 4,s.v 5)
-- In addition to the private scalar convention, preserve the low
-- half of every callee-saved vector register, including dead values.
def live (s : State) :=
  [0,1,2,3,4,5,6,7,8,10,15].map s.x ++
  [8,9,10,11,12,13,14,15].map (fun i => (s.v i).1)

structure Result where
  memory : Mem
  nextRow : Pair
  changed : Pair
  saved : List Word

def finish (r : View) (out : Pair) (saved : List Word) : Result :=
  ⟨r.write out, union out r.uses, union r.change (diff r.previous out), saved⟩

-- Traces are a separate projection. Equality on Result does not require
-- idempotent stores to happen.
abbrev Trace := List (Nat × Pair)
abbrev Exit := Nat × Result × Trace × Bool

def observe (to : Nat × State) : Exit :=
  let s := to.2
  (to.1, ⟨s.mem,carry s,(s.v 2,s.v 3),live s⟩, s.stores, s.valid)

def valid (ok : Bool) (addr : Nat) := ok && addr%8 == 0 && addr+32 ≤ 2^64

def effect (s : State) (out : Pair) (stop : Nat) (store : Bool) : Exit :=
  let r := view s
  let ok := valid s.valid r.after
  let t := finish r out (live s)
  if store then
    (stop, t, (r.incoming,t.nextRow)::(r.after,out)::s.stores,
     valid (valid ok r.after) r.incoming)
  else
    (stop, {t with memory := r.memory}, s.stores, ok)

def value (ws : List Nat) (n pc : Nat) (s : State) :=
  (run ws n pc s).map observe

def endState (ws : List Nat) (n pc : Nat) (s : State) :=
  ((run ws n pc s).getD (pc,s)).2

def low (s : State) :=
  let d := diff (view s).previous (row s)
  d.1.1 ||| d.2.1

def high (s : State) :=
  let d := diff (view s).previous (row s)
  d.1.2 ||| d.2.2

end Update

namespace Update
open BlockStep

theorem same (s : State) : low s = 0 ∧ high s = 0 ↔ (view s).previous = row s := by
  have bit (x y : Word) : (x ||| y = 0) ↔ x = 0 ∧ y = 0 := BitVec.or_eq_zero_iff
  have xx (x y : Word) : (x ^^^ y = 0) ↔ x = y := BitVec.xor_eq_zero_iff
  simp only [low, high, diff, combine, bit, xx, Prod.ext_iff]
  exact ⟨fun ⟨⟨a,b⟩,c,d⟩ => ⟨⟨a,c⟩,b,d⟩,fun ⟨⟨a,b⟩,c,d⟩ => ⟨⟨a,c⟩,b,d⟩⟩

theorem pass (x : Word) : (x - 1 == 0) = (x == 1) := by
  rw [Bool.eq_iff_iff,beq_iff_eq,beq_iff_eq]
  constructor
  · intro h
    have t := congrArg BitVec.toNat h
    simp [BitVec.toNat_sub] at t
    apply BitVec.eq_of_toNat_eq
    have := x.isLt
    simp
    omega
  · intro h
    subst x
    decide

def writes (s : State) (conditional : Bool) (out : Pair) :=
  !conditional || (view s).first || decide ((view s).previous ≠ out)

def Reaches (ws : List Nat) (pc : Nat) (s : State) (exit : Exit) :=
  ∃ n, value ws n pc s = some exit

theorem enter {ws i s j t n e}
    (a : run ws n i s = some (j,t)) (b : Reaches ws j t e) :
    Reaches ws i s e := by
  obtain ⟨m,h⟩ := b
  obtain ⟨⟨k,u⟩,rfl',h'⟩ := Option.map_eq_some_iff.mp h
  exact ⟨n+m,Option.map_eq_some_iff.mpr ⟨_,chain a rfl',h'⟩⟩

-- Unlike a store trace alone, this tests values and the carried result
-- of a row for arbitrary register contents, including the live mask.
def Transition (ws : List Nat) (pc stop : Nat) (conditional : Bool) :=
  ∀ s, Reaches ws pc s (effect s (row s) stop (writes s conditional (row s)))

theorem denseStep {ws pc stop}
    (computed : ∀ s, value ws 11 pc s = some (effect s (row s) stop true)) :
    Transition ws pc stop false := fun s => ⟨11,computed s⟩

-- Split only at data-dependent branches. A path is usable only when
-- the machine interpreter actually reaches that PC with that state.
def Branches (ws : List Nat) (pc : Nat) (suppress : Bool) :=
  ∀ s : State,
    let t := endState ws 12 pc s
    let u := endState ws 2 (pc+12) t
    let v := endState ws 2 (pc+14) u
    let save := pc+16
    let stop := pc+18
    run ws 12 pc s = some ((if low s == 0 then pc+12 else save),t) ∧
    run ws 2 (pc+12) t = some ((if high s == 0 then pc+14 else save),u) ∧
    run ws 2 (pc+14) u = some ((if s.x 10 - 1 == 0 then save else if suppress then stop else save),v) ∧
    value ws 2 save t = some (effect s (row s) stop true) ∧
    value ws 2 save u = some (effect s (row s) stop true) ∧
    value ws 2 save v = some (effect s (row s) stop true) ∧
    observe (stop,v) = effect s (row s) stop false

theorem conditionalStep {ws pc suppress} (paths : Branches ws pc suppress) :
    Transition ws pc (pc+18) suppress := by
  intro s
  obtain ⟨h,k,l,a,b,c,d⟩ := paths s
  by_cases lo : low s = 0
  · rw [ite_eq_left (beq_iff_eq.mpr lo)] at h
    apply enter h
    by_cases hi : high s = 0
    · rw [ite_eq_left (beq_iff_eq.mpr hi)] at k
      apply enter k
      have equal := (same s).mp ⟨lo,hi⟩
      have w : writes s suppress (row s) = (!suppress || (s.x 10 == 1)) := by
        rw [writes,equal]
        change (!suppress || (s.x 10 == 1) || decide (row s ≠ row s)) = _
        simp
      rw [w]
      rw [pass] at l
      cases e : (s.x 10 == 1) <;> rw [e] at l <;> apply enter l
      · cases suppress
        · exact ⟨2,c⟩
        · exact ⟨0, congrArg some d⟩
      · rw [Bool.or_true]
        exact ⟨2,c⟩
    · rw [ite_eq_right (by simpa using hi)] at k
      have ne : (view s).previous ≠ row s := fun eq => hi ((same s).mpr eq).2
      rw [writes,decide_eq_true ne,Bool.or_true]
      exact enter k ⟨2,b⟩
  · rw [ite_eq_right (by simpa using lo)] at h
    have ne : (view s).previous ≠ row s := fun eq => lo ((same s).mpr eq).1
    rw [writes,decide_eq_true ne,Bool.or_true]
    exact enter h ⟨2,a⟩

end Update

namespace Update
open BlockStep

-- Relate the two effective addresses to the physical base bytes and
-- logical word index. No wrap in the shift or in the addition.
def Fits (base offset : Word) :=
  base.toNat % 8 = 0 ∧ base.toNat + offset.toNat * 8 + 32 ≤ 2^64

theorem address {b i : Word} (h : Fits b i) :
    (addIndex b i 3).toNat = b.toNat + i.toNat * 8 := by
  unfold Fits at h
  rw [addIndex, BitVec.toNat_add, BitVec.toNat_shiftLeft, Nat.shiftLeft_eq]
  have a : i.toNat * 2^3 < 2^64 := by omega
  rw [Nat.mod_eq_of_lt a,Nat.mod_eq_of_lt (by omega)]

def Ready (s : State) (store : Bool) :=
  s.valid ∧ (s.x 8).toNat % 4 = 0 ∧ Fits (s.x 5) (s.x 8) ∧ Fits (s.x 4) (s.x 8) ∧
  (view s).separated ∧ (store = false → (view s).consistent)

theorem ok {b i : Word} (h : Fits b i) : valid true (addIndex b i 3).toNat := by
  rw [address h]
  unfold Fits at h
  simp [valid,h.1,h.2]

def trace (s : State) (out : Pair) (c : Bool) : Trace :=
  let r := view s
  if writes s c out then
    (r.incoming,union out r.uses)::(r.after,out)::s.stores
  else s.stores

-- A single memory postcondition for the two schedules. The trace may
-- vary. The consistency premise is used only for an omitted store.
theorem commits {ws pc stop c} (machine : Transition ws pc stop c)
    (s : State) (ready : Ready s (writes s c (row s))) :
    Reaches ws pc s (stop,finish (view s) (row s) (live s),trace s (row s) c,true) := by
  obtain ⟨v,_,after,inc,_,preserved⟩ := ready
  have a : valid true (view s).after := ok after
  have b : valid true (view s).incoming := ok inc
  have h := machine s
  unfold trace
  dsimp only
  cases e : writes s c (row s) <;> rw [e] at h
  · have eq : (view s).previous = row s := by
      simp [writes] at e
      exact e.2
    have id : (view s).write (row s) = s.mem := by
      rw [← eq]
      exact idle _ (preserved e)
    simp only [effect, v, a, Bool.false_eq_true, ↓reduceIte,finish,id] at h ⊢
    exact h
  · simp only [effect,v,a,b,↓reduceIte] at h ⊢
    exact h

def normalOut (s : State) := minus (carry s) (masks s)
def empty (s : State) := (s.x 13).setWidth 32 == (s.x 14).setWidth 32

def masked (s : State) : State :=
  let m := normalOut s
  {s with v := set (set s.v 16 m.1) 17 m.2, zero := empty s}

def Dispatch (ws : List Nat) (entry pc handler : Nat) :=
  ∀ s, run ws 4 entry s = some ((if empty s then pc else handler),masked s)

def Normal (ws : List Nat) (entry stop handler : Nat) (c : Bool) :=
  ∀ s, Ready s (writes s c (normalOut s)) →
    (empty s → Reaches ws entry s
      (stop,finish (view s) (normalOut s) (live s),trace s (normalOut s) c,true)) ∧
    (empty s = false → run ws 4 entry s = some (handler,masked s))

theorem normal {ws entry pc stop handler c} (dispatch : Dispatch ws entry pc handler)
    (machine : Transition ws pc stop c) : Normal ws entry stop handler c := by
  intro s ready
  have h := dispatch s
  constructor
  · intro noEdges
    rw [ite_eq_left noEdges] at h
    exact enter h (commits machine (masked s) ready)
  · intro edges
    simpa only [edges, Bool.false_eq_true, ↓reduceIte] using h

end Update

namespace Update
open BlockStep

-- The last handler contributes its masked input before either store.
def exceptOut (s : State) :=
  union (row s) (minus (s.v 20,s.v 21) (s.v 22,s.v 23))

def merged (s : State) : State :=
  let m := minus (s.v 20,s.v 21) (s.v 22,s.v 23)
  let out := exceptOut s
  let v := set (set (set (set s.v 20 m.1) 21 m.2) 16 out.1) 17 out.2
  {s with v, zero := empty s}

def Merge (ws : List Nat) (join handler pc : Nat) :=
  (∀ s, run ws 6 join s = some ((if empty s then join+6 else handler),merged s)) ∧
  (∀ s, run ws 1 (join+6) s = some (pc,s))

def Handled (ws : List Nat) (join handler stop : Nat) (c : Bool) :=
  ∀ s, Ready s (writes s c (exceptOut s)) →
    (empty s → Reaches ws join s
      (stop,finish (view s) (exceptOut s) (live s),trace s (exceptOut s) c,true)) ∧
    (empty s = false → run ws 6 join s = some (handler,merged s))

theorem handled {ws join handler pc stop c} (dispatch : Merge ws join handler pc)
    (machine : Transition ws pc stop c) : Handled ws join handler stop c := by
  intro s ready
  have h := dispatch.1 s
  constructor
  · intro last
    rw [ite_eq_left last] at h
    exact enter (chain h (dispatch.2 _)) (commits machine (merged s) ready)
  · intro more
    simpa only [more, Bool.false_eq_true, ↓reduceIte] using h

def fetched (s : State) (a : Word) : State :=
  let input := readPair s.mem (a.toNat / 8)
  {s with
    v := set (set s.v 20 input.1) 21 input.2
    x := set s.x 9 a
    valid := valid s.valid a.toNat}

def Fetch (ws : List Nat) (pc : Nat) := ∀ s,
  run ws 2 pc s = some (pc+2, fetched s (addIndex (s.x 4) (s.x 11) 3))

theorem selfRead {ws pc} (fetch : Fetch ws pc) (s : State)
    (sameRow : s.x 11 = s.x 8) (validS : s.valid) (fits : Fits (s.x 4) (s.x 8)) :
    ∃ t, run ws 2 pc s = some (pc+2,t) ∧ t.valid ∧ t.mem = s.mem ∧
       (t.v 20,t.v 21) = readPair s.mem ((s.x 4).toNat/8 + (s.x 8).toNat) := by
  have h := fetch s
  rw [sameRow] at h
  refine ⟨_, h, ?_, rfl, ?_⟩
  · change valid s.valid (addIndex (s.x 4) (s.x 8) 3).toNat
    rw [validS]
    exact ok fits
  · have e : (addIndex (s.x 4) (s.x 8) 3).toNat/8 =
        (s.x 4).toNat/8 + (s.x 8).toNat := by rw [address fits]; omega
    rw [← e]
    rfl

end Update
