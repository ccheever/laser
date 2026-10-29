import STune.Split.Memory.Access

/-!
[inferred] Retained ordinary accesses in the clean trace inherit real caller
provenance from the preceding cleanup cursor. Address equality is derived
from that cursor's interpreted expressions, including its read-mode check.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify actual ordinary reads and protection of saved links.
-/
namespace STune.Split.Memory.Precedent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open SClean.Interpretation SClean.Expressions
open SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem common_address (run : SClean.Split.Run) (head : List Instr) (target : FragmentV1Machine.State)
    (cursor : Cursor run (SClean.Split.Memory.Replay.stateAt run head) target)
    (load : Bool) (size : Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (sourceEq : cursor.instruction = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nextEq : cursor.next = some (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (notPool : cursor.index ≠ 4996) :
    (SClean.Split.Memory.Replay.stateAt run head).machine.x rn = target.machine.x rn := by
  have sourceChecked := cursor.certificate.source cursor.offset cursor.bound
  have sourceEffects := (SClean.DemandSound.valid cursor.row cursor.instruction sourceChecked.2.2).checked
  have targetDemand := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  rw [sourceEq] at sourceEffects
  change SClean.TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow cursor.next = true at targetDemand
  rw [nextEq] at targetDemand
  cases load with
  | false =>
    obtain ⟨result,after,checked,_afterEq,_ran⟩ := cursor.symbolic_step
    rw [sourceEq,nextEq] at checked
    exact (store_operands cursor.row cursor.targetRow cursor.nextDemand (SClean.Tables.interpret cursor.before)
      result cursor.index (sourcePool run.base) (targetPool run.a) run.a.frames
      (SClean.Split.Memory.Replay.stateAt run head).machine target.machine size rt rn offset nonframe ordinary scalar
      cursor.meaning sourceEffects _ targetDemand checked).2.1
  | true =>
    have mode := LoadModeTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found
      cursor.certificate.demands cursor.certificate.loads cursor.offset cursor.bound
      (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
      (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
    change LoadMode.row cursor.index cursor.instruction cursor.next cursor.targetRow.out
      (SClean.Tables.interpret cursor.before) = true at mode
    rw [sourceEq,nextEq] at mode
    have notBase : Recipe.reg rn ≠ (6 : Reg) := by
      intro equal
      exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat equal)
    simp only [LoadMode.row,bne_iff_ne,Recipe.reg_toNat] at mode
    rw [if_pos notBase,if_neg notPool] at mode
    obtain ⟨environment,bases,related⟩ := cursor.meaning
    obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
    have left := (SClean.UnknownDemand.load cursor.row size rt rn offset nonframe ordinary sourceEffects).1
    have right := (SClean.UnknownDemand.load (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
      size rt rn offset nonframe ordinary targetEffects).1
    exact SClean.JointValues.register cursor.row.live cursor.targetRow.live (SClean.Tables.interpret cursor.before)
      environment run.a.frames (SClean.Split.Memory.Replay.stateAt run head).machine target.machine related rn left right mode

theorem common_provenance (run : SClean.Split.Run) (head tail : List Instr) (target : FragmentV1Machine.State)
    (cursor : Cursor run (SClean.Split.Memory.Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail)
    (load : Bool) (size : Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (sourceEq : cursor.instruction = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nextEq : cursor.next = some (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (notPool : cursor.index ≠ 4996) :
    SClean.Split.Safety.FixedRange run.a ⟨load,target.machine.x rn+offset,size.bytes⟩ ∧
      SPromote.AccessClass.Classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
        ⟨load,target.machine.x rn+offset,size.bytes⟩ := by
  have equal := common_address run head target cursor load size rt rn offset nonframe ordinary scalar sourceEq nextEq notPool
  have coordinate := SClean.Split.Memory.Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC
  have range := SClean.Split.Safety.source_caller_range run head tail cursor.instruction split (by
    change SClean.Split.sourceIndex (SClean.Split.Memory.Replay.stateAt run head) ≠ 4996
    rw [coordinate]
    exact notPool)
  have scope := SClean.Split.Memory.Replay.prefix_scope run head cursor.instruction tail split
  rw [sourceEq] at range scope
  have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base)
    SPromote.Context.proposal.taken (SClean.Split.Memory.Replay.stateAt run head)
    load size rt rn offset nonframe scope
  have actualRange := range ⟨load,(SClean.Split.Memory.Replay.stateAt run head).machine.x rn+offset,size.bytes⟩
    (by rw [SPromote.MemoryResources.accesses]; exact List.mem_cons_self)
  rw [equal] at actualRange classified
  exact ⟨actualRange,classified⟩

#print axioms common_address
#print axioms common_provenance
end STune.Split.Memory.Precedent

namespace STune.Split.Memory.Precedent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open SClean.Interpretation SClean.Expressions SClean.Split.Memory.Cleanup
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem pool_offset_bound (base offset : Addr)
    (inside : base.toNat ≤ (base+offset).toNat ∧ (base+offset).toNat < base.toNat+309) :
    offset.toNat < 309 := by
  rw [BitVec.toNat_add] at inside
  omega

theorem pool_provenance (run : SClean.Split.Run) (head tail : List Instr) (target : FragmentV1Machine.State)
    (cursor : Cursor run (SClean.Split.Memory.Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail)
    (sourceEq : cursor.instruction = .memory true .b 0 0 (.offset 0))
    (nextEq : cursor.next = some (.memory true .b 0 0 (.offset 0)))
    (atPool : cursor.index = 4996) :
    (targetPool run.a).toNat ≤ (target.machine.x 0).toNat ∧
      (target.machine.x 0).toNat < (targetPool run.a).toNat+309 := by
  have sourceChecked := cursor.certificate.source cursor.offset cursor.bound
  have sourceEffects := (SClean.DemandSound.valid cursor.row cursor.instruction sourceChecked.2.2).checked
  have targetDemand := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  change SClean.TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow cursor.next = true at targetDemand
  rw [sourceEq] at sourceEffects
  rw [nextEq] at targetDemand
  have mode := LoadModeTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found
    cursor.certificate.demands cursor.certificate.loads cursor.offset cursor.bound
    (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
    (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
  change LoadMode.row cursor.index cursor.instruction cursor.next cursor.targetRow.out
    (SClean.Tables.interpret cursor.before) = true at mode
  rw [sourceEq,nextEq,atPool] at mode
  change SClean.Symbolic.poolAddress ((SClean.Tables.interpret cursor.before).source 0)
    ((SClean.Tables.interpret cursor.before).target 0) = true at mode
  obtain ⟨environment,bases,related⟩ := cursor.meaning
  obtain ⟨effect,targetEffects⟩ := SClean.TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
  have leftMember := (SClean.UnknownDemand.load cursor.row .b 0 0 0 (by decide) (by decide) sourceEffects).1
  have rightMember := (SClean.UnknownDemand.load (SClean.TargetEffects.row cursor.row cursor.targetRow effect)
    .b 0 0 0 (by decide) (by decide) targetEffects).1
  have left := SClean.Split.Safety.represented_register (fun q => q ∈ cursor.row.live ∨ q = 33)
    (SClean.Tables.interpret cursor.before).source environment run.a.frames
    (SClean.Split.Memory.Replay.stateAt run head).machine related.1 0 (Or.inl leftMember)
  have right := SClean.Split.Safety.represented_register (fun q => q ∈ cursor.targetRow.live ∨ q = 33)
    (SClean.Tables.interpret cursor.before).target environment run.a.frames target.machine related.2 0 (Or.inl rightMember)
  change ((SClean.Tables.interpret cursor.before).source 0).eval environment = _ at left
  change ((SClean.Tables.interpret cursor.before).target 0).eval environment = _ at right
  obtain ⟨offset,leftAddress,rightAddress⟩ := SClean.PoolValues.address environment (sourcePool run.base)
    (targetPool run.a) _ _ bases mode
  rw [left] at leftAddress
  rw [right] at rightAddress
  have coordinate := SClean.Split.Memory.Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC
  have inside := pool_inside run head cursor.instruction tail split (coordinate.trans atPool)
  rw [leftAddress] at inside
  have offsetBound := pool_offset_bound (sourcePool run.base) offset inside
  have nowrap := target_pool_nowrap run
  rw [rightAddress]
  have numeric := Lower.add_toNat (targetPool run.a) offset.toNat (by omega)
  simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq] at numeric
  rw [numeric]
  omega

#print axioms pool_provenance
end STune.Split.Memory.Precedent
