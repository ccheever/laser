import Lz4W.Statement
import Lz4W.Abstract

/-! [inferred] Frozen slice interfaces. Every cut carries one LoopInv, with the
same source snapshot, output history, last-match meaning, frame and remaining
answer. Paths cannot require replay of an earlier token or private invariants.
PCs are word indices in Image.words; internal copy-loop invariants are local
helper proofs, not alternative parse-loop histories.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — shortcut, wild copies, overlap and exact tails.
-/
namespace Lz4W.Split
open Validator

structure Context where
  args : Args
  base : Addr
  ret : Addr
  entry : Arm64.State
  contract : Entry args base ret entry

def Context.input (c : Context) : ByteArray := bytes c.entry.mem c.args.src c.args.n

def Context.answer (c : Context) : Option ByteArray := Abstract.run c.input c.args.cap

def pc (c : Context) (word : Nat) : Addr := ptr c.base (4 * word)

inductive Refusal where
  | emptyInput | zeroCapacity
  | literalExtensionInput | literalExtensionCapacity
  | literalInput | literalCapacity
  | offsetInput | offsetZero | offsetHistory
  | matchExtensionInput | matchExtensionCapacity | matchCapacity
  | matchAtEnd | finalLiterals | finalDistance
  deriving DecidableEq, Repr

inductive Cut where
  | token | shortcut | literalLength | literalCopy | offset
  | matchLength | matchCopy | endCheck | success
  | refused (why : Refusal)
  deriving DecidableEq, Repr

def AtCut (c : Context) : Cut → Arm64.State → Prop
  | .token, s => s.pc = pc c 19
  | .shortcut, s => s.pc = pc c 26
  | .literalLength, s => s.pc = pc c 52
  | .literalCopy, s => s.pc = pc c 64
  | .offset, s => s.pc = pc c 108
  | .matchLength, s => s.pc = pc c 123
  | .matchCopy, s => s.pc = pc c 136 ∨ s.pc = pc c 152
  | .endCheck, s => s.pc = pc c 236
  | .success, s => s.pc = pc c 243
  | .refused _, s => s.pc = pc c 234

def PhaseAt : Cut → Abstract.Phase → Prop
  | .token, .token | .shortcut, .literalCopy ..
  | .literalLength, .literalLength .. | .literalCopy, .literalCopy ..
  | .offset, .offset .. | .matchLength, .matchLength ..
  | .matchCopy, .matchCopy .. | .endCheck, .endCheck ..
  | .success, .accept | .refused _, .refuse => True
  | _, _ => False

def tokenLength (token len : Nat) : Prop := token < 256 ∧ min 15 len = token / 16

/-- [inferred] Exactly the scalars live across the next path. In match phases
x5 already names the new match's start; Abstract.lastMatch changes on completion.
This distinction is necessary for the strict final-distance check. -/
def PhaseRegs (c : Context) (a : Abstract.State) (s : Arm64.State) : Prop :=
  match a.phase with
  | .literalLength token =>
    token < 256 ∧ token / 16 = 15 ∧ s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = 15
  | .literalCopy token len =>
    tokenLength token len ∧ len ≤ Lz4Spec.maxBytes ∧ s.x 6 = BitVec.ofNat 64 token ∧ s.x 7 = BitVec.ofNat 64 len
  | .offset token => token < 256 ∧ s.x 6 = BitVec.ofNat 64 token
  | .matchLength off nibble =>
    nibble = 15 ∧ 0 < off ∧ off ≤ a.out.size ∧ s.x 8 = BitVec.ofNat 64 off ∧
      s.x 9 = ptr c.args.dst (a.out.size - off)
  | .matchCopy off len =>
    0 < off ∧ off ≤ a.out.size ∧ 4 ≤ len ∧ len ≤ Lz4Spec.maxBytes ∧ s.x 8 = BitVec.ofNat 64 off ∧
      s.x 9 = ptr c.args.dst (a.out.size - off) ∧ s.x 7 = BitVec.ofNat 64 len ∧
      (s.pc = pc c 152 → s.x 10 = ptr c.args.dst (a.out.size + len))
  | .endCheck lit => s.x 7 = BitVec.ofNat 64 (min 15 lit)
  | _ => True

def Cursors (c : Context) (cut : Cut) (a : Abstract.State) (s : Arm64.State) : Prop :=
  match cut with
  | .refused _ => True
  | _ =>
    s.x 0 = ptr c.args.src a.pos ∧ s.x 1 = ptr c.args.src c.args.n ∧
    s.x 2 = ptr c.args.dst a.out.size ∧ s.x 3 = ptr c.args.dst c.args.cap ∧
    s.x 4 = c.args.dst ∧
    s.x 5 = ptr c.args.dst (match a.phase with
      | .matchLength .. | .matchCopy .. => a.out.size
      | _ => a.lastMatch.getD 0) ∧
    s.x 16 = ptr c.args.src (c.args.n - 17) ∧
    s.x 17 = ptr c.args.dst (c.args.cap - 32)

/-- [inferred] Guards learned before a cut are part of the common invariant.
Without them a hypothetical state at the unguarded token/shortcut load would
make a path statement false even though it is unreachable from entry. -/
def CutFacts (c : Context) (cut : Cut) (a : Abstract.State) (s : Arm64.State) : Prop :=
  match cut with
  | .token => a.pos < c.args.n
  | .shortcut =>
    ∃ token len, a.phase = .literalCopy token len ∧ len < 15 ∧
      a.pos + 17 ≤ c.args.n ∧ a.out.size + 33 ≤ c.args.cap
  | .endCheck => a.pos = c.args.n
  | .matchCopy =>
    s.pc = pc c 152 → ∃ off len, a.phase = .matchCopy off len ∧
      off < 8 ∧ len ≤ 18 ∧ a.out.size + len ≤ c.args.cap
  | _ => True

/-- [inferred] The sole shared simulation relation, including intermediate
checkpoints of a sequence. The suffix of destination after out.size is arbitrary:
wild stores are permitted there, but no later valid offset may select it.
`answer` carries the entire parse history once, by its remaining continuation.
`historyBytes` is the initialized history supplied to every overlap proof. -/
structure LoopInv (c : Context) (cut : Cut) (a : Abstract.State) (s : Arm64.State) : Prop where
  limits : c.args.n ≤ Lz4Spec.maxBytes ∧ c.args.cap ≤ Lz4Spec.maxBytes
  position : a.pos ≤ c.args.n
  capacity : a.out.size ≤ c.args.cap
  lastBound : ∀ start, a.lastMatch = some start → 0 < start ∧ start ≤ a.out.size
  location : AtCut c cut s
  phase : PhaseAt cut a.phase
  guards : CutFacts c cut a s
  scalars : Cursors c cut a s
  phaseRegs : PhaseRegs c a s
  source : bytes s.mem c.args.src c.args.n = c.input
  historyBytes : bytes s.mem c.args.dst a.out.size = a.out
  image : Placed c.base s.mem
  frame : MemoryFrame c.args c.entry s
  abi : ABIFrame c.entry s
  answer : Abstract.resume c.input c.args.cap a = c.answer

abbrev HeadInv (c : Context) (a : Abstract.State) (s : Arm64.State) := LoopInv c .token a s

def cutWeight : Cut → Nat
  | .token => 8
  | .literalLength => 7
  | .shortcut | .literalCopy => 6
  | .offset => 5
  | .matchLength => 4
  | .matchCopy => 3
  | .endCheck => 2
  | .success | .refused _ => 1

/-- [inferred] Shared potential pays for scalar guards and byte-copy tails.
It decreases at every slice boundary; unrolling a copy loop is each slice's job. -/
def credit (c : Context) (cut : Cut) (a : Abstract.State) : Nat :=
  1024 * (c.args.n - a.pos) + 256 * (c.args.cap - a.out.size) + 32 * cutWeight cut + 64

inductive Route where
  | token | shortcut | literalExtension | literalWild | literalTail | offset
  | matchExtension | matchWide | matchSmall | matchTail | endCheck | success
  | refused (why : Refusal)
  deriving DecidableEq, Repr

/-- [inferred] Total dispatch is defined here, not left as an unpriced bridge.
The actual guards are obligations of their path. A shortcut-small entry is at
152; generic match entries are at 136. Both consume the same match phase. -/
def route (c : Context) (cut : Cut) (a : Abstract.State) (s : Arm64.State) : Route :=
  match cut with
  | .token => .token
  | .shortcut => .shortcut
  | .literalLength => .literalExtension
  | .literalCopy =>
    match a.phase with
    | .literalCopy _ len =>
      if a.pos + len + 32 ≤ c.args.n ∧ a.out.size + len + 32 ≤ c.args.cap
      then .literalWild else .literalTail
    | _ => .literalTail
  | .offset => .offset
  | .matchLength => .matchExtension
  | .matchCopy =>
    match a.phase with
    | .matchCopy off len =>
      if s.pc = pc c 152 then
        if a.out.size + len + 16 ≤ c.args.cap then .matchSmall else .matchTail
      else if a.out.size + len + 32 ≤ c.args.cap then
        if 16 ≤ off then .matchWide else .matchSmall
      else .matchTail
    | _ => .matchTail
  | .endCheck => .endCheck
  | .success => .success
  | .refused why => .refused why

structure Segment (c : Context) (s t : Arm64.State) (k : Nat) : Prop where
  run : Arm64.run k s = some t
  safe : SafeRun c.args c.base c.ret s k
  frame : MemoryFrame c.args s t
  abi : ABIFrame s t

structure Exit (c : Context) (s t : Arm64.State) (k : Nat) : Prop where
  run : Arm64.run k s = some t
  returns : Returns c.ret s t k
  observation : Observation c.args c.entry t c.answer
  safe : SafeRun c.args c.base c.ret s k

/-- [inferred] Each path either re-establishes the same relation at a later
checkpoint (paying step credit), or proves the complete exit observation.
Abstract.Steps permits grouping phases but forbids unrelated abstract histories. -/
def PathResult (c : Context) (cut : Cut) (a : Abstract.State) (s : Arm64.State) : Prop :=
  (∃ next b t k, 0 < k ∧ Segment c s t k ∧ LoopInv c next b t ∧
    Abstract.Steps c.input c.args.cap a b ∧
    credit c next b < credit c cut a ∧ k + credit c next b ≤ credit c cut a) ∨
  (∃ t k, k ≤ credit c cut a ∧ Exit c s t k)

/-- [inferred] Public iteration envelope: a path entered with HeadInv returns
HeadInv at the next token or the full Exit theorem. The assembly derives this
from the local path slices; later lanes do not re-prove the prefix before a cut. -/
def HeadResult (c : Context) (a : Abstract.State) (s : Arm64.State) : Prop :=
  (∃ b t k, 0 < k ∧ Segment c s t k ∧ HeadInv c b t ∧
    Abstract.Steps c.input c.args.cap a b ∧
    k + credit c .token b ≤ credit c .token a) ∨
  (∃ t k, k ≤ credit c .token a ∧ Exit c s t k)

def PathSlice (which : Route) : Prop :=
  ∀ c cut a s, LoopInv c cut a s → route c cut a s = which → PathResult c cut a s

/-- [inferred] Size guards must refuse above-limit calls within seven steps.
Includes empty source and canonical zero capacity.
It must establish the shared history or finish the call; no initialization of
caller scratch/destination is a premise. -/
def EntrySlice : Prop :=
  ∀ c,
    ((c.args.n > Lz4Spec.maxBytes ∨ c.args.cap > Lz4Spec.maxBytes) →
      ∃ t k, k ≤ 7 ∧ k ≤ stepBound c.args ∧ Exit c c.entry t k ∧
        t.x 0 = 0x00000000ffffffff) ∧
    ((∃ cut a s k, Segment c c.entry s k ∧ LoopInv c cut a s ∧
    k + credit c cut a ≤ stepBound c.args) ∨
    (∃ t k, k ≤ stepBound c.args ∧ Exit c c.entry t k))

abbrev TokenParse := PathSlice .token
abbrev ShortRunShortcut := PathSlice .shortcut
abbrev LiteralExtension := PathSlice .literalExtension
abbrev LiteralWildCopy := PathSlice .literalWild
abbrev LiteralTailCopy := PathSlice .literalTail
abbrev OffsetCheck := PathSlice .offset
abbrev MatchExtension := PathSlice .matchExtension
abbrev MatchWideCopy := PathSlice .matchWide
abbrev MatchSmallCopy := PathSlice .matchSmall
abbrev MatchTailCopy := PathSlice .matchTail
abbrev EndChecks := PathSlice .endCheck
abbrev FinalReturn := PathSlice .success
abbrev RefusalExit (why : Refusal) := PathSlice (.refused why)

/-- [inferred] Helper boundary for the 3/5/6/7 seed: an equivalent distance
must be a multiple of the original period, and must admit the next 8-byte load.
The seed's phase is measured from the start of the current match, not the buffer.
This is a local copy invariant; it inherits history from LoopInv.historyBytes. -/
def EffectiveDistance (original distance : Nat) : Prop :=
  0 < original ∧ 8 ≤ distance ∧ distance % original = 0

def seedDistance (offset : Nat) : Nat := if offset = 3 then 9 else 2 * offset

theorem seed_distance_valid (offset : Nat) (h : offset = 3 ∨ offset = 5 ∨ offset = 6 ∨ offset = 7) :
    EffectiveDistance offset (seedDistance offset) := by
  rcases h with rfl | rfl | rfl | rfl <;> unfold EffectiveDistance seedDistance <;> decide

/-- [inferred] All open word work is explicit. No axiom or opaque replay
principle is smuggled into the composition. -/
structure Slices : Prop where
  entry : EntrySlice
  token : TokenParse
  shortcut : ShortRunShortcut
  literalExtension : LiteralExtension
  literalWild : LiteralWildCopy
  literalTail : LiteralTailCopy
  offset : OffsetCheck
  matchExtension : MatchExtension
  matchWide : MatchWideCopy
  matchSmall : MatchSmallCopy
  matchTail : MatchTailCopy
  ending : EndChecks
  refusal : ∀ why, RefusalExit why
  finalReturn : FinalReturn

def AbstractCorrect : Prop := ∀ src cap, Abstract.run src cap = Lz4Spec.decode src cap

end Lz4W.Split
