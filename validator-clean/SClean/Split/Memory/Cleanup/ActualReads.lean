import SClean.Split.Memory.Cleanup.Cursor
import SClean.Split.Memory.Cleanup.Reads
import SClean.Split.Memory.ReadProvenance
import SClean.BorrowedReadTrace

/-!
[inferred] The memory lane's independent source replay supplies ordinary
read provenance. The guarded pool uses the actual source prefix theorem;
borrowed private words use only their demanded symbolic interpretations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close actual cleanup load values without another split-row theorem.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Position.source Position.kept Position.point

theorem pool_inside (run : Run) (head : List Instr) (instruction : Instr) (tail : List Instr)
    (split : run.instructions = head++instruction::tail)
    (index : sourceIndex (Replay.stateAt run head) = 4996) :
    (sourcePool run.base).toNat ≤ ((Replay.stateAt run head).machine.x 0).toNat ∧
      ((Replay.stateAt run head).machine.x 0).toNat < (sourcePool run.base).toNat+309 := by
  obtain ⟨address,bound⟩ := Source.source_pool_address run head instruction tail split index
  change (Replay.stateAt run head).machine.x 0 = sourcePool run.base+(Replay.stateAt run head).machine.x 9 at address
  change ((Replay.stateAt run head).machine.x 9).toNat < 309 at bound
  have nowrap := source_pool_nowrap run
  have added := Lower.add_toNat (sourcePool run.base) ((Replay.stateAt run head).machine.x 9).toNat (by omega)
  simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq] at added
  rw [address,added]
  omega

theorem actual_read (run : Run) (head tail : List Instr) (target : FragmentV1Machine.State)
    (cursor : Cursor run (Replay.stateAt run head) target)
    (split : run.instructions = head++(cursor.block.source[cursor.offset]'cursor.bound)::tail)
    (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (sourceEq : (cursor.block.source[cursor.offset]'cursor.bound) = .memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (nextEq : cursor.block.target[cursor.offset]?.getD none = some (cursor.block.source[cursor.offset]'cursor.bound))
    (demanded : rt.val ∈ (cursor.rows[cursor.offset]?.getD default).out) :
    LoadInterpretation.value (Replay.stateAt run head).machine size rn offset = LoadInterpretation.value target.machine size rn offset := by
  let source := Replay.stateAt run head
  let row := Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset)
  let targetRow := cursor.rows[cursor.offset]?.getD default
  let nextDemand := if cursor.offset+1 < cursor.block.source.size then
    (cursor.rows[cursor.offset+1]?.getD default).live else cursor.block.out
  have sourceSafe := Replay.prefix_safe run head _ tail split
  have primitive := Replay.prefix_scope run head _ tail split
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
  simp only [LoadMode.row,bne_iff_ne,Recipe.reg_toNat] at mode
  rw [if_pos notBase] at mode
  obtain ⟨environment,bases,related⟩ := cursor.meaning
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked row nextDemand targetRow _ targetDemand
  have sourceMember := (UnknownDemand.load row size rt rn offset nonframe ordinary sourceEffects).1
  have targetMember := (UnknownDemand.load (TargetEffects.row row targetRow effect) size rt rn offset nonframe ordinary targetEffects).1
  have actualIndex := Replay.prefix_index run head (cursor.block.start+cursor.offset)
    (cursor.certificate.bounds cursor.offset cursor.bound).2.2 cursor.machine.sourcePC
  by_cases site : cursor.block.start+cursor.offset = 4996
  · rw [if_pos site] at mode
    have poolSource := (cursor.certificate.row cursor.offset cursor.bound).1
    have poolInstruction : Position.source 4996 = .memory true .b 0 0 (.offset 0) :=
      Replay.corridor_instruction 4996 (by decide) (by decide)
    rw [site,poolInstruction] at poolSource
    have shape := sourceEq.symm.trans poolSource
    have sizeEq : size = .b := (Instr.memory.inj shape).2.1
    have rnEq : rn = (0 : Fin 31) := by
      have same := congrArg BitVec.toNat (Instr.memory.inj shape).2.2.2.1
      exact Fin.ext (by simpa [Recipe.reg_toNat] using same)
    have offsetEq : offset = 0 := Address.offset.inj (Instr.memory.inj shape).2.2.2.2
    subst size
    subst offset
    have shapePool : Symbolic.poolAddress ((Tables.interpret cursor.before).source rn.val)
        ((Tables.interpret cursor.before).target rn.val) = true := by simpa using mode
    apply read_pool run.a.frames (sourcePool run.base) (targetPool run.a) (Tables.interpret cursor.before) environment
      source.machine target.machine row.live targetRow.live related bases rn sourceMember targetMember shapePool
    · rw [rnEq]
      exact pool_inside run head _ tail split (actualIndex.trans site)
    · exact cursor.machine.pool
  · rw [if_neg site] at mode
    have address := JointValues.register row.live targetRow.live (Tables.interpret cursor.before) environment run.a.frames source.machine target.machine related rn sourceMember targetMember mode
    have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base)
      SPromote.Context.proposal.taken source true size rt rn offset nonframe (by rw [sourceEq] at primitive; exact primitive)
    rcases classified with common | borrowed
    · have range := ordinary_read_range run head _ tail split size rt rn offset sourceEq
        (by rw [actualIndex]; exact site)
      exact read_common run.a source target cursor.machine.memory size rn offset address
        (range_visible run.a _ _ range (fun byte bound => (common byte bound).1))
    · have sizeEq : size = .x := by cases size <;> simp_all [Arm64.Size.bytes]
      subst size
      obtain ⟨_bytes,cell,cellMember,cellAddress⟩ := borrowed
      have borrowedCheck := BorrowedReadTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found cursor.certificate.demands cursor.certificate.borrowed
        cursor.offset cursor.bound (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
        (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
      rw [nextEq,sourceEq] at borrowedCheck
      exact BorrowedReadRows.value row targetRow nextDemand (Tables.interpret cursor.before) environment run.a.frames source.machine target.machine related rt rn offset nonframe ordinary sourceEffects targetDemand demanded mode borrowedCheck cell
        (by rw [BorrowedReadSound.byte_offsets]; exact cellMember) cellAddress

#print axioms pool_inside
#print axioms actual_read
end SClean.Split.Memory.Cleanup
