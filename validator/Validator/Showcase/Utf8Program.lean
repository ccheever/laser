import Validator.Showcase.FragmentExt

/-!
[inferred] Register program for the frozen arm-d lookup4 image. No correctness
theorem is asserted here. Tables and instruction order follow validate.s.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — frozen fragment IR is the source boundary.
-/
namespace Validator.Showcase.Utf8Program
open FragmentExt

/-- [inferred] Scalar locals map identically. Vector locals 0..7 map to v0..v7;
locals 8..23 map to v16..v31, avoiding Apple ABI preserved v8..v15. -/
def physicalV (r : VReg) : Fin 32 :=
  ⟨if r.val < 8 then r.val else r.val + 8, by split <;> omega⟩

def h1 : VReg := 8
def l1 : VReg := 9
def h2 : VReg := 10
def nibble : VReg := 11
def e0 : VReg := 12
def f0 : VReg := 13
def highBit : VReg := 14
def maxBytes : VReg := 15
def prev : VReg := 16
def err : VReg := 17
def inc : VReg := 18
def tmp : VReg := 19

def bytes (xs : Vector Nat 16) : V128 := pack 8 16 fun i => BitVec.ofNat 8 xs[i % 16]

def high1Table : V128 := bytes
  #v[2,2,2,2,2,2,2,2,128,128,128,128,33,1,21,73]
def low1Table : V128 := bytes
  #v[231,163,131,131,139,203,203,203,203,203,203,203,203,219,203,203]
def high2Table : V128 := bytes
  #v[1,1,1,1,1,1,1,1,230,174,186,186,1,1,1,1]
def maxTable : V128 := bytes
  #v[255,255,255,255,255,255,255,255,255,255,255,255,255,239,223,191]
def indexTable (start : Nat) : V128 := pack 8 16 fun j => BitVec.ofNat 8 (start+j)

/-- [inferred] Pool order is image word 196 through 243, four words per value. -/
def pool : List V128 := [high1Table, low1Table, high2Table, splat 15,
  splat 224, splat 240, splat 128, maxTable,
  indexTable 0, indexTable 16, indexTable 32, indexTable 48]

def imm (n : Nat) : Arg := .imm (BitVec.ofNat 12 n)
def eq (r : XReg) (n : Nat) : Showcase.Cond := ⟨.eq, r, imm n⟩

def constants : FragmentExt.Stmt := FragmentExt.block [
  i (.vconst h1 high1Table), i (.vconst l1 low1Table), i (.vconst h2 high2Table),
  i (.vconst nibble (splat 15)), i (.vconst e0 (splat 224)),
  i (.vconst f0 (splat 240)), i (.vconst highBit (splat 128)),
  i (.vconst maxBytes maxTable), i (.splat prev 0), i (.splat err 0), i (.splat inc 0)]

/-- [inferred] Exactly the 17-instruction `check` macro, instantiated eight times. -/
def check (input previous : VReg) : FragmentExt.Stmt := FragmentExt.block [
  i (.vext 4 previous input 15), i (.vext 5 previous input 14),
  i (.vext 6 previous input 13), i (.vshr 7 4 4),
  i (.vbin .and 4 4 nibble), i (.tbl 7 h1 7), i (.tbl 4 l1 4),
  i (.vshr tmp input 4), i (.tbl tmp h2 tmp),
  i (.vbin .and 4 4 7), i (.vbin .and 4 4 tmp),
  i (.vbin .ge 5 5 e0), i (.vbin .ge 6 6 f0),
  .inst (.vxor 5 5 6), i (.vbin .and 5 5 highBit),
  .inst (.vxor 4 4 5), i (.vbin .or err err 4)]

def checkFour : FragmentExt.Stmt := FragmentExt.block
  [check 0 prev, check 1 0, check 2 1, check 3 2]

def loads : FragmentExt.Stmt := FragmentExt.block [
  i (.vload 0 0), .inst (.vloadOffset 1 0 1),
  .inst (.vloadOffset 2 0 2), .inst (.vloadOffset 3 0 3)]

def advance : FragmentExt.Stmt := i (.bin .add 0 0 (imm 64))

def ascii : FragmentExt.Stmt := FragmentExt.block [i (.vbin .or err err inc), advance]
def nonascii : FragmentExt.Stmt := FragmentExt.block [checkFour,
  i (.vbin .gt inc 3 maxBytes), i (.vbin .or prev 3 3), advance]

def loopBody : FragmentExt.Stmt := .seq (FragmentExt.block [loads,
  i (.vbin .or 4 0 1), i (.vbin .or 5 2 3), i (.vbin .or 4 4 5),
  .inst (.umax 4 4), .inst (.fmov32 2 4)]) (.bitIf 2 7 nonascii ascii)

/-- [inferred] Separate entry guard and bottom test allow duplicated latches
without a loop-header test. Proof will need one body invariant and two local
latch cases; no new arbitrary-jump semantics or control-flow invariant. -/
def fullBlocks : FragmentExt.Stmt := .ite ⟨.eq, 0, .reg 3⟩ .skip
  (.doWhile ⟨.lo, 0, .reg 3⟩ loopBody)

def tailMasks : FragmentExt.Stmt := FragmentExt.block [
  i (.vconst 20 (indexTable 0)), i (.vconst 21 (indexTable 16)),
  i (.vconst 22 (indexTable 32)), i (.vconst 23 (indexTable 48)),
  i (.dup 4 1), i (.vbin .gt 20 4 20), i (.vbin .gt 21 4 21),
  i (.vbin .gt 22 4 22), i (.vbin .gt 23 4 23),
  i (.vbin .and 0 0 20), i (.vbin .and 1 1 21),
  i (.vbin .and 2 2 22), i (.vbin .and 3 3 23)]

def finish : FragmentExt.Stmt := FragmentExt.block [
  i (.vbin .gt inc 3 maxBytes), i (.vbin .or err err inc),
  .inst (.umax 4 err), .inst (.fmov32 2 4), .inst (.cset32 0 (eq 2 0))]

def program : FragmentExt.Stmt := FragmentExt.block [constants,
  .inst (.andImm 3 1 ⟨57,58⟩), i (.bin .add 3 0 (.reg 3)),
  .inst (.andImm 1 1 ⟨5,0⟩), fullBlocks,
  loads, tailMasks, checkFour, finish]

structure Args where
  src : Addr
  n : Nat

/-- [inferred] Source plus 64 bytes is readable and does not wrap. Padding
contents are unrestricted. Total Mem alone cannot express physical readability,
so it is an explicit predicate; Utf8Lower.MemorySafeRun proves every source
byte loaded satisfies it. -/
structure Contract (readable : Addr → Prop) (a : Args) : Prop where
  noWrap : a.src.toNat + a.n + 64 ≤ 2^64
  sourceReadable : ∀ j, j < a.n + 64 → readable (a.src + BitVec.ofNat 64 j)

def initial (m : Mem) (a : Args) : State :=
  ⟨fun r => if r = 0 then a.src else if r = 1 then BitVec.ofNat 64 a.n else 0,
   fun _ => 0, m⟩

def observe (s : State) : Bool := s.x 0 != 0

/-- [inferred] Fuel is full-block count plus one. Its sufficiency is tested,
not proved in phase 1. Return is the zero-extended boolean in x0. -/
def runState (m : Mem) (a : Args) : Option State :=
  FragmentExt.exec (a.n / 64 + 1) program (initial m a)
def run (m : Mem) (a : Args) : Option Bool := (runState m a).map observe
end Validator.Showcase.Utf8Program
