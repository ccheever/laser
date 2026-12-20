-- @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
-- One 128-bit register has four low-to-high word slots. Physical
-- write permissions apply to the entire register, including S writes.
inductive Quad where
  | address (d a i : Nat)
  | load (d a : Nat)
  | pair (d b a : Nat)
  | save (d a : Nat)
  | savePair (d b a : Nat)
  | splat (d k : Nat)
  | broadcast (d a : Nat)
  | insert (d j a : Nat)
  | extract (d a j : Nat)
  | sum (d a : Nat)
  | zero (d a : Nat)
  | accumulate (d a scalar : Nat)
  | binary (op : MathOp) (d a b : Nat)
  | clear (d a b : Nat)
  deriving DecidableEq

namespace Quad

def allowed (r : Nat) : Bool := decide (r < 8 ∨ 16 ≤ r ∧ r < 32)
def slot (r : Nat) := 128 + 4*r
def valid (s : Nat) := s < 16 || (s ≥ 128 && allowed ((s-128)/4))

-- Require equality of the whole word, including size, arrangement,
-- addressing mode and every reserved bit. Never decode a partial mask.
def decode (w : Nat) : Option Quad := do
  let d := w%32
  let a := w/32%32
  let b := w/65536%32
  let j := w/524288%4
  let pair := 32*a+d
  let triple := 65536*b+pair
  if w = 0x8b204800 + triple then
    guard (d < 16 ∧ a < 16 ∧ b < 16)
    return .address d a b
  if w = 0x0e043c00 + 524288*j + pair then
    guard (d < 16 && allowed a)
    return .extract d a j
  guard (allowed d)
  if w = 0x4f000400 + 65536*(b%8) + pair then return .splat d (32*(b%8)+a)
  if a < 16 then
    if w = 0x3dc00000 + pair then return .load d a
    if w = 0x3d800000 + pair then return .save d a
    let other := w/1024%32
    if w = 0xad000000 + 1024*other + pair then
      guard (allowed other)
      return .savePair d other a
    if w = 0xad400000 + 1024*other + pair then
      guard (allowed other && d != other)
      return .pair d other a
    if w = 0x4e040c00 + pair then return .broadcast d a
    if w = 0x4e041c00 + 524288*j + pair then return .insert d j a
  guard (allowed a)
  -- @ref LLP 0049.017.013.014#word-sources
  -- The single old lane is a word slot, distinct from all W registers.
  -- Both engines read that slot before replacing the four destinations.
  if w = 0x4e040400 + 524288*j + pair then return .broadcast d (slot a+j)
  if w = 0x4eb1b800 + pair then return .sum d a
  if w = 0x4ea09800 + pair then return .zero d a
  guard (allowed b)
  -- @ref LLP 0049.017.013.015#checked-arithmetic
  let lane := 2*(w/2048%2) + w/2097152%2
  if w = 0x6f800000 + 2048*(lane/2) + 2097152*(lane%2) + triple then
    return .accumulate d a (slot b+lane)
  if w = 0x4ea08400 + triple then return .binary .plus d a b
  if w = 0x6ea08400 + triple then return .binary .minus d a b
  if w = 0x6e201c00 + triple then return .binary .bxor d a b
  if w = 0x4e201c00 + triple then return .binary .band d a b
  if w = 0x4ea01c00 + triple then return .binary .bor d a b
  guard (w = 0x4e601c00 + triple)
  return .clear d a b

abbrev Lanes := Nat → E

def get (regs : Env) (r : Nat) : Option Lanes := do
  let i := slot r
  let x ← datum regs i
  let y ← datum regs (i+1)
  let z ← datum regs (i+2)
  let w ← datum regs (i+3)
  return fun j => match j with | 0 => x | 1 => y | 2 => z | _ => w

-- Take all inputs from one snapshot, even when d = a = Rm.
def accumulateLanes (r : Env) (d a scalar : Nat) : Option Lanes := do
  let acc ← get r d
  let xs ← get r a
  let y ← datum r scalar
  return fun j => .calc .plus (acc j) ((xs j).product y)

def set (regs : Env) (r : Nat) (v : Lanes) : Env :=
  let i := slot r
  (i,.data (v 0)) :: (i+1,.data (v 1)) :: (i+2,.data (v 2)) :: (i+3,.data (v 3)) :: regs

def mask (v : E) := E.choose v (.lit 4294967295) (.lit 0)
def clearBits (x b : E) : E :=
  if let .choose v y z := b then
    if y = .lit 4294967295 ∧ z = .lit 0 then .clip (.choose v (.lit 0) x)
    else .clip (.calc .band x (.calc .bxor b (.lit 4294967295)))
  else .clip (.calc .band x (.calc .bxor b (.lit 4294967295)))

theorem mask_eval (x : E) (a s : Inputs) :
    (mask x).eval a s = if x.eval a s = 0 then BitVec.allOnes 32 else 0 := by
  simp only [mask, E.eval]
  rfl

theorem clear_eval (x b : E) (a s : Inputs) :
    (clearBits x b).eval a s = x.eval a s &&& ~~~(b.eval a s) := by
  have ones : BitVec.ofNat 32 4294967295 = BitVec.allOnes 32 := rfl
  unfold clearBits
  split
  · split
    · rename_i h
      obtain ⟨rfl,rfl⟩ := h
      simp only [E.eval, ones]
      split
      · rw [BitVec.not_allOnes, BitVec.and_zero]
      · rw [BitVec.not_zero, BitVec.and_allOnes]
    · simp only [E.eval, operate, ones, BitVec.xor_allOnes]
  · simp only [E.eval, operate, ones, BitVec.xor_allOnes]

def block (i : E) (rest : Trip) : Trip :=
  .span i 4 (.read i (.read (.calc .plus i (.lit 1))
    (.read (.calc .plus i (.lit 2)) (.read (.calc .plus i (.lit 3)) rest))))

-- The expanded reads use the very same index snapshot and memory,
-- including when the index depends on an earlier read in this visit.
theorem block_run (i : E) (rest : Trip) (a s : Inputs) (len n : Nat) (k : Next)
    (m : Cells) (small : len < 2^32) (ready : Group.earlier n i) :
    let j := (i.eval a s).toNat
    let s1 := Group.put s n (m j)
    let s2 := Group.put s1 (n+1) (m (j+1))
    let s3 := Group.put s2 (n+2) (m (j+2))
    let s4 := Group.put s3 (n+3) (m (j+3))
    let read := fun r => Answer.before (.read r (m r))
    (block i rest).run (wordsAt a) len k m s n =
      if j + 4 ≤ len then
        ((((rest.run (wordsAt a) len k m s4 (n+4)).map (read (j+3))).map
          (read (j+2))).map (read (j+1))).map (read j)
      else none := by
  intro j s1 s2 s3 s4 read
  have e1 : i.eval a s1 = i.eval a s := Group.stable (Nat.le_refl _) _ ready _ _ _
  have e2 : i.eval a s2 = i.eval a s :=
    (Group.stable (Nat.le_add_right n 1) _ ready _ s1 _).trans e1
  have e3 : i.eval a s3 = i.eval a s :=
    (Group.stable (Nat.le_add_right n 2) _ ready _ s2 _).trans e2
  rw [block, Trip.run]
  simp only [span_iff]
  change (if j + 4 ≤ len then _ else _) = _
  split
  · have pos (x : Inputs) (eq : i.eval a x = i.eval a s) (r : Nat) (lr : r < 4) :
        (wordsAt a (.calc .plus i (.lit r)) x).toNat = j+r := by
      simp only [wordsAt, E.eval, operate, eq, BitVec.toNat_add, BitVec.toNat_ofNat]
      unfold j at *
      omega
    rw [Trip.run, show (wordsAt a i s).toNat = j from rfl, ite_eq_left (show j < len by omega)]
    erw [Trip.run, pos s1 e1 1 (by decide), ite_eq_left (show j+1 < len by omega)]
    erw [Trip.run, pos s2 e2 2 (by decide), ite_eq_left (show j+2 < len by omega)]
    erw [Trip.run, pos s3 e3 3 (by decide), ite_eq_left (show j+3 < len by omega)]
    rfl
  · rfl

def fill (s : Inputs) (n : Nat) (m : Cells) (j : Nat) :=
  let s := Group.put s n (m j)
  let s := Group.put s (n+1) (m (j+1))
  let s := Group.put s (n+2) (m (j+2))
  Group.put s (n+3) (m (j+3))

def observe (m : Cells) (j : Nat) (x : Option Answer) : Option Answer :=
  let read := fun r => Answer.before (.read r (m r))
  (((x.map (read (j+3))).map (read (j+2))).map (read (j+1))).map (read j)

def pairBlock (i : E) (rest : Trip) : Trip :=
  .span i 8 (block i (block (.calc .plus i (.lit 4)) rest))

-- Both halves use the original W index, including when a previous
-- observation supplied the index. A short second half refuses the pair.
theorem pair_run (i : E) (rest : Trip) (r : Wide) (s : Inputs) (len n : Nat) (k : Next)
    (m : Cells) (small : len < 2^32) (ready : Group.earlier n i) :
    let j := (machineAt r i s).toNat
    let half := fill s n m j
    (pairBlock i rest).run (machineAt r) len k m s n =
      if SpanOK j 8 len then
        observe m j (observe m (j+4)
          (rest.run (machineAt r) len k m (fill half (n+4) m (j+4)) (n+8)))
      else none := by
  have lowEq : machineAt r = wordsAt (low r) := by
    funext x t
    rw [machineValue, ← wordValue]
  rw [lowEq]
  intro j half
  rw [pairBlock, Trip.run]
  split
  · rename_i live
    have extent : j + 8 ≤ len := live.1
    have e : i.eval (low r) half = i.eval (low r) s := by
      unfold half fill
      dsimp only
      rw [Group.stable (Nat.le_add_right n 3) i ready,
          Group.stable (Nat.le_add_right n 2) i ready,
          Group.stable (Nat.le_add_right n 1) i ready,
          Group.stable (Nat.le_refl n) i ready]
    have pos : (E.eval (low r) half (.calc .plus i (.lit 4))).toNat = j+4 := by
      simp only [E.eval, operate, e, BitVec.toNat_add, BitVec.toNat_ofNat]
      unfold j wordsAt at *
      omega
    have later : Group.earlier (n+4) (.calc .plus i (.lit 4)) := by
      have monotone (x : E) (h : Group.earlier n x) : Group.earlier (n+4) x := by
        induction x <;> simp only [Group.earlier, Bool.and_eq_true, decide_eq_true_eq] at h ⊢ <;> grind
      simp only [Group.earlier, monotone i ready, Bool.and_self]
    rw [block_run i _ _ _ _ _ _ _ small ready]
    erw [ite_eq_left (show j + 4 ≤ len by omega)]
    erw [block_run _ rest _ half _ _ _ _ small later, pos,
      ite_eq_left (show j+4+4 ≤ len by omega)]
    rfl
  · rfl

-- @ref LLP 0049.017.012.002#independent-edits-under-a-single-loan
-- The span guard covers the complete physical instruction. No read
-- binds a new sample between the stores. The address and values
-- are snapshots of the same incoming registers for all lanes.
def writeFour (i : E) (v : Lanes) (rest : Trip) : Trip :=
  .write i (v 0) (.write (.calc .plus i (.lit 1)) (v 1)
    (.write (.calc .plus i (.lit 2)) (v 2) (.write (.calc .plus i (.lit 3)) (v 3) rest)))

def apply (writes : List Nat) (root : Nat) (permit : Bool) (regs : Env) (n : Nat)
    (next : Env → Nat → Option Trip) (op : Quad) : Option Trip := do
  let store := fun d v => do
    guard (writes.contains (32+d))
    next (set regs d v) n
  let access := fun a writing => do
    let .derived base i edit ← regs.lookup a | none
    guard (base == root && Group.small i && Group.earlier n i)
    guard (!writing || (edit && permit))
    -- Address formation captured the index expression. A load or
    -- store has no base write-back. The next W or X write kills it.
    return i
  match op with
  | .address d a i =>
    guard (writes.contains d)
    let .addr base edit ← regs.lookup a | none
    guard (base = root)
    next (assignReg regs d (.derived base (← datum regs i) edit)) n
  | .load d a =>
    guard (writes.contains (32+d))
    let i ← access a false
    let rest ← next (set regs d fun j => .sample (n+j)) (n+4)
    return block i rest
  | .pair d b a =>
    guard (writes.contains (32+d) && writes.contains (32+b) && d != b)
    let i ← access a false
    let first := set regs d fun j => .sample (n+j)
    let both := set first b fun j => .sample (n+4+j)
    let rest ← next both (n+8)
    -- Certify the entire span before the first observation. Neither
    -- four-word block can be separated by another instruction.
    return pairBlock i rest
  | .save d a =>
    let i ← access a true
    return .span i 4 (writeFour i (← get regs d) (← next regs n))
  | .savePair d b a =>
    let i ← access a true
    let tail := writeFour (.calc .plus i (.lit 4)) (← get regs b) (← next regs n)
    return .span i 8 (writeFour i (← get regs d) tail)
  | .splat d k => store d fun _ => .lit k
  | .broadcast d a =>
    let x ← datum regs a
    store d fun _ => .clip x
  | .insert d j a =>
    let x ← datum regs a
    let old ← get regs d
    store d fun k => if j = k then .clip x else old k
  | .extract d a j =>
    guard (writes.contains d)
    let x ← get regs a
    next (assignReg regs d (.data (.clip (x j)))) n
  | .sum d a =>
    let x ← get regs a
    let total := E.calc .plus (.calc .plus (x 0) (x 1)) (.calc .plus (x 2) (x 3))
    store d fun j => if j = 0 then .clip total else .lit 0
  | .zero d a =>
    let x ← get regs a
    store d fun j => mask (x j)
  | .accumulate d a scalar =>
    let v ← accumulateLanes regs d a scalar
    store d fun j => .clip (v j)
  | .binary op d a b =>
    let x ← get regs a
    let y ← get regs b
    store d fun j => .clip (.calc op (x j) (y j))
  | .clear d a b =>
    let x ← get regs a
    let y ← get regs b
    store d fun j => clearBits (x j) (y j)

end Quad
