import Validator.Showcase.Fragment
import Validator.Showcase.Spec

/-!
[inferred] S1's explicit register program. Constants are hoisted out of both
loops. Each full iteration advances 16 bytes; the final iteration advances
0..15. The second identifier load starts one byte later, handling a hyphen
at lane 15 without a scalar tail. Newline padding stops both loops.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — the real scanning step of S1.
-/
namespace Validator.Showcase
namespace IdentStep

/-- [inferred] Register ABI for the hand lowering; remaining registers are scratch.
x0=src, x1=cursor/result, x2=output, x3=line, x4=line_start,
x5=block distance, x6=address, x7=token start, x8=byte,
x9=token-written/result, x10=scratch, x11/12=output words. -/
def initial (m : Mem) (a : Spec.Args) : State :=
  ⟨fun r => match r.val with
    | 0 => a.src | 1 => BitVec.ofNat 64 a.p | 2 => a.out
    | 3 => a.line.setWidth 64 | 4 => BitVec.ofNat 64 a.lineStart | _ => 0,
    fun _ => 0, m⟩

def observe (s : State) : Spec.Result := ⟨(s.x 1).toNat, s.x 9 != 0, s.mem⟩

def i (ins : Instr) : Stmt := .inst ins
def imm (n : Nat) : Arg := .imm (BitVec.ofNat 12 n)
def eq (r : XReg) (n : Nat) : Cond := ⟨.eq, r, imm n⟩

def constants : Stmt := block [
  i (.splat 8 32), i (.splat 9 9), i (.splat 10 95), i (.splat 11 96),
  i (.splat 12 123), i (.splat 13 47), i (.splat 14 58), i (.splat 15 45)]

/-- [inferred] ASCII case fold; two unsigned comparisons and AND. -/
def alpha (input output : VReg) : Stmt := block [
  i (.vbin .or 5 input 8), i (.vbin .gt output 5 11),
  i (.vbin .gt 3 12 5), i (.vbin .and output output 3)]

def advance : Stmt := block [
  i (.vnot 2 2), i (.shrn 5 2), i (.ctz 5 5), i (.lsr 5 5 2),
  i (.bin .add 1 1 (.reg 5))]

def spaceBody : Stmt := block [
  i (.bin .add 6 0 (.reg 1)), i (.vload 0 6),
  i (.vbin .eq 2 0 8), i (.vbin .eq 3 0 9), i (.vbin .or 2 2 3), advance]

def identBody : Stmt := block [
  i (.bin .add 6 0 (.reg 1)), i (.vload 0 6),
  i (.bin .add 6 6 (imm 1)), i (.vload 1 6),
  alpha 0 2, alpha 1 6,
  i (.vbin .gt 3 0 13), i (.vbin .gt 4 14 0), i (.vbin .and 3 3 4),
  i (.vbin .or 2 2 3), i (.vbin .eq 3 0 10), i (.vbin .or 2 2 3),
  i (.vbin .eq 3 0 15), i (.vbin .and 3 3 6), i (.vbin .or 2 2 3), advance]

def scanning (body : Stmt) : Stmt :=
  .seq (i (.mov 5 (imm 16))) (.while (eq 5 16) body)

/-- [inferred] The entry test excludes vendor prefixes and digits. -/
def starts : Stmt := block [
  i (.bin .add 6 0 (.reg 1)), i (.load .b 8 6), i (.mov 9 (imm 0)),
  .ite (eq 8 95) (i (.mov 9 (imm 1))) (block [
    i (.bin .or 8 8 (imm 32)), i (.bin .sub 8 8 (imm 97)),
    .ite ⟨.ls, 8, imm 25⟩ (i (.mov 9 (imm 1))) .skip])]

def emit : Stmt := block [
  i (.lsl 11 1 32), i (.bin .or 11 11 (.reg 7)), i (.store .x 11 2),
  i (.bin .sub 10 7 (.reg 4)), i (.bin .add 10 10 (imm 1)),
  i (.lsl 12 10 40), i (.bin .or 12 12 (.reg 3)),
  i (.movWide 10 1 2), i (.bin .or 12 12 (.reg 10)),
  i (.bin .add 6 2 (imm 8)), i (.store .x 12 6)]

def program : Stmt := block [constants, scanning spaceBody, starts,
  .ite ⟨.ne, 9, imm 0⟩ (block [
    i (.mov 7 (.reg 1)), scanning identBody, emit]) .skip]

/-- [inferred] This is an executable fuel choice, not an unproved termination
assertion: StepProof proves it sufficient under Spec.Contract. -/
def run (m : Mem) (a : Spec.Args) : Option Spec.Result :=
  (exec (a.n + 2) program (initial m a)).map observe
end IdentStep
end Validator.Showcase
