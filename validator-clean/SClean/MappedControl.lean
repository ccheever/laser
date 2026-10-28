import SClean.ControlSelection

/-!
[inferred] Actual retained control steps follow the shrinking position map.
Predicate equality is explicit; ControlSelection derives it from interpreted
certificate facts. Destination bounds are source-code bounds, not target
positions assumed injective across deleted words.
-- @ref LLP 0002.003#34-producers — connect relocated branch offsets to actual next PCs.
-/
namespace SClean.MappedControl
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_relative (base : Addr) (index next : Nat) (offset : Addr)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    (base+BitVec.ofNat 64 (4*index))+offset = base+BitVec.ofNat 64 (4*next) := by
  have equal : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next) := by
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using congrArg (BitVec.ofNat 64) destination
  rw [BitVec.add_assoc,equal]

theorem source_next (base : Addr) (index : Nat) :
    (base+BitVec.ofNat 64 (4*index))+4 = base+BitVec.ofNat 64 (4*(index+1)) := by
  simp only [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
  rfl

theorem selected (sourceBase targetBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State) (predicate : Bool)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (bound : index < 8985) (retained : Position.kept index = true)
    (nextBound : next < 8985)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    (if predicate then source.pc+offset else source.pc+4) =
        sourceBase+BitVec.ofNat 64 (4*(if predicate then next else index+1)) ∧
    (if predicate then target.pc+Position.displacement index offset else target.pc+4) =
        targetBase+BitVec.ofNat 64 (4*Position.point (if predicate then next else index+1)) := by
  cases predicate with
  | false =>
    simp only [Bool.false_eq_true,↓reduceIte,sourcePC,targetPC]
    exact ⟨source_next sourceBase index,ControlExecution.sequential targetBase index bound retained⟩
  | true =>
    simp only [↓reduceIte,sourcePC,targetPC]
    exact ⟨source_relative sourceBase index next offset destination,
      ControlExecution.relative targetBase index next offset nextBound destination⟩

theorem conditional (sourceBase targetBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State) (condition : BitVec 4)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (bound : index < 8985) (retained : Position.kept index = true) (nextBound : next < 8985)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next)
    (flags : source.flags = target.flags) :
    (Arm64.exec (.branchCond condition offset) source).pc =
        sourceBase+BitVec.ofNat 64 (4*(if Arm64.condition source.flags condition then next else index+1)) ∧
    (Arm64.exec (.branchCond condition (Position.displacement index offset)) target).pc =
        targetBase+BitVec.ofNat 64 (4*Position.point (if Arm64.condition source.flags condition then next else index+1)) := by
  simpa only [Arm64.exec,←flags] using selected sourceBase targetBase index next offset source target
    (Arm64.condition source.flags condition) sourcePC targetPC bound retained nextBound destination

theorem comparison (sourceBase targetBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State) (width : Arm64.Width) (nonzero : Bool) (register : Arm64.Reg)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (bound : index < 8985) (retained : Position.kept index = true) (nextBound : next < 8985)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next)
    (equal : source.read width register = target.read width register) :
    (Arm64.exec (.compareBranch width nonzero register offset) source).pc =
        sourceBase+BitVec.ofNat 64 (4*(if ((source.read width register != 0) == nonzero) then next else index+1)) ∧
    (Arm64.exec (.compareBranch width nonzero register (Position.displacement index offset)) target).pc =
        targetBase+BitVec.ofNat 64 (4*Position.point (if ((source.read width register != 0) == nonzero) then next else index+1)) := by
  simpa only [Arm64.exec,←equal] using selected sourceBase targetBase index next offset source target
    (((source.read width register != 0) == nonzero)) sourcePC targetPC bound retained nextBound destination

theorem test (sourceBase targetBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State) (nonzero : Bool) (register : Arm64.Reg) (bit : Nat)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (bound : index < 8985) (retained : Position.kept index = true) (nextBound : next < 8985)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next)
    (equal : source.readX register = target.readX register) :
    (Arm64.exec (.testBranch nonzero register bit offset) source).pc =
        sourceBase+BitVec.ofNat 64 (4*(if ((source.readX register).getLsbD bit == nonzero) then next else index+1)) ∧
    (Arm64.exec (.testBranch nonzero register bit (Position.displacement index offset)) target).pc =
        targetBase+BitVec.ofNat 64 (4*Position.point (if ((source.readX register).getLsbD bit == nonzero) then next else index+1)) := by
  simpa only [Arm64.exec,←equal] using selected sourceBase targetBase index next offset source target
    (((source.readX register).getLsbD bit == nonzero)) sourcePC targetPC bound retained nextBound destination

theorem branch (sourceBase targetBase : Addr) (index next : Nat) (offset : Addr)
    (source target : Arm64.State) (link : Bool)
    (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index)) (nextBound : next < 8985)
    (destination : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next) :
    (Arm64.exec (.branch link offset) source).pc = sourceBase+BitVec.ofNat 64 (4*next) ∧
    (Arm64.exec (.branch link (Position.displacement index offset)) target).pc = targetBase+BitVec.ofNat 64 (4*Position.point next) := by
  change source.pc+offset = _ ∧ target.pc+Position.displacement index offset = _
  rw [sourcePC,targetPC]
  exact ⟨source_relative sourceBase index next offset destination,
    ControlExecution.relative targetBase index next offset nextBound destination⟩

#print axioms conditional
#print axioms comparison
#print axioms test
#print axioms branch
end SClean.MappedControl
