import Std

/- @ref LLP 0038#reusing-title-text — independent scalar model. Glyphs
   include every visible character other than the zero-width space.
   Marks are the transparent bidi controls. Input is already classified.
   The two theorems below assume the scanner supplies stable flanks and
   visible anchors. They do not establish that fact about machine code. -/
namespace NormalWindow

inductive Cell where
  | glyph (n : Nat)
  | zwsp
  | mark (n : Nat)
  | space
  | tab
  | line

open Cell

structure State where
  seen : Bool := false
  zero : Bool := false
  gap : Bool := false
  lineBreak : Bool := false
  marks : List Cell := []

def visible (s : State) (right : Bool) : List Cell :=
  if s.seen && s.gap && !(s.lineBreak && (s.zero || right))
  then space :: s.marks else s.marks

def step (s : State) : Cell → State × List Cell
  | glyph n => (⟨true, false, false, false, []⟩, visible s false ++ [glyph n])
  | zwsp => (⟨true, true, false, false, []⟩, visible s true ++ [zwsp])
  | mark n => if s.gap then ({s with marks := s.marks ++ [mark n]}, []) else (s, [mark n])
  | space | tab => ({s with gap := true}, [])
  | line => ({s with gap := true, lineBreak := true}, [])

def run (s : State) : List Cell → List Cell
  | [] => s.marks
  | c :: rest => (step s c).2 ++ run (step s c).1 rest

def normalize := run {}

/-- No initial or consecutive space. The next cell is a visible anchor. -/
inductive Before : List Cell → Prop where
  | empty : Before []
  | letter {p} (n) : Before p → Before (p ++ [glyph n])
  | spaced {p} (n) : Before p → Before (p ++ [glyph n, space])

/-- No final or consecutive space. The preceding cell is a visible anchor. -/
inductive After : List Cell → Prop where
  | empty : After []
  | letter {p} (n) : After p → After (glyph n :: p)
  | spaced {p} (n) : After p → After (space :: glyph n :: p)

private theorem leading {p : List Cell} (h : Before p) (x : Nat) (xs : List Cell) :
    normalize (p ++ glyph x :: xs) = p ++ normalize (glyph x :: xs) := by
  induction h generalizing x xs with
  | empty => rfl
  | letter n _ ih =>
    simp only [List.append_assoc, List.cons_append, List.nil_append]
    rw [ih]
    rfl
  | spaced n _ ih =>
    simp only [List.append_assoc, List.cons_append, List.nil_append]
    rw [ih]
    rfl

private theorem rest {q : List Cell} (h : After q) :
    run {seen := true} q = q := by
  induction h with
  | empty => rfl
  | letter n _ ih => exact congrArg (List.cons (glyph n)) ih
  | spaced n _ ih => exact congrArg (fun xs => space :: glyph n :: xs) ih

private theorem trailing {q : List Cell} (h : After q) (x : Nat)
    (xs : List Cell) (s : State) :
    run s (xs ++ glyph x :: q) = run s (xs ++ [glyph x]) ++ q := by
  induction xs generalizing s with
  | nil =>
    simp only [List.nil_append, run, step]
    rw [rest h]
    simp
  | cons a xs ih =>
    simp only [List.cons_append, run, ih, List.append_assoc]

theorem reuse {p q middle : List Cell}
    (left : p = [] ∨ (Before p ∧ ∃ n xs, middle = glyph n :: xs))
    (right : q = [] ∨ (After q ∧ ∃ n xs, middle = xs ++ [glyph n])) :
    normalize (p ++ middle ++ q) = p ++ normalize middle ++ q := by
  have a : normalize (p ++ middle) = p ++ normalize middle := by
    rcases left with rfl | ⟨h,n,xs,rfl⟩
    · rfl
    · exact leading h n xs
  rw [← a]
  rcases right with rfl | ⟨h,n,xs,rfl⟩
  · simp
  · rw [← List.append_assoc, List.append_assoc (p ++ xs)]
    exact trailing h n (p ++ xs) {}

theorem unchanged {p q middle : List Cell}
    (left : p = [] ∨ (Before p ∧ ∃ n xs, middle = glyph n :: xs))
    (right : q = [] ∨ (After q ∧ ∃ n xs, middle = xs ++ [glyph n])) :
    normalize (p ++ middle ++ q) = p ++ middle ++ q ↔ normalize middle = middle := by
  rw [reuse left right]
  simp

#print axioms reuse
#print axioms unchanged
/- Model one pair of byte lanes. The load and mask implementations
   are assumptions. DEL is accepted, bytes 0..31 and 128..255 are not. -/
def mask (p : Bool) : BitVec 8 := if p then 255 else 0

theorem lane (b n : BitVec 8) :
    ((b ||| (mask (b <= 31) ||| (mask (b == 32) &&& mask (n == 32)))) &&& 128 = 0) ↔
    (32 ≤ b ∧ b < 128 ∧ ¬ (b = 32 ∧ n = 32)) := by
  simp only [mask]
  bv_decide

/- Range calculations for unbounded natural indices with a u32 cap.
   The forward and backward steps have the same room requirement. -/
theorem room (lo hi len : Nat) (ordered : lo ≤ hi) (enough : 17 ≤ hi - lo)
    (valid : hi ≤ len) (limit : len ≤ 4294967295) :
    lo + 1 + 16 ≤ len ∧ lo + 16 < hi ∧ lo + 16 ≤ 4294967295 ∧
    17 ≤ hi ∧ lo ≤ hi - 17 ∧ lo < hi - 16 ∧ hi - 16 + 16 ≤ len := by
  omega

#print axioms lane
#print axioms room

/- @ref LLP 0038#resuming-after-an-edit — an interior gap can be
   followed by an arbitrary suffix. A glyph resets the scalar state
   regardless of the input on its left, including any pending marks. -/
private theorem reset (s : State) (xs : List Cell) (n : Nat) (rest : List Cell) :
    run s (xs ++ glyph n :: rest) =
      run s (xs ++ [glyph n]) ++ run {seen := true} rest := by
  induction xs generalizing s with
  | nil => simp [run, step]
  | cons x xs ih => simp only [List.cons_append, run, ih, List.append_assoc]

theorem splitGap {a b : Nat} {gap : List Cell}
    (h : Before (glyph a :: gap)) (xs ys : List Cell) :
    normalize (xs ++ glyph a :: (gap ++ glyph b :: ys)) =
      normalize (xs ++ [glyph a]) ++ (gap ++ normalize (glyph b :: ys)) := by
  have p := leading h b ys
  rw [List.cons_append] at p
  change glyph a :: run {seen := true} (gap ++ glyph b :: ys) =
    glyph a :: (gap ++ normalize (glyph b :: ys)) at p
  rw [show normalize (xs ++ glyph a :: (gap ++ glyph b :: ys)) =
        normalize (xs ++ [glyph a]) ++ run {seen := true} (gap ++ glyph b :: ys)
        from reset {} xs a _, (List.cons.inj p).2]

/-- A finite plan ends with one ordinary write. Every preceding step
    copies a stable gap and hands the next anchor to the remaining plan. -/
inductive Plan : List Cell → List Cell → Prop where
  | last (text) : Plan text (normalize text)
  | more {a b gap xs ys result} :
      Before (glyph a :: gap) → Plan (glyph b :: ys) result →
      Plan (xs ++ glyph a :: (gap ++ glyph b :: ys))
        (normalize (xs ++ [glyph a]) ++ (gap ++ result))

theorem resume {text result} (steps : Plan text result) : normalize text = result := by
  induction steps with
  | last => rfl
  | more h _ ih => rw [splitGap h, ih]

#print axioms splitGap
#print axioms resume

/- A local test for a classified sequence. Each byte must be a
   glyph or a space, with a glyph immediately before every space. -/
def plain : Bool → List Cell → Prop
  | _, [] => True
  | _, glyph _ :: xs => plain true xs
  | lastGlyph, space :: xs => lastGlyph = true ∧ plain false xs
  | _, _ => False

private theorem collect (xs : List Cell) (p : List Cell) (before : Before p) :
    (plain false xs → Before (p ++ xs)) ∧
    (∀ n, plain true xs → Before (p ++ glyph n :: xs)) := by
  induction xs generalizing p with
  | nil => exact ⟨fun _ => by simpa using before, fun n _ => .letter n before⟩
  | cons c xs ih =>
    cases c with
    | glyph a =>
      refine ⟨fun h => (ih p before).2 a h, fun n h => ?_⟩
      simpa using (ih _ (.letter n before)).2 a h
    | space =>
      refine ⟨fun h => by simp [plain] at h, fun n h => ?_⟩
      simp only [plain, true_and] at h
      simpa using (ih _ (.spaced n before)).1 h
    | _ => simp [plain]

theorem accepted {gap : List Cell} {a : Nat} (h : plain true gap) :
    Before (glyph a :: gap) := (collect gap [] .empty).2 a h

theorem gapBounds (start finish len : Nat)
    (first : 16 ≤ start) (enough : 64 ≤ finish - start)
    (valid : finish ≤ len) (limit : len ≤ 4294967295)
    (left right : Nat) (l : left = 1 ∨ left = 2) (r : right = 1 ∨ right = 2) :
    0 < start + left ∧ start + left + 60 ≤ finish - right ∧
    finish - right < len ∧ start + left ≤ 4294967295 := by
  omega

#print axioms accepted
#print axioms gapBounds

/- The delayed allocation test needs the converse as well. If a whole
   result is unchanged, a shorter left output cannot be compensated by
   a longer right one. Count classified cells, not encoded bytes. -/
private def held (s : State) : Nat :=
  s.marks.length + if s.gap then 1 else 0

private theorem releaseBound (s : State) (z : Bool) :
    (visible s z).length ≤ held s := by
  cases s with
  | mk seen zero gap lineBreak marks =>
    cases gap <;> simp [visible, held] <;> split <;> simp

private theorem stepBound (s : State) (v : Cell) :
    (step s v).2.length + held (step s v).1 ≤ held s + 1 := by
  have h := releaseBound s false
  have j := releaseBound s true
  cases v with
  | glyph | zwsp => simp [step, held] at * <;> omega
  | mark => cases g : s.gap <;> simp [step, held, g] <;> omega
  | space | tab | line => simp [step, held] <;> omega

private theorem runBound (s : State) (xs : List Cell) :
    (run s xs).length ≤ held s + xs.length := by
  induction xs generalizing s with
  | nil => simp [run, held]
  | cons v xs ih =>
    have h := stepBound s v
    have j := ih (step s v).1
    simp only [run, List.length_append, List.length_cons]
    omega

theorem noExpansion (xs : List Cell) : (normalize xs).length ≤ xs.length := by
  simpa [normalize, held] using runBound {} xs

private theorem samePieces (l g r : List Cell) :
    normalize l ++ (g ++ normalize r) = l ++ (g ++ r) ↔
    normalize l = l ∧ normalize r = r := by
  constructor
  · intro h
    have sizes := congrArg List.length h
    simp only [List.length_append] at sizes
    have left := noExpansion l
    have right := noExpansion r
    have e : (normalize l).length = l.length := by omega
    exact ⟨List.append_inj_left h e, List.append_cancel_left (List.append_inj_right h e)⟩
  · rintro ⟨hl,hr⟩
    rw [hl,hr]

theorem cleanGap {a b : Nat} {gap : List Cell}
    (h : Before (glyph a :: gap)) (xs ys : List Cell) :
    normalize (xs ++ glyph a :: (gap ++ glyph b :: ys)) =
       xs ++ glyph a :: (gap ++ glyph b :: ys) ↔
      normalize (xs ++ [glyph a]) = xs ++ [glyph a] ∧
      normalize (glyph b :: ys) = glyph b :: ys := by
  rw [splitGap h]
  simpa only [List.append_assoc, List.cons_append, List.nil_append] using
    samePieces (xs ++ [glyph a]) gap (glyph b :: ys)

#print axioms noExpansion
#print axioms cleanGap

end NormalWindow
