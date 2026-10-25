import Validator.Showcase.LexerLeaf.Contracts

/-!
[inferred] (orchestrator) Caller-driven phase-1 statements over the frozen IR.
[observed] Call sites are F0016{P0000,Z} and F0017{P0000,Z}; resources follow
LOWERING.md §6. These are propositions to prove, not execution assumptions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — token, refusal and scratch resources.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare

/-- The root forwards these exact descriptors; helpers inherit the constant pool.
No writable byte is required initialized at root entry. -/
def RootBuffers (a : EntryInput) (c : Config) : Prop :=
  Context a c ∧ c.frame.buffers = entryBuffers lexerS3 a

def levelIndent (c : Config) (base : Addr) (index : Nat) : Nat :=
  (c.state.mem.readLE (base + BitVec.ofNat 64 (16*index)) 8 : BitVec 64).toNat

def savedBase (a : EntryInput) : Addr := a.scratch + BitVec.ofNat 64 (5793*16)

/-- Live non-root indents are strictly increasing positive integers. Their sum
is charged to distinct already-consumed indentation bytes. Popping refunds the
live charge; restoring a snapshot restores its earlier charge. The triangular
inequality is retained explicitly for the next bounds check. -/
def IndentStack (a : EntryInput) (c : Config) (base : Addr)
    (count paidThrough : Nat) : Prop :=
  1 ≤ count ∧ count ≤ 5793 ∧ paidThrough ≤ a.n ∧
  LevelPrefix c base count ∧ levelIndent c base 0 = 0 ∧
  (∀ i j, i < j → j < count → levelIndent c base i < levelIndent c base j) ∧
  ((List.range count).map (levelIndent c base)).sum ≤ paidThrough ∧
  (count-1)*count/2 ≤ paidThrough

/-- D is the number of non-root levels, so the record count is D+1. -/
theorem indentation_slots_of_charge (a : EntryInput) (D : Nat)
    (maxInput : a.n ≤ 16777214) (charge : D*(D+1)/2 ≤ a.n) : D+1 ≤ 5793 := by
  by_cases h : D+1 ≤ 5793
  · exact h
  · have lower : 5793 ≤ D := by omega
    have product := Nat.mul_le_mul lower (Nat.add_le_add_right lower 1)
    omega

def RefusalPrefix (a : EntryInput) (c : Config) (count : Nat) : Prop :=
  count ≤ 20 ∧ Initialized c a.refusals 0 (12*count) ∧
  ∀ i, i < count →
    let r := readRefusal c.state.mem a.refusals i
    1 ≤ r.id.toNat ∧ r.id.toNat ≤ 7 ∧
    1 ≤ r.line.toNat ∧ r.line.toNat ≤ a.n ∧
    1 ≤ r.col.toNat ∧ r.col.toNat ≤ a.n+1

/-- A bracketed line owes its deferred newline. Each live non-root indentation
owes one dedent. The remaining input has two credits per byte, plus the EOF
reserve, giving committed + debts + future ≤ 2n+1. -/
def pendingNewline (s : LexState) : Nat := if s.depth = 0 then 0 else 1

def RootBudget (a : EntryInput) (s : LexState) (count : Nat) : Prop :=
  s.base ≤ a.n ∧
  s.ntok + (count-1) + pendingNewline s ≤ 2*s.base ∧
  s.ntok + (count-1) + pendingNewline s + 2*(a.n-s.base) + 1 ≤ 2*a.n+1 ∧
  Credit a s.ntok ((count-1) + pendingNewline s + 2*(a.n-s.base) + 1)

/-- At the outer loop header; a twentieth refusal breaks before another header.
The saved partition is deliberately absent until the per-line copy finishes. -/
def RootInvariant (a : EntryInput) (c : Config) (s : LexState) (count : Nat) : Prop :=
  RootBuffers a c ∧ s.Bounded a ∧ s.nref < 20 ∧
  s.line ≤ s.base ∧ s.depth ≤ s.base ∧ s.nref ≤ s.line ∧
  Inputs c (s.values "s@5117" ++ [("count@5214", u64 count)]) ∧
  TokenPrefix a c s.ntok ∧ RefusalPrefix a c s.nref ∧
  IndentStack a c a.scratch count s.base ∧ RootBudget a s count

/-- After lexer.lsr:248's copy, and until restoration on the refusal branch.
No charge for a failed line is required to re-establish this saved stack. -/
def SavedSnapshot (a : EntryInput) (c : Config)
    (count depth paidThrough : Nat) : Prop :=
  IndentStack a c (savedBase a) count paidThrough ∧ depth ≤ paidThrough ∧
  Inputs c [("saved_count@6571", u64 count), ("saved_depth@6599", u64 depth)]

/-- The only scan_line caller has skipped blank/comment-only lines, reset the
three classification fields, and initialized bad_col to one. All resource
inequalities here are proved at lexer.lsr:287, never new root assumptions. -/
def ScanReady (a : EntryInput) (c : Config) (s : LexState)
    (start finish available : Nat) : Prop :=
  Source a c ∧ Tokens a c ∧ Pool a c ∧ s.Bounded a ∧
  s.nref < 20 ∧ s.base ≤ start ∧ start < finish ∧ finish ≤ a.n ∧
  s.depth ≤ start ∧ s.line ≤ s.base+1 ∧
  s.seen = 0 ∧ s.first = 0 ∧ s.second = 0 ∧
  spaceByte (byteAt a c.state.mem start) = false ∧
  ¬ (byteAt a c.state.mem start = 47 ∧ byteAt a c.state.mem (start+1) = 47) ∧
  TokenPrefix a c s.ntok ∧ Credit a s.ntok available ∧ finish-start ≤ available

/-- Proof-side strengthening at every scan loop head. One completed token
uses at least one byte. Suppression spends no token credit but retains enough
tail for templates. This is stronger than the frozen written loop clauses. -/
def ScanInvariant (a : EntryInput) (c : Config) (initial current : LexState)
    (start finish cursor available : Nat) : Prop :=
  Source a c ∧ Tokens a c ∧ Pool a c ∧ current.Bounded a ∧
  start ≤ cursor ∧ cursor ≤ finish ∧ finish ≤ a.n ∧
  current.nref = initial.nref ∧ current.line = initial.line ∧ current.base = initial.base ∧
  current.seen ≤ cursor-start ∧ current.depth ≤ initial.depth+(cursor-start) ∧
  current.ntok = initial.ntok + (if initial.nref = 0 then current.seen else 0) ∧
  Inputs c (current.values "s@1319" ++ [("i@1393", u64 cursor)]) ∧
  (∃ badCol, Inputs c [("bad_col@1360", u32 badCol)] ∧
    1 ≤ badCol ∧ badCol ≤ finish-initial.base+1) ∧
  TokenPrefix a c current.ntok ∧
  Credit a current.ntok (available-(current.ntok-initial.ntok)) ∧
  finish-cursor ≤ available-(current.ntok-initial.ntok) ∧
  TemplateTail a current.ntok current.ntok (finish-cursor)

/-- Local token credit already pays a full template tail at the current count;
the scratch precondition is a consequence, not a second independent resource. -/
theorem template_tail_of_credit (a : EntryInput) (committed available slots : Nat)
    (credit : Credit a committed available) (enough : slots ≤ available)
    (capacity : a.tokenCapacity < 2^53) : TemplateTail a committed committed slots := by
  rcases credit with ⟨bound, room⟩
  exact ⟨Nat.le_refl _, by omega, capacity⟩

/-- At lexer:287 the root has paid its structural tokens by the leading-byte
charge, leaving committed ≤ 2*pos. This yields exactly scan_line's byte credit. -/
theorem scan_credit_of_prefix (a : EntryInput) (committed start finish : Nat)
    (paid : committed ≤ 2*start) (ordered : start ≤ finish) (finishBound : finish ≤ a.n)
    (capacity : 2*a.n+1 ≤ a.tokenCapacity) : Credit a committed (finish-start) := by
  exact ⟨by omega, capacity⟩

def scanWrites (a : EntryInput) (s : LexState) (start finish : Nat) : Addr → Prop :=
  TokenRange a s.ntok (finish-start)

def scanMutable : List Name :=
  ["s@1319.ntok", "s@1319.depth", "s@1319.seen", "s@1319.first", "s@1319.second",
   "bad_col@1360"]

/-- The cursor is the real local even at early returns. Template scratch may
be written beyond the committed prefix; the entire possible tail is declared.
The first failing token does not increment seen, enabling refusal recovery. -/
def ScanReturned (a : EntryInput) (before : Config) (initial : LexState)
    (start finish available : Nat) (vs : List Value) (c : Config) : Prop :=
  ∃ current : LexState, ∃ cursor badCol code : Nat,
    vs = [u32 code] ∧ (code = 0 ∨ (3 ≤ code ∧ code ≤ 7)) ∧
    Inputs c (current.values "s@1319" ++
      [("i@1393", u64 cursor), ("bad_col@1360", u32 badCol)]) ∧
    current.Bounded a ∧ current.nref = initial.nref ∧
    current.line = initial.line ∧ current.base = initial.base ∧
    start ≤ cursor ∧ cursor ≤ finish ∧
    current.seen ≤ cursor-start ∧ current.depth ≤ initial.depth+(cursor-start) ∧
    current.ntok = initial.ntok + (if initial.nref = 0 then current.seen else 0) ∧
    (current.seen = 0 → current.depth = initial.depth ∧ current.first = 0 ∧ current.second = 0) ∧
    (current.seen = 1 → current.second = 0) ∧
    (code = 0 → 1 ≤ current.seen) ∧
    1 ≤ badCol ∧ badCol ≤ finish-initial.base+1 ∧
    TokenPrefix a c current.ntok ∧
    Credit a current.ntok (available-(current.ntok-initial.ntok)) ∧
    Source a c ∧ Tokens a c ∧ Pool a c ∧
    Effect LaserFragment.fn_934 before c (scanWrites a initial start finish) scanMutable

def scan_line_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (s : LexState) (start finish available : Nat),
    FunctionSummary lexerS3 a "scan_line"
      (fun c => Entry LaserFragment.fn_934 before c ∧ ScanReady a c s start finish available ∧
        Inputs c (s.values "s@1319" ++ [("start@1300", u64 start),
          ("end@1289", u64 finish), ("bad_col@1360", u32 1)]))
      (returns (ScanReturned a before s start finish available))

/-- Only nine field bytes of each Level can be written; padding stays untouched. -/
def levelWrites (base : Addr) (addr : Addr) : Prop :=
  ∃ i, i < 5793 ∧ ByteRange base (16*i) 9 addr

def rootWrites (a : EntryInput) (addr : Addr) : Prop :=
  TokenRange a 0 (2*a.n+1) addr ∨ ByteRange a.refusals 0 (12*20) addr ∨
  levelWrites a.scratch addr ∨ levelWrites (savedBase a) addr

/-- Raw contractual entry only. In particular, no token, Level, saved Level,
local-home initialization or successful-execution premise is supplied here. -/
def RootEntry (a : EntryInput) (before c : Config) : Prop :=
  c = before ∧ ∃ m, InputContract lexerS3 a m ∧ entryStart lexerS3 a m = .ok c

/-- Live count remains unchanged by the EOF dedent-emission loop, so its
dedent debt is discharged in RootBudget before entering this final predicate. -/
def RootResources (a : EntryInput) (c : Config) (s : LexState) (count : Nat) : Prop :=
  RootBuffers a c ∧ s.Bounded a ∧
  Inputs c (s.values "s@5117" ++ [("count@5214", u64 count)]) ∧
  TokenPrefix a c s.ntok ∧ Credit a s.ntok 0 ∧ RefusalPrefix a c s.nref ∧
  IndentStack a c a.scratch count a.n

def RootReturned (a : EntryInput) (before : Config)
    (vs : List Value) (c : Config) : Prop :=
  ∃ s : LexState, ∃ count ntok consumed : Nat,
    RootResources a c s count ∧
    ntok = (if s.nref = 0 then s.ntok else 0) ∧
    vs = [u64 ntok, u64 s.nref, u64 consumed] ∧
    ntok ≤ 2*a.n+1 ∧ consumed ≤ a.n ∧ (s.nref < 20 → consumed = a.n) ∧
    observeChecked a c.state.mem c.state.initialized ntok s.nref consumed =
      some (observe a c.state.mem ntok s.nref consumed) ∧
    Effect LaserFragment.fn_935 before c (rootWrites a)

def lex_spans_contract (a : EntryInput) : Prop :=
  ∀ before, RootSummary lexerS3 a "lex_spans" (RootEntry a before)
    (returns (RootReturned a before))

#print axioms indentation_slots_of_charge
#print axioms template_tail_of_credit
#print axioms scan_credit_of_prefix
end Validator.Showcase.FragmentV1.Lexer
