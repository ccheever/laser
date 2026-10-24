import Validator.Core

/-!
[observed] `ladder/02-lexer/SPEC.md`, Tokens/Identifier, and the fresh Rust
arm's `ident_end` define the byte rules below. Rust's intra-line loop skips
both space and tab (`rust/src/lib.rs`, `tokenize_all`). Vendor prefixes are
excluded by the assigned S1 hot-step contract.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compact spans.
-/
namespace Validator.Showcase
namespace Spec

/-- [observed] ASCII only: both inclusive ranges, no Unicode letter test. -/
def letter (b : Byte) : Bool := (65 ≤ b && b ≤ 90) || (97 ≤ b && b ≤ 122)
def first (b : Byte) : Bool := letter b || b == 95
def space (b : Byte) : Bool := b == 32 || b == 9
/-- [observed] A hyphen is admitted only when its *next* byte is a letter. -/
def continues (b next : Byte) : Bool :=
  letter b || (48 ≤ b && b ≤ 57) || b == 95 || (b == 45 && letter next)

/-- [inferred] Plain bounded byte-by-byte scan; the budget is bytes remaining.
Unlike the fragment this has no blocks, vectors, masks or bit operations. -/
def scan (keep : Nat → Bool) : Nat → Nat → Nat
  | 0, p => p
  | k + 1, p => if keep p then scan keep k (p + 1) else p

structure Args where
  src : Addr
  n : Nat
  p : Nat
  line : BitVec 32
  lineStart : Nat
  out : Addr

/-- [inferred] `lineStart ≤ p` states the ordinary well-formed line cursor
invariant. `line` is already a u32. The disjoint readable region includes
padding. No content restrictions are imposed on non-padding input bytes. -/
structure Contract (m : Mem) (a : Args) : Prop where
  size : a.n ≤ 16777214
  cursor : a.p < a.n
  lineStart : a.lineStart ≤ a.p
  srcNoWrap : a.src.toNat + a.n + 64 < 2^64
  outNoWrap : a.out.toNat + 16 < 2^64
  disjoint : a.src.toNat + a.n + 64 ≤ a.out.toNat ∨
    a.out.toNat + 16 ≤ a.src.toNat
  padding : ∀ i, a.n ≤ i → i < a.n + 64 → m (a.src + BitVec.ofNat 64 i) = 10

def byteAt (m : Mem) (a : Args) (p : Nat) : Byte := m (a.src + BitVec.ofNat 64 p)

/-- [inferred] Two little-endian u64 stores encode four consecutive u32
fields: start, end, line, ((1-based byte column << 8) | ident-kind=1).
All offsets are relative to src. There is no end_col field. -/
def writeIdent (m : Mem) (a : Args) (start finish : Nat) : Mem :=
  let lo : BitVec 64 := (BitVec.ofNat 64 finish <<< 32) ||| BitVec.ofNat 64 start
  let col := start - a.lineStart + 1
  let hi : BitVec 64 := (BitVec.ofNat 64 col <<< 40) |||
    a.line.setWidth 64 ||| (1#64 <<< 32)
  (m.writeLE a.out 8 lo).writeLE (a.out + 8) 8 hi

structure Result where
  cursor : Nat
  wrote : Bool
  mem : Mem

/-- [inferred] Functional specification, independent of the fragment interpreter. -/
def step (m : Mem) (a : Args) : Result :=
  let q := scan (fun i => space (byteAt m a i)) (a.n - a.p) a.p
  if first (byteAt m a q) then
    let e := scan (fun i => continues (byteAt m a i) (byteAt m a (i+1))) (a.n-q) q
    ⟨e, true, writeIdent m a q e⟩
  else ⟨q, false, m⟩
end Spec
end Validator.Showcase
