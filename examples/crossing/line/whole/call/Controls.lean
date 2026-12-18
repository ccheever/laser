-- @ref LLP 0049.019.007#revised-experiment
import Checked
import Probe
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable Visit
set_option maxRecDepth 16384

-- Fixed model inputs for mutation controls only, independent of the
-- linked caller's actual schedule.
def save : List CallOp := [.push 32,.frame,.spill false 3 7 16]

def setupOps (reload clear : Bool) : List CallOp :=
  (if clear then [.move 8 0] else []) ++
  [.spill true 1 3 16,.pop 32,.move 0 2,
    if reload then .load 2 6 4 else .shift 2 8 32,.offset 4 6 8]

def schedule (reload clear : Bool) :=
  save ++ [.branch true writer.symbol] ++ setupOps reload clear ++ [.branch false mainEntry.symbol]

def seed := (((exactFit.args.set 7 1176).set 29 4456).set 30 9792)
def returned := (((seed.set 8 (value .exact)).set 0 0).set 30 1456).set 9 47
def runSetup (ops : List CallOp) :=
  (enter 16384 0 (schedule false false) (sourceCpu .exact seed 16384 54321 32)).bind fun a =>
    Link.segment 16384 (a.back returned (marked 54321 (view .exact 1176).env.read)) ops

def field (ops : List CallOp) (j : Nat) := (runSetup ops).map fun t => t.regs.r j

-- Same setup and successful return. The value in x8 is dead after
-- the extra move. Only the reload gets the published count.
theorem overwrittenCount :
    field (setupOps false false) 2 = some 48 ∧ field (setupOps true false) 2 = some 48 ∧
    field (setupOps false true) 2 = some 0 ∧ field (setupOps true true) 2 = some 48 ∧
    (view .exact 1176).spec = 48 ∧
    field (setupOps false true) 2 ≠ some (view .exact 1176).n := by decide +kernel

theorem badSetup :
    let shuffle := .spill true 3 1 16 :: (setupOps false false).drop 1
    let stale := (setupOps false false).set 3 (.move 2 9)
    let lost := (setupOps false false).eraseIdx 1
    field shuffle 1 = some 1176 ∧ field shuffle 3 = some 48 ∧
    field stale 2 = some 47 ∧ field stale 2 ≠ some (view .exact 1176).n ∧
    field (setupOps false false) 30 = some 9792 ∧ field lost 30 ≠ some 9792 ∧
    Link.segment 16384 (sourceCpu .exact seed 16385 4 32) save = none ∧
    Link.segment 16385 (sourceCpu .exact seed 16384 4 32) save = none := by decide +kernel

theorem discipline :
    balanced 0 false [] (schedule false false) = true ∧
    balanced 0 false [] ((schedule false false).eraseIdx 5) = false ∧
    balanced 0 false [] ((schedule false false).set 5 (.pop 48)) = false ∧
    balanced 0 false [] ((schedule false false).set 4 (.spill true 1 3 20)) = false ∧
    balanced 0 false [] ((schedule false false).set 2 (.spill false 3 7 12)) = false ∧
    balanced 0 false [] ((schedule false false).set 2 (.spill false 3 7 28)) = false ∧
    ¬apart 10000 32 10000 16 ∧ ¬apart 8384 32 8192 (4*52) ∧
    ¬apart caller.origin 32 caller.origin caller.bytes := by unfold apart; decide +kernel

-- PC-relative targets must name the beginning. Even a valid opcode
-- with a nearby target or the wrong link bit must fail.
theorem relocations :
    let i := (lead caller.ops).length
    let pc := caller.origin+4*i
    let w := caller.words[i]?.getD 0
    let op := CallOp.branch true writer.symbol
    op.check linkedEntries pc w false = true ∧
    op.check linkedEntries pc (w+1) false = false ∧
    op.check linkedEntries pc (w-2147483648) false = false ∧
    op.check linkedEntries pc 0xd63f0100 false = false ∧
    op.check linkedEntries pc 0x94000000 false = false ∧
    op.check [mainEntry] pc w false = false ∧
    op.check [{writer with origin := pc+134217728}] pc 0x96000000 false = false ∧
    {caller with offset := writer.offset}.checked linkedEntries = false ∧
    {caller with origin := mainEntry.origin}.checked linkedEntries = false := by decide +kernel

theorem masks :
    let small := Inputs.Mask.mk (fun _ => false) (fun i => i == 1) (fun _ => false) false
    Inputs.needs small (.copy 2 1) = true ∧ Inputs.needs small (.copyWide 2 1) = false ∧
    Inputs.needs small (.ccmp 1 1 .eq 0) = false ∧
    Inputs.needs live (.insertDouble 1 2 false) = false ∧
    Inputs.needs live (.copy 0 7) = false ∧
    Inputs.needs live (.keepWord 7 true 1) = false ∧
    Inputs.needs live (.load 1 2 (.index 7 2)) = false ∧
    Inputs.needs live.flags (.csinc 1 31 31 .hi) = true := by decide +kernel
-- Every successful image must also fail the opposite, explicit
-- implementation demand. The counterexample is checked in the kernel.
def other : Channel := match requested with
  | .packed => .cell
  | .cell => .packed

theorem distinct : ¬ Supplies other caller.ops reservation := Probe.refused (by decide +kernel)

-- A load alone cannot tell us which channel provides the argument.
theorem unusedLoad : Supplies .packed
    [.push 32,.frame,.spill false 7 3 24,.branch true [],.load 9 6 4,
     .offset 4 6 8,.move 0 2,.shift 2 8 32,.spill true 3 1 24,.pop 32,.branch false []] 32 := by
  supply

theorem challenges :
    let base := schedule false false
    let extra (ops : List CallOp) := base.take 4 ++ ops ++ base.drop 4
    let probe := fun xs => Probe.diagnose .packed xs 32
    probe (base.set 4 (.spill true 3 1 16)) = some .capacityW1 ∧
    probe (base.set 7 (.move 2 9)) = some (.countW2 3 47 none) ∧
    probe (base.set 7 (.move 2 8)) = some (.countW2 3 13 none) ∧
    probe (extra [.move 10 8,.move 8 0,.move 10 0]) = some (.countW2 3 0 (some 6)) ∧
    probe (extra [.spill false 8 0 24,.move 8 0]) = some (.countW2 3 0 (some 5)) ∧
    probe (base.set 4 (.spill true 1 3 24)) = some (.stoppedAt (some 4)) ∧
    Probe.diagnose .cell (base.set 7 (.load 2 6 0)) 32 = some (.stoppedAt (some 7)) ∧
    Probe.diagnose .cell ((schedule true false).set 6 (.move 6 2)) 32 = some (.stoppedAt (some 7)) ∧
    writable (.move 19 0) = false ∧ writable (.spill true 1 19 16) = false := by
  decide +kernel

#print axioms distinct
#print axioms challenges
#print axioms unusedLoad
#print axioms overwrittenCount
#print axioms badSetup
#print axioms discipline
#print axioms relocations
#print axioms masks
end Line.Edit.Joint
