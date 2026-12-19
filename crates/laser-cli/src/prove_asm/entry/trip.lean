-- @ref LLP 0049.017.012.000#width-and-reachability
-- A single view. Alignment and an allocation of 4*len bytes starting at
-- base are caller obligations. No high index bit participates in UXTW.
theorem address (base x : BitVec 64) (len : Word)
    (extent : base.toNat + 4 * len.toNat ≤ 2^64)
    (live : (x.setWidth 32).toNat < len.toNat) :
    let i := (x.setWidth 32).toNat
    (base + (((x.setWidth 32).setWidth 64) <<< 2)).toNat = base.toNat + 4*i ∧
      base.toNat + 4*i + 4 ≤ base.toNat + 4*len.toNat := by
  have bound := len.isLt
  simp only [BitVec.toNat_add, BitVec.toNat_shiftLeft, Nat.shiftLeft_eq,
    BitVec.toNat_setWidth] at *
  omega

-- A live word extent suffices even if a hypothetical wrapping
-- u32 comparison of the end index would have given the wrong answer.
theorem addressSpan (base x : BitVec 64) (len : Word) (count : Nat)
    (extent : base.toNat + 4*len.toNat ≤ 2^64)
    (live : (x.setWidth 32).toNat + count ≤ len.toNat) (j : Nat) (lane : j < count) :
    let i := x.setWidth 32
    let ptr := base + ((i.setWidth 64) <<< 2)
    ptr.toNat + 4*count ≤ base.toNat + 4*len.toNat ∧
    (i + BitVec.ofNat 32 j).toNat = i.toNat + j ∧
    ptr.toNat + 4*j = base.toNat + 4*(i.toNat+j) := by
  have start := (Laser.Entry.address base x len extent (by omega)).1
  have limit := len.isLt
  dsimp only
  rw [start, BitVec.toNat_add, BitVec.toNat_ofNat]
  omega

-- @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
-- Successful execution requires the full physical range. Its decision
-- reduces to one natural-number test with no constraint on high bits.
def SpanOK (i count len : Nat) : Prop :=
  i + count ≤ len ∧ ∀ (base x : BitVec 64) (size : Word),
    size.toNat = len → base.toNat + 4*len ≤ 2^64 → (x.setWidth 32).toNat = i →
    ∀ j < count,
      let ptr := base + (((x.setWidth 32).setWidth 64) <<< 2)
      ptr.toNat + 4*count ≤ base.toNat + 4*len ∧
      (x.setWidth 32 + BitVec.ofNat 32 j).toNat = i+j ∧
      ptr.toNat + 4*j = base.toNat + 4*(i+j)

theorem span_iff {i count len : Nat} : SpanOK i count len ↔ i + count ≤ len := by
  refine ⟨And.left, fun fits => ⟨fits, ?_⟩⟩
  intro base x size eq extent idx j lane
  subst len i
  exact addressSpan base x size count extent fits j lane

instance (i count len : Nat) : Decidable (SpanOK i count len) :=
  decidable_of_iff (i + count ≤ len) span_iff.symm

abbrev Cells := Nat → Word
inductive Event where
  | read (index : Nat) (v : Word)
  | write (index : Nat) (v : Word)

structure Answer where
  status : Word
  result : Word
  cells : Cells
  events : List Event
  more : List Word

def Answer.before (e : Event) (a : Answer) : Answer := {a with events := e :: a.events}

inductive Trip where
  | again (i left : E) (values : List E) (destination : Nat := 0)
  | span (i : E) (count : Nat) (rest : Trip)
  | done (status result : E) (more : List E := [])
  | read (index : E) (rest : Trip)
  | write (index v : E) (rest : Trip)
  | test (v : E) (yes no : Trip)
  | less (v : E) (k : Nat) (yes no : Trip)
  deriving DecidableEq

abbrev Next := Nat → Word → Word → List Word → Cells → Option Answer
abbrev Eval := E → Inputs → Word
def wordsAt (args : Inputs) : Eval := fun v s => v.eval args s
def machineAt (regs : Wide) : Eval := fun v s => (v.wide regs s).setWidth 32
def emptyInputs : Inputs := fun _ => 0

-- Both observations use the current memory. A sample is bound only by
-- the corresponding executed read, even after an earlier store.
def Trip.run (value : Eval) (len : Nat) (k : Next) (m : Cells) (s : Inputs)
    (n : Nat) : Trip → Option Answer
  | .again i left vs dest => k dest (value i s) (value left s) (vs.map (value · s)) m
  | .span i count rest =>
    if SpanOK (value i s).toNat count len then rest.run value len k m s n else none
  | .done status result more => some ⟨value status s, value result s, m, [], more.map (value · s)⟩
  | .test v y z =>
    if value v s = 0 then y.run value len k m s n else z.run value len k m s n
  | .less v lim y z =>
    if (value v s).toNat < lim then y.run value len k m s n else z.run value len k m s n
  | .read idx rest =>
    let i := (value idx s).toNat
    if i < len then
      (rest.run value len k m (fun j => if j = n then m i else s j) (n+1)).map
        (Answer.before (.read i (m i)))
    else none
  | .write idx v rest =>
    let i := (value idx s).toNat
    if i < len then
      (rest.run value len k (fun j => if j = i then value v s else m j) s n).map
        (Answer.before (.write i (value v s)))
    else none

def norm (e : E) := e.erase.arrange E.order

def Trip.normed : Trip → Trip
  | .again i left vs dest => .again (norm i) (norm left) (vs.map norm) dest
  | .span i count t => .span (norm i) count t.normed
  | .done st v rest => .done (norm st) (norm v) (rest.map norm)
  | .test v y z => .test (norm v) y.normed z.normed
  | .less v k y z => .less (norm v) k y.normed z.normed
  | .read i r => .read (norm i) r.normed
  | .write i v r => .write (norm i) (norm v) r.normed

theorem Trip.transport (t : Trip) (value : Eval) (args : Inputs)
    (same : ∀ e s, value e s = wordsAt args (norm e) s)
    (len : Nat) (k : Next) (m : Cells) (s : Inputs) (n : Nat) :
    t.run value len k m s n = t.normed.run (wordsAt args) len k m s n := by
  induction t generalizing m s n <;>
    simp_all only [run, normed, List.map_map, Function.comp_def]

theorem machineValue (r : Wide) (e : E) (s : Inputs) :
    machineAt r e s = wordsAt (low r) (norm e) s := by
  simp only [machineAt, wordsAt, norm, E.arrange_eval, E.narrow]

theorem wordValue (a : Inputs) (e : E) (s : Inputs) :
    wordsAt a e s = wordsAt a (norm e) s := by
  simp only [wordsAt, norm, E.arrange_eval]
  induction e <;> simp_all only [E.erase, E.eval]

def Trip.zeros : Trip → Bool
  | .done st _ _ => decide (st.erase = .lit 0)
  | .test _ y z | .less _ _ y z => y.zeros && z.zeros
  | .read _ r | .write _ _ r | .span _ _ r => r.zeros
  | .again .. => true

def Trip.fullStatus : Trip → Prop
  | .done st _ _ => ∀ regs samples, st.wide regs samples = 0
  | .test _ y z | .less _ _ y z => y.fullStatus ∧ z.fullStatus
  | .read _ r | .write _ _ r | .span _ _ r => r.fullStatus
  | .again .. => True

theorem Trip.status (t : Trip) (h : t.zeros) : t.fullStatus := by
  induction t <;> simp_all only [zeros, fullStatus, decide_eq_true_eq, Bool.and_eq_true]
  · exact E.fullZero _ h
  all_goals exact ⟨trivial, trivial⟩
