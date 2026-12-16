-- @ref LLP 0047.001#revision — proposed words only. The model projects
-- out dead flags and (on rejection) a dead counter. No memory op in
-- this window. A successful fallthrough carries a checked index.
import Std

namespace Alternatives

inductive Exit where
  | invalid
  | next (count : BitVec 64)
  | done (count : BitVec 64)
  deriving DecidableEq, Repr

-- The immediate of each conditional branch is signed and scaled by 4.
-- Only compare a branch to the intended label within range.
def target (pc toPC base : Nat) : Nat :=
  base + (((toPC + 2^21 - pc) / 4) % 2^19) * 32

structure Block where
  reg : Nat
  step : Nat
  again : Nat
  done : Nat

def solver : Block := ⟨8, 2, 196, 224⟩
def joinLoop : Block := ⟨5, 1, 4, 104⟩

-- W12 and W7 are read only. Each modelled subtract has fixed X
-- operands, both the counter. The flags available to branches are C,Z.
inductive Op where
  | cmp | sub | subs | hs | ne | cbnz | bad
  deriving DecidableEq, Repr

def decode (b : Block) (pc w : Nat) : Op :=
  let imm := b.step * 1024 + 33*b.reg
  if w == 0x6b07019f then .cmp
  else if w == 0xd1000000 + imm then .sub
  else if w == 0xf1000000 + imm then .subs
  else if w == target pc 564 0x54000002 then .hs
  else if w == target pc b.again 0x54000001 then .ne
  else if w == target pc b.again (0xb5000000 + b.reg) then .cbnz
  else .bad

def program (b : Block) (pc : Nat) : List Nat → List Op
  | [] => if pc == b.done then [] else [.bad]
  | w :: tail => decode b pc w :: program b (pc+4) tail

def run (k : BitVec 64) (idx cap : BitVec 32) (n : BitVec 64)
    (c z : Bool) (ops : List Op) : Option Exit :=
  match ops with
  | [] => some (.done n)
  | .bad :: _ => none
  | .cmp :: t => run k idx cap n (decide (cap ≤ idx)) (idx == cap) t
  | .sub :: t => run k idx cap (n-k) c z t
  | .subs :: t => run k idx cap (n-k) (decide (k ≤ n)) (n-k == 0) t
  | .hs :: t => if c then some .invalid else run k idx cap n c z t
  | .ne :: t => if z then run k idx cap n c z t else some (.next n)
  | .cbnz :: t => if n == 0 then run k idx cap n c z t else some (.next n)

def execute (b : Block) (pc : Nat) (idx cap : BitVec 32)
    (n : BitVec 64) (c z : Bool) (ws : List Nat) :=
  run (BitVec.ofNat 64 b.step) idx cap n c z (program b pc ws)

def countExit (n : BitVec 64) : Option Exit :=
  if n == 0 then some (.done n) else some (.next n)

def edge (idx cap : BitVec 32) (n : BitVec 64) : Option Exit :=
  if decide (cap ≤ idx) then some .invalid else countExit (n-2)

def Correct (ws : List Nat) : Prop :=
  ∀ idx cap n c z, execute solver 208 idx cap n c z ws = edge idx cap n

def Countdown (ws : List Nat) : Prop :=
  ∀ n c z, execute joinLoop 96 0 0 n c z ws = countExit (n-1)

-- The unchanged low-bit tests and shape checks are premises.
-- Link the surviving index to the 32-byte read at +588, assuming the
-- same index is reloaded and the view length still equals cap.
theorem room {ws : List Nat} (ok : Correct ws) (idx cap : BitVec 32)
    (n : BitVec 64) (c z : Bool) (a : idx.toNat % 4 = 0)
    (b : cap.toNat % 4 = 0)
    (pass : execute solver 208 idx cap n c z ws ≠ some .invalid) :
    8 * idx.toNat + 32 ≤ 8 * cap.toNat := by
  rw [ok] at pass
  have lt : ¬cap ≤ idx := by
    intro h
    simp [edge,h] at pass
  change ¬cap.toNat ≤ idx.toNat at lt
  omega

-- @ref LLP 0047.008#revision — normal kill precedes exceptional merge.
-- One exceptional contribution, projected to any chosen bit.
def transfer {w : Nat} (a b kill ex mask useBits : BitVec w) :=
  let after := ((a ||| b) &&& ~~~kill) ||| (ex &&& ~~~mask)
  (after, after ||| useBits)

theorem project {w : Nat} (a b k e mask u : BitVec w) (i : Nat) (h : i < w) :
    let (after, incoming) := transfer a b k e mask u
    let out := ((a[i] || b[i]) && !k[i]) || (e[i] && !mask[i])
    after[i] = out ∧ incoming[i] = (out || u[i]) := by
  simp [transfer]

theorem absent {w : Nat} (a b k e mask u : BitVec w) (i : Nat) (h : i < w)
    (ha : a[i] = false) (hb : b[i] = false) (he : e[i] = false)
    (hu : u[i] = false) :
    (transfer a b k e mask u).1[i] = false ∧
    (transfer a b k e mask u).2[i] = false := by
  have t := project a b k e mask u i h
  simpa [ha,hb,he,hu] using t

theorem first (after useBit : Bool) :
    ((after != false) || useBit) = (after || useBit) := by
  cases after <;> rfl

-- @ref LLP 0047.000#revision — number rows in order of processing.
-- Reads at the same or later rank see the previous state. A step may
-- use both ordinary and exceptional targets, but only its declared deps.
-- The claim is about the two output columns, not a fuel debit.
def readAt {α : Type} (i : Nat) (old current : Nat → α) (j : Nat) :=
  if j < i then current j else old j

theorem confirmation {α β : Type} (rows : Nat) (deps : Nat → Nat → Prop)
    (step : Nat → (Nat → α) → α × β)
    (locality : ∀ i f g, (∀ j, deps i j → f j = g j) → step i f = step i g)
    (old : Nat → α) (first second : Nat → α × β)
    (p : ∀ i, i < rows → first i = step i (readAt i old (fun j => (first j).1)))
    (q : ∀ i, i < rows → second i =
      step i (readAt i (fun j => (first j).1) (fun j => (second j).1)))
    (stable : ∀ i, i < rows → ∀ j, deps i j → i ≤ j → old j = (first j).1) :
    ∀ i, i < rows → first i = second i := by
  intro i
  induction i using Nat.strongRecOn with
  | ind i ih =>
    intro hi
    rw [p i hi, q i hi]
    apply locality
    intro j dep
    by_cases h : j < i
    · simp [readAt, h, ih j h (Nat.lt_trans h hi)]
    · simp [readAt, h, stable i hi j dep (Nat.le_of_not_gt h)]

-- Changed after hidden by a permanently set use. Handler-only bit
-- survives a normal kill. A wrapped register index would clear bit 5.
example : (false || true) = (true || true) ∧ false ≠ true := by decide
example : transfer 0#1 0#1 1#1 1#1 0#1 0#1 = (1#1, 1#1) := by decide

example : 261 / 64 ≠ 0 ∧ (261 / 64) % 4 = 0 ∧ 261 % 64 = 5 := by decide

end Alternatives
