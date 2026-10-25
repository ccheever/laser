import Validator.Showcase.LexerCore.SplitPath
import Validator.Showcase.LexerCore.ScanReturn
import Validator.Showcase.LexerCore.ScanContinue
import Validator.Showcase.LexerCore.ScanEmitSite

/-!+[inferred] Frozen session-4 proof interfaces. Routing lanes may assume only
the explicit CommitCorrect callback, not another routing lane or totality.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — branch transitions of the frozen scan body.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit
open Hoare Hoare.CoreRules Scan

def classification : Stmt := match bodyRightTail with
  | .seq (.seq _ (.seq (.seq _ flags) _)) _ => flags
  | _ => .skip
def increment : Stmt := match bodyRightTail with
  | .seq (.seq _ (.seq _ inc)) _ => inc
  | _ => .skip
def emission : Stmt := match bodyRightTail with | .seq _ emit => emit | _ => .skip
def route : Stmt := match bodyRightTail with
  | .seq (.seq _ (.seq (.seq route _) _)) _ => route
  | _ => .skip
def vendorSetup : Stmt := match bodyRightTail with
  | .seq (.seq vendor _) _ => vendor
  | _ => .skip

theorem body_tail_shape : bodyRightTail =
    .seq (.seq vendorSetup (.seq (.seq route classification) increment)) emission := rfl

def commitTasks (rest : List Task) : List Task :=
  .stmt classification :: .stmt increment :: .stmt emission :: rest
def marker (finish cursor : Nat) (rest : List Task) : List Task :=
  .loopNext prep condition annotation body [finish-cursor] :: rest
def headTasks (previous : Option (List Nat)) (rest : List Task) : List Task :=
  .loopHead prep condition annotation body previous :: rest

abbrev Path (a : EntryInput) (initial : LexState) (start finish : Nat) :=
  Split.Path a LaserFragment.fn_934 (scanWrites a initial start finish) scanMutable

/-- At the exact boundary after token routing, before first/second/seen and emit.
The origin invariant supplies arithmetic only; current memory facts are explicit.
In particular this does not assume emit arguments or its precondition. -/
def Candidate (a : EntryInput) (origin c : Config) (initial current : LexState)
    (start finish cursor next available kind depth : Nat) : Prop :=
  ScanInvariant a origin initial current start finish cursor available ∧
  ScanFlags initial current ∧ (initial.depth ≤ start ∧ initial.base ≤ start) ∧
  LiveFrame LaserFragment.fn_934 c ∧ Source a c ∧ Tokens a c ∧ Pool a c ∧
  TokenPrefix a c current.ntok ∧ cursor < next ∧ next ≤ finish ∧
  kind ≤ 41 ∧ depth ≤ current.depth+1 ∧
  Inputs c (({ current with depth := depth } : LexState).values "s@1319" ++
    [("i@1393",u64 next),("begin@1610",u64 cursor),("kind@1773",u32 kind),
     ("end@1289",u64 finish),("bad_col@1360",u32 (cursor-initial.base+1))])

def CommitCorrect (a : EntryInput) : Prop :=
  ∀ origin c initial current start finish cursor next available kind depth rest,
    Candidate a origin c initial current start finish cursor next available kind depth →
    c.todo = commitTasks (marker finish cursor rest) →
    ∃ t, Path a initial start finish c t ∧
      ScanInvariant a t initial (completedToken current kind depth) start finish next available ∧
      ScanHeaderFlags initial (completedToken current kind depth) start next ∧
      Inputs t [("end@1289",u64 finish)] ∧
      t.todo = headTasks (some [finish-cursor]) rest

/-- Failure stops at the actual pending return, with the current internal cursor.
No successful return is delegated to a branch lane. -/
def Failure (a : EntryInput) (initial : LexState) (start finish available : Nat)
    (t : Config) : Prop :=
  ∃ current cursor code es rest,
    ScanInvariant a t initial current start finish cursor available ∧
    ScanFlags initial current ∧ 3 ≤ code ∧ code ≤ 7 ∧
    t.todo = .stmt (.ret es) :: rest ∧ evalList t.frame t.state es = .ok [u32 code]

def Advanced (a : EntryInput) (initial : LexState)
    (start finish cursor available : Nat) (rest : List Task) (t : Config) : Prop :=
  ∃ current next,
    ScanInvariant a t initial current start finish next available ∧
    ScanHeaderFlags initial current start next ∧ Inputs t [("end@1289",u64 finish)] ∧
    t.todo = headTasks (some [finish-cursor]) rest ∧ cursor < next

def BodyResult (a : EntryInput) (initial : LexState)
    (start finish cursor available : Nat) (rest : List Task) (c : Config) : Prop :=
  ∃ t, Path a initial start finish
    { c with todo := .stmt body :: c.todo } t ∧
    (Failure a initial start finish available t ∨
      Advanced a initial start finish cursor available rest t)

/-- All three routing lanes start from this same invariant and exact marker. -/
def BodyReady (a : EntryInput) (initial current : LexState)
    (start finish cursor available : Nat) (rest : List Task) (c : Config) : Prop :=
  LiveFrame LaserFragment.fn_934 c ∧
  ScanInvariant a c initial current start finish cursor available ∧
  ScanHeaderFlags initial current start cursor ∧ (initial.depth ≤ start ∧ initial.base ≤ start) ∧
  Inputs c [("end@1289",u64 finish)] ∧ cursor < finish ∧
  spaceByte (byteAt a c.state.mem cursor) = false ∧
  ¬(byteAt a c.state.mem cursor = 47 ∧ byteAt a c.state.mem (cursor+1) = 47) ∧
  c.todo = marker finish cursor rest

def IdentifierPunctuation (byte : Nat) : Prop :=
  digitByte byte = false ∧ byte ≠ 34 ∧ byte ≠ 96 ∧ byte ≠ 35
def QuotedColor (byte : Nat) : Prop := byte = 34 ∨ byte = 96 ∨ byte = 35

def RoutingCorrect (a : EntryInput) (select : Nat → Prop) : Prop :=
  ∀ c initial current start finish cursor available rest,
    BodyReady a initial current start finish cursor available rest c →
    select (byteAt a c.state.mem cursor) →
    BodyResult a initial start finish cursor available rest c

end Validator.Showcase.FragmentV1.Lexer.ScanSplit
