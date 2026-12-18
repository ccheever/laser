-- @ref LLP 0049.019.004#carry-a-prefix-through-an-edit
import Source
import Effects
namespace Line.Edit
open Search Laser.Portable

def imageBytes := Laser.Dispatch.words.length * 4
theorem size : imageBytes = 540 := by rw [imageBytes,checkedImage.length]

-- Independent new advances. The old prefix need not predict what
-- follows it. Addresses are bytes, memories are aligned u32 cells.
structure Batch (i : Input) where
  src : Nat
  len : Nat
  adv : Series
  limit : Nat
  len32 : len < 4294967296
  limit32 : limit < 4294967296
  align : src % 4 = 0
  extent : src + 4*len < 18446744073709551616
  -- The 135-word search image and result slot are live across the edit.
  codeLine : i.base + 4*i.cap ≤ i.env.origin ∨ i.env.origin + imageBytes ≤ i.base
  codeInput : src + 4*len ≤ i.env.origin ∨ i.env.origin + imageBytes ≤ src
  codeSlot : i.env.output + 4 ≤ i.env.origin ∨ i.env.origin + imageBytes ≤ i.env.output
  slot : src + 4*len ≤ i.env.output ∨ i.env.output + 4 ≤ src
  separate : src + 4*len ≤ i.base ∨ i.base + 4*i.cap ≤ src

variable {i : Input} (b : Batch i)

def Batch.loaded (m : Memory) := ∀ j, j < b.len →
  m (b.src + 4*j) = some (b.adv j) ∧ b.adv j < 4294967296

theorem Batch.keep {m : Memory} (h : b.loaded m) {j} (room : j < i.cap) (x) :
    b.loaded (update m (i.ptr j) x) := by
  intro k hk
  have := b.separate
  rw [update, ite_eq_right (show b.src + 4*k ≠ i.ptr j by unfold Input.ptr; omega)]
  exact h k hk

def Batch.stream : Series := fun j => if j < i.n then i.a j else b.adv (j-i.n)
def Batch.ends := total b.stream
def Batch.width (k : Nat) := b.ends (i.n+k)

theorem Batch.old (v : Ready i) {j} (h : j ≤ i.n) : b.ends j = i.e j := by
  rw [v.sorted j h]
  unfold ends
  induction j with
  | zero => rfl
  | succ j ih =>
    rw [total, total, ih (by omega), show b.stream j = i.a j from ite_eq_left h]

theorem Batch.step (k) : b.width (k+1) = b.width k + b.adv k := by
  simp [width, ends, total, stream, show ¬i.n+k < i.n by omega]

def pack (count width : Nat) := (longWord (count * 4294967296)) ||| width

theorem unpack {n w : Nat} (hn : n ≤ 1048576) (hw : w < 4294967296) :
    pack n w / 4294967296 = n ∧ word (pack n w) = w ∧ pack n w < 18446744073709551615 := by
  unfold pack longWord word
  rw [Nat.mod_eq_of_lt (show n*4294967296 < 18446744073709551616 by omega),
    Nat.mul_comm, ← Nat.two_pow_add_eq_or_of_lt (i:=32) hw]
  change (4294967296*n+w)/4294967296 = n ∧ (4294967296*n+w)%4294967296 = w ∧ _
  omega

-- A positive extension must fit. Zero always preserves the old width,
-- including when a later call imposes a smaller limit.
structure Best (k : Nat) : Prop where
  available : k ≤ b.len
  space : i.n+k ≤ i.cap
  narrow : b.width k < 4294967296
  allowed : k = 0 ∨ b.width k ≤ b.limit
  maximal : ∀ j, k < j → j ≤ b.len → i.n+j ≤ i.cap → b.limit < b.width j

def Batch.trace (b : Batch i) (k : Nat) : Nat → Outcome
  | 0 => .value (pack (i.n+k) (b.width k))
  | n+1 => .wrote (i.ptr (i.n+k)) (b.width (k+1)) (b.trace (k+1) n)

theorem Batch.result (k n : Nat) :
    (b.trace k n).answer = some (pack (i.n+(k+n)) (b.width (k+n))) := by
  induction n generalizing k with
  | zero => rfl
  | succ n ih => rw [trace, Outcome.answer, ih, Nat.add_right_comm k 1 n, Nat.add_assoc]

end Line.Edit
