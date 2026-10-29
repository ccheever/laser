import SClean.Split.Values.Guard
import SClean.Split.Values.ReadRegions
import SClean.Split.Values.Reads
import SClean.BorrowedReadTrace

/-!
[inferred] Actual retained load values follow from common visible bytes,
independently interpreted borrowed words, or the guarded relocated byte pool.
A fresh result name is never used to justify its own read value.
-- @ref LLP 0002.003#34-producers — discharge the local interpreter's actual read obligation.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Position.source Position.kept Position.point

theorem pool_site_index (code pc : Addr) (index : Nat) (bound : index < 8985)
    (position : pc = code+BitVec.ofNat 64 (4*index)) (pool : pc = code+19984) : index = 4996 := by
  have bytes : BitVec.ofNat 64 (4*index) = (19984 : Addr) := by bv_omega
  have numeric := congrArg BitVec.toNat bytes
  rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)] at numeric
  change 4*index = 19984 at numeric
  omega

theorem actual_read (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (sourceEq : (cursor.block.source[cursor.offset]'cursor.bound) = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nextEq : cursor.block.target[cursor.offset]?.getD none = some (cursor.block.source[cursor.offset]'cursor.bound))
    (demanded : rt.val ∈ (cursor.rows[cursor.offset]?.getD default).out)
    (sourceSafe : ∀ event ∈ Lower.accesses (cursor.block.source[cursor.offset]'cursor.bound) source.machine, FragmentV1Machine.AccessAllowed source event)
    (primitive : Source.ReadPrimitive run.a.frames (BitVec.ofNat 64 run.base) 19984 (cursor.block.source[cursor.offset]'cursor.bound) source) :
    LoadInterpretation.value source.machine size rn offset = LoadInterpretation.value target.machine size rn offset := by
  let row := Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset)
  let targetRow := cursor.rows[cursor.offset]?.getD default
  let nextDemand := if cursor.offset+1 < cursor.block.source.size then
    (cursor.rows[cursor.offset+1]?.getD default).live else cursor.block.out
  have sourceChecked := cursor.certificate.source cursor.offset cursor.bound
  have sourceEffects := (DemandSound.valid row _ sourceChecked.2.2).checked
  have targetDemand := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  rw [nextEq,sourceEq] at targetDemand
  rw [sourceEq] at sourceEffects
  have mode := LoadModeTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found cursor.certificate.demands cursor.certificate.loads
    cursor.offset cursor.bound (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
    (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
  rw [nextEq,sourceEq] at mode
  have notBase : Recipe.reg rn ≠ (6 : Reg) := by
    intro equal
    exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat equal)
  unfold LoadMode.row at mode
  dsimp only at mode
  rw [if_pos (bne_iff_ne.mpr notBase)] at mode
  simp only [Recipe.reg_toNat] at mode
  obtain ⟨environment,bases,related⟩ := cursor.meaning
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked row nextDemand targetRow _ targetDemand
  have sourceMember := (UnknownDemand.load row size rt rn offset nonframe ordinary sourceEffects).1
  have targetMember := (UnknownDemand.load (TargetEffects.row row targetRow effect) size rt rn offset nonframe ordinary targetEffects).1
  by_cases site : cursor.block.start+cursor.offset = 4996
  · rw [if_pos site] at mode
    have poolSource := (cursor.certificate.row cursor.offset cursor.bound).1
    rw [site,pool_instruction] at poolSource
    have shape := sourceEq.symm.trans poolSource
    have sizeEq : size = .b := congrArg (fun i : Instr => match i with | .memory _ size _ _ _ => size | _ => .b) shape
    have rnEq : rn = (0 : Fin 31) := by
      have same := congrArg (fun i : Instr => match i with | .memory _ _ _ base _ => base.toNat | _ => 0) shape
      apply Fin.ext
      change rn.val = 0
      simpa only [Recipe.reg_toNat,show (0 : Reg).toNat = 0 from rfl] using same
    have offsetEq : offset = 0 := congrArg (fun i : Instr => match i with | .memory _ _ _ _ (.offset off) => off | _ => 0) shape
    subst size
    subst offset
    simp only [Bool.and_eq_true,decide_eq_true_eq] at mode
    apply read_pool run.a.frames (sourcePool run.base) (targetPool run.a) (Tables.interpret cursor.before) environment
      source.machine target.machine row.live targetRow.live related bases rn sourceMember targetMember mode.2
    · rw [rnEq]
      exact pool_address_bound run source target cursor site
    · exact cursor.machine.pool
  · rw [if_neg site] at mode
    have address := JointValues.register row.live targetRow.live (Tables.interpret cursor.before) environment run.a.frames source.machine target.machine related rn sourceMember targetMember mode
    have member : (⟨true,source.machine.x rn+offset,size.bytes⟩ : Lower.Access) ∈ Lower.accesses (cursor.block.source[cursor.offset]'cursor.bound) source.machine := by
      rw [sourceEq]
      simp only [Lower.accesses,Arm64.address,Recipe.read_reg,List.mem_singleton]
    rw [sourceEq] at primitive
    change (if (Recipe.reg rn).toNat = 6 then True else _) at primitive
    rw [if_neg (by simpa only [Recipe.reg_toNat] using nonframe)] at primitive
    have physicalMember := member
    rw [sourceEq] at physicalMember
    have classified := primitive _ physicalMember
    rcases classified with common | borrowed | pool
    · exact read_common run.a source target cursor.machine.memory size rn offset address
        (read_visible run source _ cursor.machine.sourceRegions (sourceSafe _ member) common)
    · have sizeEq : size = .x := by cases size <;> simp_all [Arm64.Size.bytes]
      subst size
      obtain ⟨_bytes,cell,cellMember,cellAddress⟩ := borrowed
      have borrowedCheck := BorrowedReadTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found cursor.certificate.demands cursor.certificate.borrowed
        cursor.offset cursor.bound (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
        (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
      rw [nextEq,sourceEq] at borrowedCheck
      exact BorrowedReadRows.value row targetRow nextDemand (Tables.interpret cursor.before) environment run.a.frames source.machine target.machine related rt rn offset nonframe ordinary sourceEffects targetDemand demanded mode borrowedCheck cell
        (by rw [BorrowedReadSound.byte_offsets]; exact cellMember) cellAddress
    · exact False.elim (site (pool_site_index (BitVec.ofNat 64 run.base) source.machine.pc _
        (cursor.certificate.bounds cursor.offset cursor.bound).2.2 cursor.machine.sourcePC pool))

#print axioms actual_read
end SClean.Split.Values
