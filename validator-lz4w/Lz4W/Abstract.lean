import Lz4Spec.Properties

/-! [inferred] Sequence-level control model: one phase per parser/copy boundary.
Length extension is a macro-step using the frozen grammar's mathematical
`readLength`; copies use logical bytes, with no wild-store policy here.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — refine the frozen strict grammar.
-/
namespace Lz4W.Abstract
set_option maxHeartbeats 1000000
set_option maxRecDepth 4096
set_option linter.unusedSimpArgs false

inductive Phase where
  | token
  | literalLength (token : Nat)
  | literalCopy (token length : Nat)
  | offset (token : Nat)
  | matchLength (offset nibble : Nat)
  | matchCopy (offset length : Nat)
  | endCheck (finalLiterals : Nat)
  | accept
  | refuse
  deriving Repr, DecidableEq

structure State where
  pos : Nat
  out : ByteArray
  lastMatch : Option Nat
  phase : Phase

/-- [inferred] Local phase steps. Refusal retains an unspecified partial output.
Offset validity is checked at matchCopy, after length parsing; the words may
refuse it earlier. Only the final answer, not fault priority, is specified. -/
def step (src : ByteArray) (cap : Nat) (s : State) : State :=
  match s.phase with
  | .token =>
    if h : s.pos < src.size then
      {s with pos := s.pos + 1, phase := .literalLength src[s.pos].toNat}
    else {s with phase := .refuse}
  | .literalLength token =>
    match Lz4Spec.readLength src cap (token / 16) 0 s.pos with
    | none => {s with phase := .refuse}
    | some (len, p) => {s with pos := p, phase := .literalCopy token len}
  | .literalCopy token len =>
    if s.pos + len > src.size then {s with phase := .refuse}
    else
      let literals := src.extract s.pos (s.pos + len)
      if s.out.size + literals.size > cap then {s with phase := .refuse}
      else
        { s with
          pos := s.pos + len
          out := s.out ++ literals
          phase := if s.pos + len = src.size then .endCheck literals.size else .offset token }
  | .offset token =>
    if h : s.pos + 1 < src.size then
      { s with
        pos := s.pos + 2
        phase := .matchLength (src[s.pos].toNat + 256 * src[s.pos + 1].toNat) (token % 16) }
    else {s with phase := .refuse}
  | .matchLength offset nibble =>
    match Lz4Spec.readLength src cap nibble 4 s.pos with
    | none => {s with phase := .refuse}
    | some (len, p) => {s with pos := p, phase := .matchCopy offset len}
  | .matchCopy offset len =>
    if offset = 0 ∨ offset > s.out.size ∨ s.out.size + len > cap then
      {s with phase := .refuse}
    else
      { s with
        out := s.out ++ Lz4Spec.matchBytes s.out offset len
        lastMatch := some s.out.size
        phase := .token }
  | .endCheck literals =>
    {s with phase := if s.pos = src.size && Lz4Spec.ending s.lastMatch literals s.out.size
      then .accept else .refuse}
  | .accept | .refuse => s

/-- [inferred] At most five further macro-steps complete a sequence after its
first token step. Stop at the next head, or at either terminal phase. -/
def walk (src : ByteArray) (cap : Nat) : Nat → State → State
  | 0, s => s
  | k + 1, s =>
    match s.phase with
    | .token | .accept | .refuse => s
    | _ => walk src cap k (step src cap s)

def head (pos : Nat) (out : ByteArray) (lastMatch : Option Nat) : State :=
  ⟨pos, out, lastMatch, .token⟩

inductive Turn where
  | next (pos : Nat) (out : ByteArray) (lastMatch : Option Nat)
  | done (result : Option ByteArray)

def turn (src : ByteArray) (cap pos : Nat) (out : ByteArray) (lastMatch : Option Nat) : Turn :=
  let s := walk src cap 5 (step src cap (head pos out lastMatch))
  match s.phase with
  | .token => .next s.pos s.out s.lastMatch
  | .accept => .done (some s.out)
  | _ => .done none

/-- [observed] One complete phased production agrees with the independent
sequence parser, including the capacity, offset and strict ending checks. -/
theorem turn_eq (src : ByteArray) (cap pos : Nat) (history : ByteArray)
    (lastMatch : Option Nat) :
    turn src cap pos history lastMatch =
      match Lz4Spec.sequence src cap pos with
      | none => .done none
      | some (s, next) =>
        if history.size + s.literals.size > cap then .done none else
        let out := history ++ s.literals
        match s.matchCopy with
        | none => .done (if next = src.size && Lz4Spec.ending lastMatch s.literals.size out.size
            then some out else none)
        | some m =>
          if m.offset = 0 ∨ m.offset > out.size ∨ out.size + m.length > cap then .done none
          else .next next (out ++ Lz4Spec.matchBytes out m.offset m.length) (some out.size) := by
  by_cases hp : pos < src.size
  · cases hl : Lz4Spec.readLength src cap (src[pos].toNat / 16) 0 (pos + 1) with
    | none => simp [turn, head, step, walk, Lz4Spec.sequence, hp, hl]
    | some pair =>
      obtain ⟨lit, p⟩ := pair
      by_cases past : p + lit > src.size
      · simp [turn, head, step, walk, Lz4Spec.sequence, hp, hl, past]
      · by_cases final : p + lit = src.size
        · by_cases over : history.size + (src.extract p (p + lit)).size > cap <;>
            cases he : Lz4Spec.ending lastMatch (src.extract p (p + lit)).size
              (history ++ src.extract p (p + lit)).size <;>
            simp_all only [turn, head, step, walk, Lz4Spec.sequence, ↓reduceDIte, ↓reduceIte, bind, Option.bind, Bool.true_and, Bool.and_true, Bool.false_and, Bool.and_false, Bool.false_eq_true, Bool.true_eq, decide_true, Nat.lt_irrefl, not_false_eq_true]
        · by_cases hoff : p + lit + 1 < src.size
          · cases hm : Lz4Spec.readLength src cap (src[pos].toNat % 16) 4 (p + lit + 2) with
            | none =>
              by_cases over : history.size + (src.extract p (p + lit)).size > cap <;>
                simp_all only [turn, head, step, walk, Lz4Spec.sequence, ↓reduceDIte, ↓reduceIte, bind, Option.bind, Bool.true_and, Bool.and_true, Bool.false_and, Bool.and_false, Bool.false_eq_true, Bool.true_eq, decide_true, Nat.lt_irrefl, not_false_eq_true]
            | some pair =>
              obtain ⟨len, q⟩ := pair
              by_cases over : history.size + (src.extract p (p + lit)).size > cap <;>
                by_cases invalid : src[p + lit].toNat + 256 * src[p + lit + 1].toNat = 0 ∨
                  src[p + lit].toNat + 256 * src[p + lit + 1].toNat >
                    (history ++ src.extract p (p + lit)).size ∨
                  (history ++ src.extract p (p + lit)).size + len > cap <;>
                simp_all only [turn, head, step, walk, Lz4Spec.sequence, ↓reduceDIte, ↓reduceIte, bind, Option.bind, Bool.true_and, Bool.and_true, Bool.false_and, Bool.and_false, Bool.false_eq_true, Bool.true_eq, decide_true, Nat.lt_irrefl, not_false_eq_true]
          · by_cases over : history.size + (src.extract p (p + lit)).size > cap <;>
              simp_all only [turn, head, step, walk, Lz4Spec.sequence, ↓reduceDIte, ↓reduceIte, bind, Option.bind, Bool.true_and, Bool.and_true, Bool.false_and, Bool.and_false, Bool.false_eq_true, Bool.true_eq, decide_true, Nat.lt_irrefl, not_false_eq_true]
  · simp [turn, head, step, walk, Lz4Spec.sequence, hp]

/-- [inferred] The only unbounded control is the parse loop. Its natural
measure is remaining compressed bytes, exactly as in the grammar. -/
def loop (src : ByteArray) (cap pos : Nat) (out : ByteArray)
    (lastMatch : Option Nat) : Option ByteArray :=
  match turn src cap pos out lastMatch with
  | .done result => result
  | .next p bytes last =>
    if _h : pos < p ∧ p ≤ src.size then loop src cap p bytes last else none
termination_by src.size - pos

/-- [observed] Equality for arbitrary loop histories, not just an empty entry.
Later path proofs can consume this theorem without reconstructing prior tokens. -/
theorem loop_eq (src : ByteArray) (cap pos : Nat) (out : ByteArray)
    (lastMatch : Option Nat) :
    loop src cap pos out lastMatch = Lz4Spec.sequences src cap pos out lastMatch := by
  rw [loop, turn_eq, Lz4Spec.sequences]
  cases hs : Lz4Spec.sequence src cap pos with
  | none => rfl
  | some pair =>
    obtain ⟨s, next⟩ := pair
    simp only [bind, Option.bind]
    by_cases over : out.size + s.literals.size > cap
    · simp only [over, ↓reduceIte]
    · simp only [over, ↓reduceIte]
      cases hm : s.matchCopy with
      | none => rfl
      | some m =>
        simp only
        by_cases invalid : m.offset = 0 ∨ m.offset > (out ++ s.literals).size ∨
            (out ++ s.literals).size + m.length > cap
        · simp only [invalid, ↓reduceIte]
        · simp only [invalid, ↓reduceIte]
          by_cases progress : pos < next ∧ next ≤ src.size
          · simp only [progress, ↓reduceDIte]
            exact loop_eq src cap next _ _
          · simp only [progress, ↓reduceDIte]
termination_by src.size - pos

def run (src : ByteArray) (cap : Nat) : Option ByteArray :=
  if src.size = 0 ∨ src.size > Lz4Spec.maxBytes ∨ cap > Lz4Spec.maxBytes then none
  else if cap = 0 then
    if src = ⟨#[0]⟩ then some ByteArray.empty else none
  else do
    let out ← loop src cap 0 ByteArray.empty none
    if out.size ≤ cap then some out else none

theorem run_eq_decode (src : ByteArray) (cap : Nat) : run src cap = Lz4Spec.decode src cap := by
  simp only [run, Lz4Spec.decode, loop_eq]

/-- [inferred] Remaining answer from any shared simulation checkpoint.
The same final size filter as run is retained at every cut. -/
def resume (src : ByteArray) (cap : Nat) (s : State) : Option ByteArray := do
  let t := walk src cap 6 s
  let out ← match t.phase with
    | .token => loop src cap t.pos t.out t.lastMatch
    | .accept => some t.out
    | _ => none
  if out.size ≤ cap then some out else none

/-- [inferred] A path may skip intermediate phases (notably the shortcut),
but it must advance this one automaton rather than inventing a private history. -/
inductive Steps (src : ByteArray) (cap : Nat) : State → State → Prop where
  | refl (s) : Steps src cap s s
  | cons (s t u) : step src cap s = t → Steps src cap t u → Steps src cap s u

@[simp] theorem resume_head (src : ByteArray) (cap pos : Nat)
    (out : ByteArray) (lastMatch : Option Nat) :
    resume src cap (head pos out lastMatch) = (do
      let result ← loop src cap pos out lastMatch
      if result.size ≤ cap then some result else none) := rfl

#print axioms turn_eq
#print axioms loop_eq
#print axioms run_eq_decode
end Lz4W.Abstract
