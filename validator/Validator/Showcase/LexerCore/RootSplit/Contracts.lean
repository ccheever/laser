import Validator.Showcase.LexerCore.RootSplit.Syntax
import Validator.Showcase.LexerCore.SplitPath

/-!+[inferred] Root-stage invariants for the parallel proof pass. All predicates
describe scalar reads, initialized prefixes, charged stacks and exact task lists;
none assumes root termination, a successful guard, or an unfinished stage.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — root accounting, snapshots and refusal recovery.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open Hoare Hoare.CoreRules

abbrev Path (a : EntryInput) := Split.Path a LaserFragment.fn_935 (rootWrites a) []

/-- Before the first refusal, retain an extra live-dedent reserve. Recovery can
emit dedents and then restore the old stack; ordinary RootBudget alone forgets
that potential double charge. Suppression makes this reserve unnecessary later.
The extra one is the existing EOF credit, not additional output capacity. -/
def RecoveryReserve (s : LexState) (count : Nat) : Prop :=
  s.nref = 0 → s.ntok + 2*(count-1) + pendingNewline s ≤ 2*s.base+1
def Ledger (a : EntryInput) (s : LexState) (count : Nat) : Prop :=
  RootBudget a s count ∧ RecoveryReserve s count

structure Head where
  c : Config
  s : LexState
  count : Nat
  previous : Option (List Nat)

/-- The public RootInvariant, plus a recovery reserve and real machine metadata.
Only consumed=n is needed at a header: refusal twenty exits before another one.
The rank is n-base and previous records the actual frozen rank list. -/
def HeaderInv (a : EntryInput) (h : Head) : Prop :=
  RootInvariant a h.c h.s h.count ∧ RecoveryReserve h.s h.count ∧
  LiveFrame LaserFragment.fn_935 h.c ∧ h.c.callers = [] ∧
  Inputs h.c [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),
    ("consumed@5293",u64 a.n)] ∧ h.c.todo = headTasks h.previous ∧
  (h.previous = none ∨ ∃ old, h.previous = some [old] ∧ a.n-h.s.base < old)

def Current (a : EntryInput) (c : Config) (s : LexState) (count : Nat) : Prop :=
  RootBuffers a c ∧ LiveFrame LaserFragment.fn_935 c ∧ c.callers = [] ∧ s.Bounded a ∧
  Inputs c (s.values "s@5117" ++ [("count@5214",u64 count),
    ("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)]) ∧
  TokenPrefix a c s.ntok ∧ RefusalPrefix a c s.nref

structure Line where
  header : Head
  pos : Nat
  finish : Nat
  next : Nat
  tab : Bool

def lineState (l : Line) : LexState := { l.header.s with line := l.header.s.line+1 }
/-- Facts common to every nonblank physical line. consumed stays n until the
twentieth refusal. -/
def LineFacts (a : EntryInput) (c : Config) (l : Line) : Prop :=
  HeaderInv a l.header ∧ l.header.s.base < a.n ∧
  l.header.s.base ≤ l.pos ∧ l.pos < l.finish ∧ l.finish ≤ l.next ∧ l.next ≤ a.n ∧
  l.header.s.base < l.next ∧
  spaceByte (byteAt a c.state.mem l.pos) = false ∧
  ¬(byteAt a c.state.mem l.pos = 47 ∧ byteAt a c.state.mem (l.pos+1) = 47) ∧
  Inputs c [("pos@5780",u64 l.pos),("end@5725",u64 l.finish),("next@5638",u64 l.next),
    ("tab@5805",.bool l.tab),("consumed@5293",u64 a.n)]

def LineReady (a : EntryInput) (c : Config) (l : Line) : Prop :=
  LineFacts a c l ∧ Current a c (lineState l) l.header.count ∧
  IndentStack a c a.scratch l.header.count l.header.s.base ∧
  Inputs c [("$initializer112",u64 (l.pos-l.header.s.base))] ∧
  c.todo = .stmt lineTail :: marker l.header.s.base a.n

def SnapshotReady (a : EntryInput) (c : Config) (l : Line)
    (s : LexState) (savedDepth : Nat) : Prop :=
  LineFacts a c l ∧ Current a c s l.header.count ∧
  s.nref = l.header.s.nref ∧ s.line = l.header.s.line+1 ∧ s.base = l.header.s.base ∧
  s.depth = savedDepth ∧ savedDepth ≤ s.base ∧
  IndentStack a c a.scratch l.header.count s.base ∧ Ledger a s l.header.count ∧
  SavedSnapshot a c l.header.count savedDepth s.base ∧
  Inputs c [("indent@6095",u64 (l.pos-s.base)),("refusal@6753",u32 0)] ∧
  c.todo = .stmt afterSnapshot :: marker l.header.s.base a.n

def recovered (l : Line) (s : LexState) (savedDepth : Nat) : LexState :=
  { s with
    base := l.next
    nref := s.nref+1
    depth := if s.seen > 0 then 0 else savedDepth }
def succeeded (l : Line) (s : LexState) : LexState :=
  { s with base := l.next, ntok := s.ntok + (if s.nref = 0 ∧ s.depth = 0 then 1 else 0) }

/-- At the refusal/success conditional. Indentation/scan must prove the two
conditional ledger transfers; recovery and structural lanes execute their
writes against those credits. No successful scan is assumed: refusal 1/2
skips the call, and 3..7 are real early scan returns. -/
def ScannedReady (a : EntryInput) (c : Config) (l : Line)
    (s : LexState) (count savedDepth refusal badCol : Nat) : Prop :=
  LineFacts a c l ∧ Current a c s count ∧
  s.nref = l.header.s.nref ∧ s.line = l.header.s.line+1 ∧ s.base = l.header.s.base ∧
  IndentStack a c a.scratch count l.pos ∧
  SavedSnapshot a c l.header.count savedDepth s.base ∧
  savedDepth ≤ s.base ∧ refusal ≤ 7 ∧ 1 ≤ badCol ∧ badCol ≤ l.finish-s.base+1 ∧
  s.seen ≤ l.finish-l.pos ∧ s.depth ≤ savedDepth+(l.finish-l.pos) ∧
  (s.seen = 0 → s.depth = savedDepth ∧ s.first = 0 ∧ s.second = 0) ∧
  (refusal = 0 → 1 ≤ s.seen ∧ Ledger a (succeeded l s) count) ∧
  (refusal ≠ 0 → Ledger a (recovered l s savedDepth) l.header.count) ∧
  Credit a s.ntok (if refusal = 0 ∧ s.nref = 0 ∧ s.depth = 0 then 1 else 0) ∧
  Inputs c [("refusal@6753",u32 refusal),("bad_col@6782",u32 badCol)] ∧
  c.todo = recoveryTasks l.header.s.base a.n

/-- Both ways out of the outer loop. On refusal twenty base is the failing
line's old base, while consumed is its next physical line. The budget is paid
through consumed; EOF suppresses all emissions in that case. -/
def Exited (a : EntryInput) (c : Config) : Prop :=
  ∃ s count consumed,
    Current a c s count ∧ s.line ≤ a.n ∧ s.base ≤ consumed ∧ consumed ≤ a.n ∧
    (s.nref < 20 → s.base = a.n ∧ consumed = a.n) ∧
    IndentStack a c a.scratch count consumed ∧ RootBudget a { s with base := consumed } count ∧
    Inputs c [("consumed@5293",u64 consumed)] ∧ c.todo = outerRest

def Progressed (a : EntryInput) (oldBase : Nat) (c : Config) : Prop :=
  Exited a c ∨ ∃ h, HeaderInv a h ∧ h.c = c ∧ oldBase < h.s.base

def EofReady (a : EntryInput) (c : Config) : Prop :=
  ∃ s count consumed,
    LiveFrame LaserFragment.fn_935 c ∧ c.callers = [] ∧ RootResources a c s count ∧
    consumed ≤ a.n ∧ (s.nref < 20 → consumed = a.n) ∧
    Inputs c [("consumed@5293",u64 consumed)] ∧ c.todo = [.stmt returnSetup]

def InitializationCorrect (a : EntryInput) : Prop :=
  ∀ before, RootEntry a before before →
    ∃ h, Path a before h.c ∧ HeaderInv a h ∧ h.s.base = 0 ∧ h.count = 1 ∧ h.previous = none

def PhysicalCorrect (a : EntryInput) : Prop :=
  ∀ h, HeaderInv a h → ∃ c, Path a h.c c ∧
    (Progressed a h.s.base c ∨ ∃ l, l.header = h ∧ LineReady a c l)

def SnapshotCorrect (a : EntryInput) : Prop :=
  ∀ c l, LineReady a c l → ∃ t s depth, Path a c t ∧ SnapshotReady a t l s depth

def IndentationScanCorrect (a : EntryInput) : Prop :=
  ∀ c l s savedDepth, SnapshotReady a c l s savedDepth →
    ∃ t after count refusal badCol, Path a c t ∧
      ScannedReady a t l after count savedDepth refusal badCol

def RecoveryCorrect (a : EntryInput) : Prop :=
  ∀ c l s count savedDepth refusal badCol,
    ScannedReady a c l s count savedDepth refusal badCol → refusal ≠ 0 →
    ∃ t, Path a c t ∧ Progressed a l.header.s.base t

def StructuralCorrect (a : EntryInput) : Prop :=
  ∀ c l s count savedDepth refusal badCol,
    ScannedReady a c l s count savedDepth refusal badCol → refusal = 0 →
    ∃ t, Path a c t ∧ Progressed a l.header.s.base t

def EofCorrect (a : EntryInput) : Prop :=
  ∀ c, Exited a c → ∃ t, Path a c t ∧ EofReady a t

def ObservationCorrect (a : EntryInput) : Prop :=
  ∀ before c, EofReady a c → Effect LaserFragment.fn_935 before c (rootWrites a) →
    ∃ fuel result, run lexerS3 fuel c = result ∧
      (returns (RootReturned a before)).outcome result.outcome result.config ∧
      AccessSafe lexerS3 a fuel c ∧ ImmutablePreserved lexerS3 a c.state.mem result.config.state.mem

end Validator.Showcase.FragmentV1.Lexer.RootSplit
