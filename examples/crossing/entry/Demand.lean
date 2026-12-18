-- @ref LLP 0049.019.007#derive-the-caller-obligations
import Legs
namespace ArmBlock.Link
open Laser.Portable

-- Diagnostics for two concrete executions with different register
-- inputs. Compare the GPRs and the entire live private bank after
-- each instruction. Local operations do not modify data memory,
-- SIMD or flags. Report a word index, counting from zero.
def sameBank : Option Saved → Option Saved → Bool
  | none,none => true
  | some a,some b =>
    a.size == b.size && a.fp == b.fp && a.lr == b.lr &&
      (List.range (a.size/4)).all fun i => a.words (4*i) == b.words (4*i)
  | _,_ => false

def sameLocal (s t : Cpu) :=
  s.sp == t.sp && sameBank s.saved t.saved &&
    (List.range 31).all fun j => s.regs.r j == t.regs.r j

def firstSame (bottom : Nat) : Nat → Cpu → Cpu → List CallOp → Option Nat
  | _,_,_,[] => none
  | i,s,t,op::ops => do
    let a ← localStep bottom s op
    let b ← localStep bottom t op
    if sameLocal a b then some i else firstSame bottom (i+1) a b ops

def stopped (bottom : Nat) : Nat → Cpu → List CallOp → Option Nat
  | _,_,[] => none
  | i,s,op::ops =>
    match localStep bottom s op with
    | none => some i
    | some t => stopped bottom (i+1) t ops

end ArmBlock.Link
