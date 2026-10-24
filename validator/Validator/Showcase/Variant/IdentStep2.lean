import Validator.Showcase.IdentStep

/-!
[inferred] Paired-block scanner with nibble intersection tables. A full loop
iteration consumes 32 bytes; a boundary in the first block skips the second.
EXT obtains lookahead from adjacent loads, including lane 15.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — the timed S1 re-proof variant.
-/
namespace Validator.Showcase.IdentStep2
open IdentStep

/-- [inferred] Class bits: 1/2 letters, 4 digits, 8 underscore, 16 hyphen,
32 space, 64 tab. Tables intersect the low and high nibble memberships. -/
def lowTable : V128 := pack 8 16 fun i =>
  BitVec.ofNat 8 (#[38,7,7,7,7,7,7,7,7,71,3,1,1,17,1,9][i]!)
def highTable : V128 := pack 8 16 fun i =>
  BitVec.ofNat 8 (#[64,0,48,4,1,10,1,2,0,0,0,0,0,0,0,0][i]!)

def constants : Stmt := block [
  i (.vconst 8 lowTable), i (.vconst 9 highTable), i (.splat 10 15),
  i (.splat 11 0), i (.splat 12 15), i (.splat 13 3),
  i (.splat 14 96), i (.splat 15 16)]

def classify (input output : VReg) : Stmt := block [
  i (.vbin .and 3 input 10), i (.vshr 4 input 4),
  i (.tbl 3 8 3), i (.tbl 4 9 4), i (.vbin .and output 3 4)]

def advance : Stmt := IdentStep.advance

def spaceBlock : Stmt := block [
  i (.bin .add 6 0 (.reg 1)), i (.vload 0 6), classify 0 2,
  i (.vbin .and 2 2 14), i (.vbin .eq 2 2 11), i (.vnot 2 2), advance]

def identBlock : Stmt := block [
  i (.bin .add 6 0 (.reg 1)), i (.vload 0 6),
  i (.bin .add 6 6 (imm 16)), i (.vload 1 6), i (.vext 7 0 1 1),
  classify 0 5, classify 7 6,
  i (.vbin .and 6 6 13), i (.vbin .eq 6 6 11), i (.vnot 6 6),
  i (.vbin .and 2 5 12), i (.vbin .eq 2 2 11), i (.vnot 2 2),
  i (.vbin .and 3 5 15), i (.vbin .eq 3 3 11), i (.vnot 3 3),
  i (.vbin .and 3 3 6), i (.vbin .or 2 2 3), advance]

/-- [inferred] The distance register reports 0..32 for the enclosing loop. -/
def paired (body : Stmt) : Stmt := .seq body
  (.ite (eq 5 16) (.seq body (i (.bin .add 5 5 (imm 16)))) .skip)
def spaceBody : Stmt := paired spaceBlock
def identBody : Stmt := paired identBlock

def scanning (body : Stmt) : Stmt :=
  .seq (i (.mov 5 (imm 32))) (.while (eq 5 32) body)

/-- [inferred] Entry also uses table flags: letters or underscore, mask 11. -/
def starts : Stmt := block [
  i (.bin .add 6 0 (.reg 1)), i (.vload 0 6), classify 0 2,
  i (.splat 6 11), i (.vbin .and 2 2 6), i (.umov 8 2 0),
  i (.mov 9 (imm 0)), i (.mov 10 (imm 1)), i (.select 9 (eq 8 0) 9 10)]

def program : Stmt := block [constants, scanning spaceBody, starts,
  .ite ⟨.ne, 9, imm 0⟩ (block [
    i (.mov 7 (.reg 1)), scanning identBody, emit]) .skip]

def run2 (m : Mem) (a : Spec.Args) : Option Spec.Result :=
  (exec (a.n + 2) program (initial m a)).map observe
end Validator.Showcase.IdentStep2
