-- @ref LLP 0049.017.013.015#delayed-stores
-- A local contract on word indices. The instruction decoder, the source
-- producing fresh values and the caller supplying the views are separate.
namespace Slide

variable {α : Type} {p d w n : Nat} {mem saved want fresh src : Nat → α}

def write (mem data : Nat → α) (start count : Nat) (i : Nat) : α :=
  if start ≤ i ∧ i < start + count then data (i-start) else mem i

def pending (mem saved want : Nat → α) (p d w : Nat) : Prop :=
  (∀ i, i < p-d → mem i = want i) ∧
  (∀ j, j < w → saved j = want (p-w+j))

-- The last d words of the old high half, followed by 2w-d new words.
def shifted (saved fresh : Nat → α) (d w j : Nat) : α :=
  if j < d then saved (w-d+j) else fresh (j-d)

-- Seed from the last vector of an already written prefix.
theorem seed (prefix_ok : w ≤ p) (done : ∀ i, i < p → mem i = want i) :
    pending mem (fun j => mem (p-w+j)) want p d w := by
  constructor
  · intro i h
    exact done i (by omega)
  · intro j h
    exact done _ (by omega)

-- One EXT at a whole-lane offset w-d. Use two adjacent pairs to
-- assemble the single shifted store, independent of element contents.
def extract (left right : Nat → α) (w offset j : Nat) : α :=
  if offset+j < w then left (offset+j) else right (offset+j-w)

theorem pair (lag : 0 < d ∧ d < w) (j : Nat) (_lane : j < w+w) :
    w-d < w ∧
    (if j < w then extract saved fresh w (w-d) j
     else extract fresh (fun k => fresh (w+k)) w (w-d) (j-w)) =
      shifted saved fresh d w j := by
  refine ⟨by omega, ?_⟩
  unfold shifted extract
  split <;> split <;> split <;> try omega
  all_goals first | rfl | (dsimp only; congr 1; omega) | (congr 1; omega)

theorem step (prefix_ok : w ≤ p) (lag : d ≤ w) (room : p+w+w ≤ n)
    (before : pending mem saved want p d w)
    (block : ∀ j, j < w+w → fresh j = want (p+j)) :
    let next := write mem (shifted saved fresh d w) (p-d) (w+w)
    p-d+(w+w) ≤ n ∧
    pending next (fun j => fresh (w+j)) want (p+w+w) d w ∧
    ∀ i, p+w+w-d ≤ i → next i = mem i := by
  dsimp only
  refine ⟨by omega, ⟨?_, ?_⟩, ?_⟩
  · intro i hi
    unfold write
    split
    · unfold shifted
      split
      · rw [before.2 _ (by omega)]
        congr 1
        omega
      · rw [block _ (by omega)]
        congr 1
        omega
    · exact before.1 i (by omega)
  · intro j hj
    dsimp only
    rw [block _ (by omega)]
    congr 1
    omega
  · intro i hi
    unfold write
    split
    · omega
    · rfl

-- A read of the next block still sees the original input. Cells in
-- the gap [p-d,p) can differ from both the input and the final values.
def unread (mem src : Nat → α) (p n : Nat) : Prop :=
  ∀ i, p ≤ i → i < n → mem i = src i

theorem advance (prefix_ok : w ≤ p) (lag : d ≤ w) (room : p+w+w ≤ n)
    (before : pending mem saved want p d w) (rest : unread mem src p n)
    (block : ∀ j, j < w+w → fresh j = want (p+j)) :
    let next := write mem (shifted saved fresh d w) (p-d) (w+w)
    (∀ j, j < w+w → mem (p+j) = src (p+j)) ∧
    pending next (fun j => fresh (w+j)) want (p+w+w) d w ∧
    unread next src (p+w+w) n := by
  have ⟨_,keep,frame⟩ := step prefix_ok lag room before block
  refine ⟨?_, keep, ?_⟩
  · intro j hj
    exact rest _ (by omega) (by omega)
  · intro i lo hi
    exact (frame i (by omega)).trans (rest i (by omega) hi)

-- The last store rewrites some earlier words with their existing values.
theorem flush (prefix_ok : w ≤ p) (lag : d ≤ w) (room : p ≤ n)
    (before : pending mem saved want p d w) :
    p-w+w ≤ n ∧ ∀ i, write mem saved (p-w) w i =
      if i < p then want i else mem i := by
  refine ⟨by omega, ?_⟩
  intro i
  unfold write
  split
  · rw [before.2 _ (by omega), ite_eq_left (by omega)]
    congr 1
    omega
  · split
    · exact before.1 i (by omega)
    · rfl

-- Inputs x and y are word indices. Equal residues use the ordinary
-- path. For unequal residues the peel both aligns y and yields a
-- legal EXT immediate for x. This assumes the decoded dispatch split.
theorem dispatch (x y n : Nat) (different : x%4 ≠ y%4) (large : 15 ≤ n) :
    let p := 4 + (4-y%4)%4
    let d := (x+p)%4
    4 ≤ p ∧ p+8 ≤ n ∧ (y+p)%4 = 0 ∧ 0 < d ∧ d < 4 ∧
    (16-4*d = 4 ∨ 16-4*d = 8 ∨ 16-4*d = 12) := by
  dsimp only
  omega

-- A pointer with word index b+p can round down to a four-word boundary.
-- After a full pair of vectors the same lag and base still work.
theorem aligned (b p : Nat) (prefix_ok : 4 ≤ p) :
    let d := (b+p)%4
    d < 4 ∧ b+(p-d) = (b+p)/4*4 ∧
    (b+p+8)%4 = d ∧ b+(p-d)+8 = (b+p+8)/4*4 := by
  dsimp only
  omega

-- A stream of eight-element blocks. Updates read the current array.
-- They can use a separate immutable input through the index. Every exit
-- writes back the most recently saved high half.
def run (f : Nat → α → α) (d : Nat) :
    Nat → Nat → (Nat → α) → (Nat → α) → Nat → α
  | 0, p, mem, saved => write mem saved (p-4) 4
  | k+1, p, mem, saved =>
    let fresh := fun j => f (p+j) (mem (p+j))
    run f d k (p+8) (write mem (shifted saved fresh d 4) (p-d) 8)
      (fun j => fresh (4+j))

theorem run_ok (f : Nat → α → α) (k : Nat) (prefix_ok : 4 ≤ p)
    (lag : 0 < d ∧ d < 4) (room : p+8*k ≤ n)
    (before : pending mem saved (fun i => f i (src i)) p d 4)
    (rest : unread mem src p n) (i : Nat) (hi : i < n) :
    run f d k p mem saved i =
      if i < p+8*k then f i (src i) else src i := by
  induction k generalizing p mem saved with
  | zero =>
    have h := (flush (n := n) prefix_ok (by omega) (by omega) before).2 i
    simp only [run,Nat.mul_zero,Nat.add_zero]
    rw [h]
    split
    · rfl
    · exact rest i (by omega) hi
  | succ k ih =>
    rw [Nat.mul_succ] at room ⊢
    let block := fun j => f (p+j) (mem (p+j))
    have reads : ∀ j, j < 4+4 → block j = f (p+j) (src (p+j)) := by
      intro j hj
      unfold block
      rw [rest (p+j) (by omega) (by omega)]
    have ⟨_,next,unread_next⟩ := advance (fresh := block) prefix_ok (by omega)
      (by omega) before rest reads
    rw [show p+(8*k+8) = p+8+8*k by omega]
    exact ih (by omega) (by omega) next unread_next

-- Source-level instance shared by adjusted widths (gain one) and
-- multiply-add into a destination (arbitrary gain).
theorem adjust (x delta : Nat → BitVec 32) (gain : BitVec 32)
    (mem : Nat → BitVec 32) (k : Nat) (prefix_ok : 4 ≤ p)
    (lag : 0 < d ∧ d < 4) (room : p+8*k ≤ n)
    (done : ∀ i, i < p → mem i = x i + delta i * gain)
    (rest : unread mem x p n) (i : Nat) (hi : i < n) :
    run (fun j v => v + delta j * gain) d k p mem (fun j => mem (p-4+j)) i =
      if i < p+8*k then x i + delta i * gain else x i :=
  run_ok (src := x) (fun j v => v + delta j * gain) k prefix_ok lag room
    (seed prefix_ok done) rest i hi

end Slide
