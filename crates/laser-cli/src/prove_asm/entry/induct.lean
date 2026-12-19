-- @ref LLP 0049.017.012.000#a-cut-in-the-instruction-graph
-- Slot numbers here are logical. The ABI and the physical cut mappings
-- are used only to derive the two trees, never to drive the source fold.
def slots (i left : Word) (xs : List Word) : Inputs
  | 0 => i
  | 1 => left
  | k+2 => xs[k]?.getD 0

def widen (a high : Inputs) : Wide := fun j => high j ++ a j

theorem low_widen (a high : Inputs) : low (widen a high) = a := by
  funext j
  exact (BitVec.setWidth_append (k := 32) (x := high j) (y := a j)).trans (by simp)

structure Counted where
  initial : List E
  body : Trip
  result : E

-- @ref LLP 0049.017.012.002#consecutive-ranges-in-one-entry
-- At exhaustion give the continuation the actual carried words and
-- current memory. Outer events still prepend in the original order.
abbrev Finish := Nat → List Word → Cells → Option Answer

def Counted.answer (p : Counted) : Finish := fun i xs m =>
  some ⟨0, p.result.eval (slots (.ofNat 32 i) 0 xs) emptyInputs, m, [], []⟩

def Counted.foldWith (p : Counted) (finish : Finish) (len : Nat) : Nat → Finish
  | 0, i, xs, m => finish i xs m
  | n+1, i, xs, m =>
    let a := slots (.ofNat 32 i) (.ofNat 32 (n+1)) xs
    p.body.run (wordsAt a) len (fun _ _ _ => p.foldWith finish len n (i+1)) m emptyInputs 0

abbrev Counted.fold (p : Counted) := p.foldWith p.answer

def Counted.run (p : Counted) (lenReg : Nat) (a : Inputs) (m : Cells) :=
  let len := (a lenReg).toNat
  p.fold len len 0 (p.initial.map (wordsAt a · emptyInputs)) m

structure Cycle where
  enter : Trip
  header : Trip

-- Machine progress is obtained from the operands on each back edge.
-- Exhaustion returns none. Success on *every* input is proved below.
def Cycle.walk (c : Cycle) (len : Nat) (high : Nat → Inputs) : Nat → Next
  | 0 => fun _ _ _ _ _ => none
  | fuel+1 => fun _ i left xs m =>
    let r := widen (slots i left xs) (high fuel)
    c.header.run (machineAt r) len (c.walk len high fuel) m emptyInputs 0

def Cycle.run (c : Cycle) (lenReg : Nat) (r : Wide) (high : Nat → Inputs) (m : Cells) :=
  let len := (low r lenReg).toNat
  c.enter.run (machineAt r) len (c.walk len high (len+1)) m emptyInputs 0

def advance := E.calc .plus (.arg 0) (.lit 1)
def consume := E.calc .minus (.arg 1) (.lit 1)

def Trip.progress : Trip → Bool
  | .again i left _ d => decide (i = advance ∧ left = consume ∧ d = 0)
  | .done .. | .less .. | .span .. => false
  | .test _ y z => y.progress && z.progress
  | .read i r | .write i _ r => decide (i = .arg 0) && r.progress

def Event.atIndex : Event → Nat
  | .read i _ | .write i _ => i

-- Each observation carries its own extent proof. The premise about x
-- permits any high half and ties its W index to this particular event.
def AccessOK (len : Nat) (e : Event) : Prop :=
  e.atIndex < len ∧ ∀ (base x : BitVec 64) (count : Word), count.toNat = len →
    base.toNat + 4 * len ≤ 2^64 → (x.setWidth 32).toNat = e.atIndex →
    (base + (((x.setWidth 32).setWidth 64) <<< 2)).toNat = base.toNat + 4*e.atIndex ∧
      base.toNat + 4*e.atIndex + 4 ≤ base.toNat + 4*len

def Together (len : Nat) (x y : Option Answer) :=
  ∃ a, x = some a ∧ y = some a ∧ a.status = 0 ∧ ∀ e ∈ a.events, AccessOK len e

theorem Together.before {len x y} (e : Event) (bound : e.atIndex < len)
    (h : Together len x y) :
    Together len (x.map (Answer.before e)) (y.map (Answer.before e)) := by
  obtain ⟨a,rfl,rfl,z,ok⟩ := h
  refine ⟨a.before e,rfl,rfl,z,?_⟩
  intro v hv
  rcases List.mem_cons.mp hv with rfl | htail
  · refine ⟨bound, ?_⟩
    intro base x count eq extent idx
    subst len
    have h := address base x count extent (idx.symm ▸ bound)
    simpa only [idx] using h
  · exact ok _ htail

theorem Trip.step (t : Trip) (ok : t.progress) (a : Inputs) (len : Nat)
    (live : (a 0).toNat < len) (f g : Next)
    (go : ∀ xs m, Together len (f 0 (a 0+1) (a 1-1) xs m) (g 0 (a 0+1) (a 1-1) xs m))
    (m : Cells) (s : Inputs) (n : Nat) :
    Together len (t.run (wordsAt a) len f m s n) (t.run (wordsAt a) len g m s n) := by
  induction t generalizing m s n with
  | done | less | span => simp [progress] at ok
  | again i left vs d =>
    simp only [progress, decide_eq_true_eq] at ok
    rw [run, run, ok.1, ok.2.1, ok.2.2]
    exact go _ _
  | test v y z ih jh =>
    simp only [progress, Bool.and_eq_true] at ok
    rw [run, run]
    split
    · exact ih ok.1 _ _ _
    · exact jh ok.2 _ _ _
  | read i r ih | write i v r ih =>
    simp only [progress, Bool.and_eq_true, decide_eq_true_eq] at ok
    have bound : (wordsAt a i s).toNat < len := by rw [ok.1]; exact live
    simp only [run, ite_eq_left bound]
    exact Together.before _ bound (ih ok.2 _ _ _)

def Counted.entry (p : Counted) (l : Nat) := Trip.again (.lit 0) (.arg l) p.initial
def Counted.test (p : Counted) := Trip.test (.arg 1) (.done (.lit 0) p.result) p.body

def follows (p : Counted) (c : Cycle) (l : Nat) : Bool :=
  p.body.normed.progress && c.header.zeros && c.enter.zeros &&
  decide (c.enter.normed = (p.entry l).normed) && decide (c.header.normed = p.test.normed)

theorem inductionStep (p : Counted) (c : Cycle) (len : Nat) (high : Nat → Inputs)
    (body : p.body.normed.progress) (ht : c.header.normed = p.test.normed)
    (small : len < 2^32) (n i : Nat) (balance : i+n = len) (xs : List Word) (m : Cells) :
    Together len (p.fold len n i xs m)
      (c.walk len high (n+1) 0 (.ofNat 32 i) (.ofNat 32 n) xs m) := by
  induction n generalizing i xs m with
  | zero =>
    rw [Cycle.walk]
    dsimp only
    rw [Trip.transport _ _ _ (machineValue _), low_widen, ht,
        ← Trip.transport _ _ _ (wordValue _)]
    exact ⟨_,rfl,rfl,rfl,by simp⟩
  | succ n ih =>
    let a := slots (.ofNat 32 i) (.ofNat 32 (n+1)) xs
    have live : (a 0).toNat < len := by
      change (BitVec.ofNat 32 i).toNat < len
      rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)]
      omega
    have nz : wordsAt a (.arg 1) emptyInputs ≠ 0 := by
      change BitVec.ofNat 32 (n+1) ≠ 0
      intro eq
      have h := congrArg BitVec.toNat eq
      rw [BitVec.toNat_ofNat, Nat.mod_eq_of_lt (by omega)] at h
      change n+1 = 0 at h
      omega
    rw [Counted.fold, Counted.foldWith, Cycle.walk]
    dsimp only
    rw [Trip.transport _ _ _ (machineValue _), low_widen, ht,
        ← Trip.transport _ _ _ (wordValue _), Counted.test, Trip.run, ite_eq_right nz,
        Trip.transport _ _ _ (wordValue _), Trip.transport p.body _ _ (wordValue _)]
    apply Trip.step _ body a _ live
    intro ys cells
    have ai : a 0 + 1 = BitVec.ofNat 32 (i+1) := (BitVec.ofNat_add i 1).symm
    have al : a 1 - 1 = BitVec.ofNat 32 n := by
      change BitVec.ofNat 32 (n+1) - 1 = _
      rw [BitVec.ofNat_add]
      exact BitVec.add_sub_cancel _ _
    rw [ai, al]
    exact ih _ (by omega) ys cells

theorem allLengths (p : Counted) (c : Cycle) (l : Nat) (ok : follows p c l)
    (r : Wide) (high : Nat → Inputs) (m : Cells) :
    c.enter.fullStatus ∧ c.header.fullStatus ∧
      Together (low r l).toNat (p.run l (low r) m) (c.run l r high m) := by
  simp only [follows, Bool.and_eq_true, decide_eq_true_eq] at ok
  obtain ⟨⟨⟨⟨body, h⟩, e⟩, init⟩, test⟩ := ok
  refine ⟨c.enter.status e, c.header.status h, ?_⟩
  rw [Cycle.run, Trip.transport _ _ _ (machineValue _), init,
    ← Trip.transport _ _ _ (wordValue _), Counted.entry, Trip.run, Counted.run]
  have hlen := (low r l).isLt
  have h := inductionStep p c _ high body test hlen _ 0 (Nat.zero_add _)
    (p.initial.map (wordsAt (low r) · emptyInputs)) m
  rw [BitVec.ofNat_toNat, BitVec.setWidth_eq] at h
  exact h
