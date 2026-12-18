-- @ref LLP 0049.019.007#derive-the-caller-obligations
import Demand
import Invoke
namespace Line.Edit.Joint.Probe
open ArmBlock ArmBlock.Link Laser.Portable Visit

-- Deliberately disagree on the channels, even on the low word.
-- The witness tests the universal adapter, not a real producer.
def init := exactFit.args.set 7 1176
def ret (n : Nat) := ((init.set 8 (pack n 13)).set 0 0).set 9 47
def dataAt : Memory := fun p => if p = 10004 then some 5 else none

inductive Miss where
  | stoppedAt (index : Option Nat)
  | lineX0 | capacityW1 | positionW3 | outputX4
  | countW2 (wanted actual : Nat) (sameAt : Option Nat)
  deriving Repr, DecidableEq

def diagnose (how : Channel) (xs : List CallOp) : Option Miss :=
  let s := sourceCpu .exact init 16384 0
  match enter 16384 0 xs s with
  | none => some (.stoppedAt (stopped 16384 0 s (lead xs)))
  | some a =>
    let i := (lead xs).length+1
    let ops := lead (after xs)
    let u := a.back (ret 3) dataAt
    match Link.resume 16384 xs u with
    | none => some (.stoppedAt (stopped 16384 i u ops))
    | some b =>
      let n := countFrom how (ret 3) 5
      if b.regs.r 0 != 8192 then some .lineX0
      else if W (b.regs.r 1) != W (init.r 3) then some .capacityW1
      else if W (b.regs.r 2) != n then
        let same := match how with
          | .packed => firstSame 16384 i u (a.back (ret 7) dataAt) ops
          | .cell => none
        some (.countW2 n (W (b.regs.r 2)) same)
      else if W (b.regs.r 3) != W (init.r 7) then some .positionW3
      else if b.regs.r 4 != 10008 then some .outputX4
      else none

-- A concrete miss refutes the contract. No converse. The location
-- describes the witness executions and never authorizes a schedule.
theorem clean {how xs} (h : Supplies how xs) : diagnose how xs = none := by
  obtain ⟨a,pre,_,_,_,_,next⟩ := h init 16384 0 (original .exact 0) (by decide)
  obtain ⟨b,post,d⟩ := next (ret 3) dataAt 5 rfl rfl rfl
  unfold diagnose
  simp only [sourceCpu,pre,post]
  simp [d.line,d.cap,d.used,d.pos,d.out]

theorem refused {how xs} (bad : diagnose how xs ≠ none) : ¬ Supplies how xs :=
  fun h => bad (clean h)

#print axioms refused
end Line.Edit.Joint.Probe
