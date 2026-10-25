import Validator.Showcase.FragmentV1Hoare

/-!
[inferred] (orchestrator) Phase-1 caller-driven statements, not helper proofs.
[observed] Names, parameter modes and return tags are the frozen F0000–F0017Z terms.
`FunctionSummary` supplies finite successful execution, checked annotations and
initialized, region-safe reads. No execution/guard-success hypothesis is a precondition.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact frozen helper boundary and resource accounting.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare

def u64 (n : Nat) : Value := .bits .w64 (BitVec.ofNat 64 n)
def u32 (n : Nat) : Value := .bits .w32 (BitVec.ofNat 32 n)
def u8 (n : Nat) : Value := .bits .w8 (BitVec.ofNat 8 n)

def Inputs (c : Config) (xs : List (Name × Value)) : Prop :=
  ∀ nv ∈ xs, c.frame.read c.state nv.1 = .ok nv.2

def paramNames : Param → List Name
  | .value n => [n]
  | .inout ns => ns
  | .buffer _ => []

/-- Strictly decreases along the actual frozen call graph, including unreachable predicates. -/
def callRank : Name → Nat
  | "lex_spans" => 4
  | "scan_line" => 3
  | "vendor_end" => 2
  | "ident_end" | "number_overflows" | "template_end" => 1
  | _ => 0

/-- Structural facts supplied by allocation/argument preparation; temporaries may be unassigned. -/
def FrameReady (fn : Function) (c : Config) : Prop :=
  c.frame.function = fn.name ∧ c.frame.results = fn.results ∧
  c.frame.bindings.map (·.decl) = fn.locals ∧
  (c.frame.bindings.map (·.cell)).Pairwise (· ≠ ·) ∧
  (∀ b ∈ c.frame.bindings, b.cell < c.state.nextCell ∧ b.root < c.state.nextCell ∧
    ∀ v, c.state.cells b.cell = some v → b.decl.ty.accepts v = true) ∧
  (∀ b ∈ c.frame.bindings, ∀ d ∈ c.frame.bindings,
    (b.root = d.root ↔ b.decl.root = d.decl.root)) ∧
  (∀ n ∈ fn.params.flatMap paramNames,
    ∃ v, c.frame.read c.state n = .ok v) ∧
  (∀ b ∈ c.frame.bindings, b.decl.name ∉ fn.params.flatMap paramNames →
    c.state.cells b.cell = none) ∧
  (∀ cell, c.state.nextCell ≤ cell → c.state.cells cell = none) ∧
  (∀ caller ∈ c.callers, callRank fn.name < callRank caller.frame.function)

/-- Forwarded descriptors keep their region identity; writable views cannot upgrade permissions. -/
def Context (a : EntryInput) (c : Config) : Prop :=
  InputContract lexerS3 a c.state.mem ∧
  distinct (c.frame.buffers.map (·.name)) = true ∧
  (∀ b ∈ c.frame.buffers, b.length < 2^64 ∧
    ∃ original ∈ entryBuffers lexerS3 a,
      b = { original with name := b.name, writable := b.writable } ∧
      (b.writable = true → original.writable = true)) ∧
  (∀ addr, entryInitialized lexerS3 a addr = true → c.state.initialized addr = true)

def Source (a : EntryInput) (c : Config) : Prop :=
  Context a c ∧ c.frame.buffer "b" =
    .ok ⟨"b", "b", .source, a.source, a.n + 64, "u8", false⟩

def Tokens (a : EntryInput) (c : Config) : Prop :=
  Context a c ∧ c.frame.buffer "toks" =
    .ok ⟨"toks", "toks", .tokens, a.tokens, a.tokenCapacity, "Token", true⟩

def Pool (a : EntryInput) (c : Config) : Prop :=
  Context a c ∧ ∃ placement ∈ a.pools, placement.name = "$threshold" ∧
    c.frame.buffer "$threshold" =
      .ok ⟨"$threshold", "$threshold", .constant, placement.base, 309, "u8", false⟩

def byteAt (a : EntryInput) (m : Mem) (i : Nat) : Nat :=
  (m (a.source + BitVec.ofNat 64 i)).toNat

def ByteRange (base : Addr) (first bytes : Nat) (addr : Addr) : Prop :=
  base.toNat + first ≤ addr.toNat ∧ addr.toNat < base.toNat + first + bytes

def TokenRange (a : EntryInput) (first count : Nat) : Addr → Prop :=
  ByteRange a.tokens (16 * first) (16 * count)

def Initialized (c : Config) (base : Addr) (offset bytes : Nat) : Prop :=
  ∀ j, j < bytes → c.state.initialized (base + BitVec.ofNat 64 (offset+j)) = true

def TokenValid (a : EntryInput) (t : Token) : Prop :=
  t.start.toNat ≤ t.finish.toNat ∧ t.finish.toNat ≤ a.n ∧
  t.line.toNat ≤ a.n + 1 ∧ t.colKind.toNat % 256 ≤ 41 ∧
  1 ≤ t.colKind.toNat / 256 ∧
  t.colKind.toNat / 256 + (t.finish.toNat - t.start.toNat) ≤ a.n + 1

def TokenPrefix (a : EntryInput) (c : Config) (count : Nat) : Prop :=
  count ≤ a.tokenCapacity ∧ Initialized c a.tokens 0 (16*count) ∧
  ∀ i, i < count → TokenValid a (readToken c.state.mem a.tokens i)

/-- Records have nine initialized field bytes; the seven padding bytes are never read. -/
def LevelPrefix (c : Config) (base : Addr) (count : Nat) : Prop :=
  ∀ i, i < count → Initialized c base (16*i) 9

/-- Both actual writes and the final memory/initialization footprint are constrained.
Fresh nested-call cells and this frame's own cells may change. Other caller cells cannot. -/
def Effect (fn : Function) (before after : Config) (writes : Addr → Prop)
    (mutableParams : List Name := []) : Prop :=
  after.frame = before.frame ∧ after.callers = before.callers ∧
  before.state.nextCell ≤ after.state.nextCell ∧
  (∀ cell, after.state.nextCell ≤ cell → after.state.cells cell = none) ∧
  (∀ addr, ¬ writes addr → after.state.mem addr = before.state.mem addr ∧
    after.state.initialized addr = before.state.initialized addr) ∧
  (∀ addr, before.state.initialized addr = true → after.state.initialized addr = true) ∧
  (∀ cell, cell < before.state.nextCell →
    (∀ b ∈ before.frame.bindings, b.cell ≠ cell) →
    after.state.cells cell = before.state.cells cell) ∧
  (∀ name ∈ fn.params.flatMap paramNames, name ∉ mutableParams →
    after.frame.read after.state name = before.frame.read before.state name) ∧
  ∃ delta, after.state.accesses = delta ++ before.state.accesses ∧
    ∀ e ∈ delta, e.write = true → ∀ j, j < e.bytes →
      writes (e.addr + BitVec.ofNat 64 j)

def returns (q : List Value → Assertion) : Posts :=
  ⟨(fun _ => False), q, (fun _ => False), (fun _ => False)⟩

def Entry (fn : Function) (before c : Config) : Prop := c = before ∧ FrameReady fn before

def spaceByte (c : Nat) : Bool := c == 32 || c == 9
def letterByte (c : Nat) : Bool := (65 ≤ c && c ≤ 90) || (97 ≤ c && c ≤ 122)
def digitByte (c : Nat) : Bool := 48 ≤ c && c ≤ 57
def wordByte (c : Nat) : Bool := letterByte c || digitByte c || c == 95
def hexByte (c : Nat) : Bool := digitByte c || (65 ≤ c && c ≤ 70) || (97 ≤ c && c ≤ 102)

def punctCode (c next : Nat) : Nat :=
  if next = 61 ∧ c = 61 then 16 else
  if next = 61 ∧ c = 33 then 17 else
  if next = 61 ∧ c = 60 then 18 else
  if next = 61 ∧ c = 62 then 19 else
  if c = 38 ∧ next = 38 then 20 else
  if c = 124 ∧ next = 124 then 21 else
  if c = 61 ∧ next = 62 then 22 else
  match c with
  | 40 => 23 | 41 => 24 | 123 => 25 | 125 => 26 | 91 => 27 | 93 => 28
  | 44 => 29 | 58 => 30 | 63 => 31 | 46 => 32 | 61 => 33 | 43 => 34
  | 45 => 35 | 42 => 36 | 47 => 37 | 37 => 38 | 60 => 39 | 62 => 40 | 33 => 41
  | _ => 0

def scalarContract (a : EntryInput) (fn : Function) (name : Name)
    (meaning : Nat → Bool) : Prop :=
  ∀ (before : Config) (c : BitVec 8),
    FunctionSummary lexerS3 a fn.name
      (fun t => Entry fn before t ∧ Inputs t [(name, .bits .w8 c)])
      (returns fun vs t => vs = [.bool (meaning c.toNat)] ∧
        Effect fn before t (fun _ => False) ∧ t.state.accesses = before.state.accesses)

def space_contract (a : EntryInput) : Prop :=
  scalarContract a LaserFragment.fn_942 "c@536" spaceByte
def letter_contract (a : EntryInput) : Prop :=
  scalarContract a LaserFragment.fn_939 "c@264" letterByte
def digit_contract (a : EntryInput) : Prop :=
  scalarContract a LaserFragment.fn_940 "c@359" digitByte
def word_contract (a : EntryInput) : Prop :=
  scalarContract a LaserFragment.fn_943 "c@606" wordByte
def hex_contract (a : EntryInput) : Prop :=
  scalarContract a LaserFragment.fn_941 "c@429" hexByte

def punct_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (c next : BitVec 8),
    FunctionSummary lexerS3 a "punct"
      (fun t => Entry LaserFragment.fn_951 before t ∧
        Inputs t [("c@5734", .bits .w8 c), ("next@5741", .bits .w8 next)])
      (returns fun vs t => vs = [u32 (punctCode c.toNat next.toNat)] ∧
        punctCode c.toNat next.toNat ≤ 41 ∧
        (0 < punctCode c.toNat next.toNat → punctCode c.toNat next.toNat ≤ 22 → next ≠ 0) ∧
        Effect LaserFragment.fn_951 before t (fun _ => False) ∧
        t.state.accesses = before.state.accesses)

/-- No bound on the index: lookahead at or beyond the descriptor length is total. -/
def at_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (i : BitVec 64),
    FunctionSummary lexerS3 a "at"
      (fun t => Entry LaserFragment.fn_944 before t ∧ Source a t ∧
        Inputs t [("i@698", .bits .w64 i)])
      (returns fun vs t =>
        vs = [u8 (if i.toNat < a.n+64 then byteAt a before.state.mem i.toNat else 0)] ∧
        Effect LaserFragment.fn_944 before t (fun _ => False))

def thresholdValue (i : Nat) : Nat :=
  48 + (((LaserFragment.program.constants[0]?).bind fun pool => pool.bytes[i]?).getD 0).toNat

def threshold_digit_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (i : BitVec 64),
    FunctionSummary lexerS3 a "threshold_digit"
      (fun t => Entry LaserFragment.fn_937 before t ∧ Pool a t ∧
        Inputs t [("i@265", .bits .w64 i)])
      (returns fun vs t => vs = [u8 (thresholdValue i.toNat)] ∧
        48 ≤ thresholdValue i.toNat ∧ thresholdValue i.toNat ≤ 57 ∧
        Effect LaserFragment.fn_937 before t (fun _ => False))

def trimmed_end_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (begin finish : Nat),
    FunctionSummary lexerS3 a "trimmed_end"
      (fun t => Entry LaserFragment.fn_950 before t ∧ Source a t ∧
        begin ≤ finish ∧ finish ≤ a.n ∧
        Inputs t [("begin@4967", u64 begin), ("finish@4980", u64 finish)])
      (returns fun vs t => (∃ result, vs = [u64 result] ∧ begin ≤ result ∧ result ≤ finish) ∧
        Effect LaserFragment.fn_950 before t (fun _ => False))

def ident_end_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (start limit : Nat),
    FunctionSummary lexerS3 a "ident_end"
      (fun t => Entry LaserFragment.fn_945 before t ∧ Source a t ∧
        start ≤ limit ∧ limit ≤ a.n ∧
        Inputs t [("start@811", u64 start), ("limit@824", u64 limit)])
      (returns fun vs t =>
        (∃ result, vs = [u64 result] ∧ start ≤ result ∧ result ≤ limit ∧
          (start < limit → wordByte (byteAt a before.state.mem start) = true → start < result)) ∧
        Effect LaserFragment.fn_945 before t (fun _ => False))

def vendor_end_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (start limit : Nat),
    FunctionSummary lexerS3 a "vendor_end"
      (fun t => Entry LaserFragment.fn_949 before t ∧ Source a t ∧
        start ≤ limit ∧ limit ≤ a.n ∧
        Inputs t [("start@3890", u64 start), ("limit@3903", u64 limit)])
      (returns fun vs t =>
        (∃ result, vs = [u64 result] ∧ start ≤ result ∧ result ≤ limit ∧
          (result = start ∨ start + 7 < result)) ∧
        Effect LaserFragment.fn_949 before t (fun _ => False))

def slice (a : EntryInput) (m : Mem) (begin finish : Nat) : List Nat :=
  (List.range (finish-begin)).map (fun j => byteAt a m (begin+j))

def ascii (s : String) : List Nat := s.toUTF8.toList.map (·.toNat)

def DeclarationAt (a : EntryInput) (m : Mem) (start limit : Nat) : Prop :=
  ∃ finish, start ≤ finish ∧ finish ≤ limit ∧
    (∀ j, start ≤ j → j < finish →
      letterByte (byteAt a m j) = true ∨ digitByte (byteAt a m j) = true) ∧
    (finish < limit → letterByte (byteAt a m finish) = false ∧
      digitByte (byteAt a m finish) = false) ∧
    slice a m start finish ∈
      [ascii "component", ascii "font", ascii "shape", ascii "style", ascii "fn", ascii "test"]

def declaration_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (start limit : Nat),
    FunctionSummary lexerS3 a "declaration"
      (fun t => Entry LaserFragment.fn_948 before t ∧ Source a t ∧
        start ≤ limit ∧ limit ≤ a.n ∧
        Inputs t [("start@2849", u64 start), ("limit@2862", u64 limit)])
      (returns fun vs t =>
        (∃ b, vs = [.bool b] ∧ (b = true ↔ DeclarationAt a before.state.mem start limit)) ∧
        Effect LaserFragment.fn_948 before t (fun _ => False))

/-- Precisely the exponent-bearing slice constructed at lexer.lsr:87–110.
The sign is optional, but neither the integer part nor exponent digits are empty. -/
def NumberSlice (a : EntryInput) (m : Mem) (begin finish : Nat) : Prop :=
  begin < finish ∧ finish ≤ a.n ∧
  ∃ whole fraction marker sign exponent : List Nat,
    whole ≠ [] ∧ (∀ d ∈ whole, digitByte d = true) ∧
    (fraction = [] ∨ ∃ ds, ds ≠ [] ∧ fraction = 46 :: ds ∧
      ∀ d ∈ ds, digitByte d = true) ∧
    (marker = [101] ∨ marker = [69]) ∧
    (sign = [] ∨ sign = [43] ∨ sign = [45]) ∧
    exponent ≠ [] ∧ (∀ d ∈ exponent, digitByte d = true) ∧
    slice a m begin finish = whole ++ fraction ++ marker ++ sign ++ exponent

/-- Early zero-mantissa return leaves exponent/order unassigned; never demand those reads. -/
def SignedBoundIfAssigned (c : Config) (name : Name) (lo hi : Int) : Prop :=
  ∀ v : BitVec 64, c.frame.read c.state name = .ok (.bits .w64 v) →
    lo ≤ v.toInt ∧ v.toInt ≤ hi

def NumberCounters (c : Config) (length : Nat) : Prop :=
  SignedBoundIfAssigned c "integer_digits@4947" 0 length ∧
  SignedBoundIfAssigned c "zeros@4981" 0 length ∧
  SignedBoundIfAssigned c "comparison@5065" (-1) 1 ∧
  SignedBoundIfAssigned c "exponent@5850" (-655359) 655359 ∧
  SignedBoundIfAssigned c "order@6244" (-(Int.ofNat length)-655359) (Int.ofNat length+655359) ∧
  ∃ significant, c.frame.read c.state "significant@5006" = .ok (u64 significant) ∧
    significant ≤ max length 309

def number_overflows_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (begin finish : Nat),
    FunctionSummary lexerS3 a "number_overflows"
      (fun t => Entry LaserFragment.fn_938 before t ∧ Source a t ∧ Pool a t ∧
        NumberSlice a t.state.mem begin finish ∧
        Inputs t [("begin@4894", u64 begin), ("end@4907", u64 finish)])
      (returns fun vs t => (∃ b, vs = [.bool b]) ∧ NumberCounters t (finish-begin) ∧
        Effect LaserFragment.fn_938 before t (fun _ => False))

structure LexState where
  ntok : Nat
  nref : Nat
  depth : Nat
  line : Nat
  base : Nat
  seen : Nat
  first : Nat
  second : Nat
  deriving Repr

def LexState.values (stem : Name) (s : LexState) : List (Name × Value) :=
  [(stem++".ntok", u64 s.ntok), (stem++".nref", u64 s.nref),
   (stem++".depth", u64 s.depth), (stem++".line", u32 s.line),
   (stem++".base", u64 s.base), (stem++".seen", u64 s.seen),
   (stem++".first", u32 s.first), (stem++".second", u32 s.second)]

def LexState.names (stem : Name) : List Name :=
  [stem++".ntok", stem++".nref", stem++".depth", stem++".line",
   stem++".base", stem++".seen", stem++".first", stem++".second"]

def LexState.Bounded (a : EntryInput) (s : LexState) : Prop :=
  s.ntok ≤ a.tokenCapacity ∧ s.nref ≤ 20 ∧ s.depth ≤ a.n ∧
  s.line ≤ a.n+1 ∧ s.base ≤ a.n ∧ s.seen ≤ a.n ∧ s.first ≤ 41 ∧ s.second ≤ 41

/-- Credit counts available token slots within the proved 2n+1 bound. -/
def Credit (a : EntryInput) (committed available : Nat) : Prop :=
  committed + available ≤ 2*a.n+1 ∧ 2*a.n+1 ≤ a.tokenCapacity

/-- The tail may already contain old scratch; no initialization premise is imposed on it. -/
def TemplateTail (a : EntryInput) (committed scratch slots : Nat) : Prop :=
  committed ≤ scratch ∧ scratch + slots ≤ a.tokenCapacity ∧ a.tokenCapacity < 2^53

def frame_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (committed scratch slots index : Nat) (depth : BitVec 32),
    FunctionSummary lexerS3 a "frame"
      (fun t => Entry LaserFragment.fn_946 before t ∧ Tokens a t ∧
        TemplateTail a committed scratch slots ∧ scratch ≤ index ∧ index < scratch+slots ∧
        TokenPrefix a t committed ∧
        Inputs t [("at@1288", u64 index), ("depth@1298", .bits .w32 depth)])
      (returns fun vs t => vs = [] ∧ Effect LaserFragment.fn_946 before t (TokenRange a index 1) ∧
        Initialized t a.tokens (16*index) 16 ∧
        readToken t.state.mem a.tokens index = ⟨depth, 0, 0, 0⟩ ∧ TokenPrefix a t committed)

def emit_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (s : LexState) (kind begin finish col available : Nat),
    FunctionSummary lexerS3 a "emit"
      (fun t => Entry LaserFragment.fn_933 before t ∧ Tokens a t ∧ s.Bounded a ∧
        TokenPrefix a t s.ntok ∧ Credit a s.ntok available ∧
        kind ≤ 41 ∧ begin ≤ finish ∧ finish ≤ a.n ∧
        1 ≤ col ∧ col + (finish-begin) ≤ a.n+1 ∧
        (s.nref = 0 → 1 ≤ available) ∧
        Inputs t ([("kind@937", u32 kind), ("begin@948", u64 begin),
          ("end@961", u64 finish), ("col@972", u64 col)] ++ s.values "s@989"))
      (returns fun vs t =>
        let used := if s.nref = 0 then 1 else 0
        vs = [] ∧ Effect LaserFragment.fn_933 before t (TokenRange a s.ntok used)
          ["s@989.ntok"] ∧
        Inputs t (({ s with ntok := s.ntok+used }).values "s@989") ∧
        TokenPrefix a t (s.ntok+used) ∧ Credit a (s.ntok+used) (available-used) ∧
        (s.nref = 0 → readToken t.state.mem a.tokens s.ntok =
          ⟨BitVec.ofNat 32 begin, BitVec.ofNat 32 finish, BitVec.ofNat 32 s.line,
            BitVec.ofNat 32 (256*col) ||| BitVec.ofNat 32 kind⟩))

def template_end_contract (a : EntryInput) : Prop :=
  ∀ (before : Config) (start limit committed scratch slots : Nat),
    FunctionSummary lexerS3 a "template_end"
      (fun t => Entry LaserFragment.fn_947 before t ∧ Source a t ∧ Tokens a t ∧
        start < limit ∧ limit ≤ a.n ∧ limit+1 ≤ a.n+64 ∧
        TemplateTail a committed scratch slots ∧ limit-start ≤ slots ∧
        TokenPrefix a t committed ∧
        Inputs t [("start@1450", u64 start), ("limit@1463", u64 limit),
          ("scratch@1476", u64 scratch)])
      (returns fun vs t =>
        (vs = [.bool false, u64 0] ∨
          ∃ finish, vs = [.bool true, u64 finish] ∧ start < finish ∧ finish ≤ limit) ∧
        Effect LaserFragment.fn_947 before t (TokenRange a scratch (limit-start)) ∧
        TokenPrefix a t committed ∧
        (∀ i, i < limit-start →
          before.state.initialized (a.tokens + BitVec.ofNat 64 (16*(scratch+i))) = true →
          t.state.initialized (a.tokens + BitVec.ofNat 64 (16*(scratch+i))) = true))

/-- Proof-side loop invariant: every active frame is initialized before its top read.
Escapes may advance the cursor one beyond limit; active depth cannot exceed consumed bytes. -/
def TemplateInvariant (a : EntryInput) (c : Config)
    (start limit committed scratch cursor frames : Nat) : Prop :=
  start+1 ≤ cursor ∧ cursor ≤ limit+1 ∧ 1 ≤ frames ∧ frames ≤ limit-start ∧
  frames ≤ cursor-start ∧
  Inputs c [("i@1597", u64 cursor), ("frames@1544", u64 frames)] ∧
  TemplateTail a committed scratch (limit-start) ∧
  (readToken c.state.mem a.tokens scratch).start = 0 ∧
  (∀ j, j < frames → Initialized c a.tokens (16*(scratch+j)) 16 ∧
    (readToken c.state.mem a.tokens (scratch+j)).start.toNat ≤ cursor-start) ∧
  TokenPrefix a c committed

structure HelperSummaries (a : EntryInput) : Prop where
  space : space_contract a
  letter : letter_contract a
  digit : digit_contract a
  word : word_contract a
  hex : hex_contract a
  punct : punct_contract a
  «at» : at_contract a
  threshold_digit : threshold_digit_contract a
  trimmed_end : trimmed_end_contract a
  declaration : declaration_contract a
  ident_end : ident_end_contract a
  vendor_end : vendor_end_contract a
  number_overflows : number_overflows_contract a
  frame : frame_contract a
  emit : emit_contract a
  template_end : template_end_contract a

end Validator.Showcase.FragmentV1.Lexer
