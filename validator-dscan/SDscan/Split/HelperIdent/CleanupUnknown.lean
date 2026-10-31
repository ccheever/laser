import SDscan.Split.HelperIdent.ScopeMemory
import SDscan.Split.HelperIdent.ScopeChecks

/-! [inferred] Real cleanup cursor interpretations preserve unknown-memory
addresses. The sole relocated pool uses its reached source bound separately.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep every private-frame origin tied to an actual source prefix.
-/
namespace SDscan.Split.HelperIdent.FrameScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine SClean
open SClean.Split.Memory SClean.Split.Memory.Cleanup SClean.Interpretation SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem cleanup_unknown_classified (run : SClean.Split.Run) (head tail : List Instr)
    (target : FragmentV1Machine.State) (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (actual : cursor.instruction = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (chosen : cursor.next = some cursor.instruction) (result : Symbolic.Pair)
    (checked : Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next
      (Tables.interpret cursor.before) = some result) :
    Classified run.a.frames ⟨load,target.machine.x rn+offset,size.bytes⟩ := by
  let source := Replay.stateAt run head
  let row := cursor.row
  let targetRow := cursor.targetRow
  let values := Tables.interpret cursor.before
  have primitive := Replay.prefix_scope run head _ tail split
  rw [actual] at primitive
  have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base)
    SPromote.Context.proposal.taken source load size rt rn offset nonframe primitive
  have sourceEffects := (DemandSound.valid row _ (cursor.certificate.source cursor.offset cursor.bound).2.2).checked
  change DemandSound.CheckedEffects row cursor.instruction at sourceEffects
  rw [actual] at sourceEffects
  have targetDemand := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  change TargetDemand.rowCheck row cursor.nextDemand targetRow cursor.next = true at targetDemand
  rw [chosen,actual] at targetDemand checked
  cases load with
  | false =>
    have operands := store_operands row targetRow cursor.nextDemand values result cursor.index
      (sourcePool run.base) (targetPool run.a) run.a.frames source.machine target.machine
      size rt rn offset nonframe ordinary scalar cursor.meaning sourceEffects _ targetDemand checked
    rw [←operands.2.1]
    exact weaken _ _ _ classified
  | true =>
    have mode := LoadModeTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found
      cursor.certificate.demands cursor.certificate.loads cursor.offset cursor.bound
      (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
      (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
    change LoadMode.row cursor.index cursor.instruction cursor.next targetRow.out values = true at mode
    rw [chosen,actual] at mode
    have notBase : Recipe.reg rn ≠ (6 : Reg) := by
      intro equal
      exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat equal)
    simp only [LoadMode.row,bne_iff_ne,Recipe.reg_toNat] at mode
    rw [if_pos notBase] at mode
    obtain ⟨environment,bases,related⟩ := cursor.meaning
    obtain ⟨effect,targetEffects⟩ := TargetEffects.checked row cursor.nextDemand targetRow _ targetDemand
    have sourceMember := (UnknownDemand.load row size rt rn offset nonframe ordinary sourceEffects).1
    have targetMember := (UnknownDemand.load (TargetEffects.row row targetRow effect) size rt rn offset nonframe ordinary targetEffects).1
    by_cases site : cursor.index = 4996
    · rw [if_pos site] at mode
      simp only [Bool.and_eq_true,decide_eq_true_eq] at mode
      obtain ⟨⟨rfl,rfl⟩,shapePool⟩ := mode
      have allowed : SClean.Interpretation.valid rn.val = true := by
        simp [SClean.Interpretation.valid,SPromote.WordView.valid,rn.isLt]
      have left := related.1 rn.val (Or.inl sourceMember) allowed
      have right := related.2 rn.val (Or.inl targetMember) allowed
      have leftValue : (values.source rn.val).eval environment = source.machine.x rn := by
        simpa [source,values,SClean.Interpretation.view,SPromote.WordView.view,rn.isLt,show rn.val ≠ 33 by have := rn.isLt; omega] using left
      have rightValue : (values.target rn.val).eval environment = target.machine.x rn := by
        simpa [values,SClean.Interpretation.view,SPromote.WordView.view,rn.isLt,show rn.val ≠ 33 by have := rn.isLt; omega] using right
      obtain ⟨delta,leftAddress,rightAddress⟩ := PoolValues.address environment (sourcePool run.base) (targetPool run.a)
        (values.source rn.val) (values.target rn.val) bases shapePool
      rw [leftValue] at leftAddress
      rw [rightValue] at rightAddress
      have sourceFound := cursor.sourceShape
      have literal : Position.source 4996 = .memory true .b 0 0 (.offset 0) := Replay.corridor_instruction 4996 (by decide) (by decide)
      rw [site,literal] at sourceFound
      have shape := actual.symm.trans sourceFound.symm
      have rnEq : rn = (0 : Fin 31) := by
        have equal := congrArg BitVec.toNat (Instr.memory.inj shape).2.2.2.1
        exact Fin.ext (by simpa [Recipe.reg_toNat] using equal)
      have index := Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC
      have inside : (sourcePool run.base).toNat ≤ (source.machine.x rn).toNat ∧
          (source.machine.x rn).toNat < (sourcePool run.base).toNat+309 := by
        rw [rnEq]
        exact pool_inside run head _ tail split (index.trans site)
      rw [leftAddress] at inside
      have bound := PoolRead.offset_bound (sourcePool run.base) delta inside
      change Classified run.a.frames ⟨true,target.machine.x rn+0,1⟩
      rw [show target.machine.x rn+(0 : Addr) = target.machine.x rn by bv_omega,rightAddress]
      exact target_pool_frame run delta bound
    · rw [if_neg site] at mode
      have address := JointValues.register row.live targetRow.live values environment run.a.frames
        source.machine target.machine related rn sourceMember targetMember mode
      rw [←address]
      exact weaken _ _ _ classified

#print axioms cleanup_unknown_classified
end SDscan.Split.HelperIdent.FrameScope
