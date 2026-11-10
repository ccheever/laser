/-!
[inferred] The serial reference for JSON tier (ii) structural indexing, without
UTF-8 validation (UTF-8 is proved separately and runs as its own pass in the
`d-separate` arm). It transcribes the paragraph of `showcase/json/CONTRACT.md`
that begins "More precisely, a quote is escaped when…", plus tier (ii)'s two
lexical refusals and its nonempty-index rule. One byte at a time, five bits of
state, at most one emitted position per byte.

-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — what qualifies: fixed-width state, loop-free step, bounded emission, finish
-/
namespace Derive.Json

abbrev Byte := BitVec 8

def quote : Byte := 0x22
def backslash : Byte := 0x5C
def space : Byte := 0x20

/-- RFC 8259 `ws`. -/
def isWs (b : Byte) : Bool := b == 0x20 || b == 0x09 || b == 0x0A || b == 0x0D

/-- `[ ] { } : ,` -/
def isOp (b : Byte) : Bool :=
  b == 0x5B || b == 0x5D || b == 0x7B || b == 0x7D || b == 0x3A || b == 0x2C

/-- A raw control byte, U+0000–U+001F. -/
def isCtrl (b : Byte) : Bool := b.ult 0x20

structure State where
  /-- An odd run of backslashes immediately precedes the next byte. -/
  escaped : Bool
  /-- An unescaped quote has opened a string that has not closed. -/
  inside : Bool
  /-- The previous byte is whitespace, an operator or an unescaped quote,
  or there is no previous byte. -/
  boundary : Bool
  /-- A raw control byte occurred inside a string. -/
  failed : Bool
  /-- Some position has been emitted. -/
  any : Bool
deriving DecidableEq, Repr, Inhabited

def init : State :=
  { escaped := false, inside := false, boundary := true, failed := false, any := false }

def unescapedQuote (s : State) (b : Byte) : Bool := b == quote && !s.escaped

/-- Whether this byte's position belongs to the index, from the state before it.
Inside a string the byte is an interior byte or the closing quote: discarded.
Outside, operators are emitted, and any other non-whitespace byte (a scalar
start or an opening quote) is emitted when its predecessor is a boundary. -/
def emit (s : State) (b : Byte) : Bool :=
  !s.inside && (isOp b || (!isWs b && s.boundary))

def step (s : State) (b : Byte) : State :=
  let q := unescapedQuote s b
  { escaped := b == backslash && !s.escaped
    inside := s.inside != q
    boundary := isWs b || isOp b || q
    failed := s.failed || (s.inside && isCtrl b)
    any := s.any || emit s b }

/-- End of input: refuse a raw control in a string, an unterminated string
(unbalanced unescaped quotes), or an empty index. -/
def accept (s : State) : Bool := !s.failed && !s.inside && s.any

/-- The fold, with the emitted positions accumulated in order. -/
def scan : State → Nat → Array Nat → List Byte → State × Array Nat
  | s, _, acc, [] => (s, acc)
  | s, i, acc, b :: bs => scan (step s b) (i + 1) (if emit s b then acc.push i else acc) bs

/-- Tier (ii) without UTF-8: the ordered positions, or `none` for refusal.
No end sentinel belongs to the result. -/
def reference (input : List Byte) : Option (List Nat) :=
  let (s, out) := scan init 0 #[] input
  if accept s then some out.toList else none

/-- The contract's input cap, 64 MiB. -/
def maxLength : Nat := 64 * 1024 * 1024

end Derive.Json
