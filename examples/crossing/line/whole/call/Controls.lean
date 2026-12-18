-- @ref LLP 0049.019.007#revised-experiment
import Checked
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable Visit
set_option maxRecDepth 16384
set_option maxHeartbeats 2500000

def seed := (((exactFit.args.set 7 1176).set 29 4456).set 30 9792)
def returned := (((seed.set 8 (value .exact)).set 0 0).set 30 1456).set 9 47
def runSetup (ops : List CallOp) :=
  Link.segment 16384 (pass .exact 1176 seed returned 16384 54321) ops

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
    Link.segment 16384 (sourceCpu .exact seed 16385 4) save = none ∧
    Link.segment 16385 (sourceCpu .exact seed 16384 4) save = none := by decide +kernel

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
    let pc := caller.origin+12
    let w := caller.words[3]?.getD 0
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
#print axioms overwrittenCount
#print axioms badSetup
#print axioms discipline
#print axioms relocations
#print axioms masks
end Line.Edit.Joint
