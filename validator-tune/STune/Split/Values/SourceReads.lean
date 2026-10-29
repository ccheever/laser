import SClean.Split.Memory.Cleanup.Path
import SClean.PoolRead
import STune.Split.Values.Demand

/-!
[inferred] Read provenance is inherited from the independently proved cleanup
simulation, whose ordinary reads use two disjoint admitted source placements.
The bounded pool is kept separate from ordinary caller bytes.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify clean-source memory footprints.
-/
namespace STune.Split.Values.SourceReads
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
open SClean
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev CleanRun := SClean.Split.Run
abbrev CleanCursor := SClean.Split.Memory.Cleanup.Cursor

def PoolContains (a : EntryInput) (address : Addr) : Prop :=
  (a.imageBase+24108).toNat ≤ address.toNat ∧ address.toNat < (a.imageBase+24108).toNat+309

def Domain (a : EntryInput) (address : Addr) : Prop :=
  (MachineMemory.Ordinary a address ∨ PoolContains a address) ∧
    SPromote.PrivateMemory.Outside a.frames SPromote.Context.links address

def Primitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory load size rt rn mode =>
    if rt = 30 then True else
      SPromote.Scope.Outside a.frames SPromote.Context.links (Arm64.address state.machine rn mode).1 size.bytes ∧
      (load = true → ∀ byte, byte < size.bytes →
        MachineMemory.Ordinary a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte) ∨
          PoolContains a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte))
  | _ => True

def Path (a : EntryInput) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => Primitive a instruction state ∧ Path a rest (Word.exec instruction state)

theorem direct (a : EntryInput) (state : FragmentV1Machine.State) (load : Bool) (rt : Reg)
    (slot : Fin 3238) (frameBase : state.machine.x 6 = a.frames)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (notLink : 8*slot.val ∉ SPromote.Context.links) :
    Primitive a (.memory load .x rt 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) state := by
  simp only [Primitive]
  split
  · trivial
  · have outside := SPromote.Scope.direct_slot a.frames 3238 SPromote.Context.links nowrap
      (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).1)
      (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2) slot notLink
    have address : (Arm64.address state.machine 6 (.offset (BitVec.ofNat 64 (8*slot.val)))).1 =
        a.frames+BitVec.ofNat 64 (8*slot.val) := by
      change state.machine.x 6+_ = _
      rw [frameBase]
    rw [address]
    refine ⟨outside,?_⟩
    intro _ byte bound
    apply Or.inl
    let region := privateFrameRegion lexerS3 a
    refine ⟨region,by simp [region,SPromote.ShiftedRegions.fixedRegions],?_⟩
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact RegionMemory.region_range region a.frames 25904 nowrap (Nat.le_refl _) (Nat.le_refl _)
      (8*slot.val+byte) (by have := slot.isLt; change byte < 8 at bound; omega)

theorem pool_outside (run : CleanRun) (address : Addr) (inside : PoolContains run.a address) :
    SPromote.PrivateMemory.Outside run.a.frames SPromote.Context.links address := by
  have disjoint := InitialGhost.disjoint lexerS3 run.a run.memory run.contract
    (privateFrameRegion lexerS3 run.a) (SPromote.ShiftedRegions.image run.a)
    (by simp [SPromote.ShiftedRegions.fixedRegions,privateFrameRegion])
    (SPromote.ShiftedRegions.image_mem lexerS3 run.a) rfl
  have extent : run.a.imageBytes = 24420 := by
    rw [run.entry.extent,SClean.DecodeFacts.word_count]
  have nowrap : run.a.imageBase.toNat+24420 ≤ 2^64 := by rw [←extent]; exact run.entry.noWrap
  have poolBase : (run.a.imageBase+24108).toNat = run.a.imageBase.toNat+24108 := by
    have added := Lower.add_toNat run.a.imageBase 24108 (by omega)
    exact added
  have imageInside : (SPromote.ShiftedRegions.image run.a).Contains address := by
    change run.a.imageBase.toNat ≤ address.toNat ∧ address.toNat < run.a.imageBase.toNat+run.a.imageBytes
    rw [extent]
    unfold PoolContains at inside
    rw [poolBase] at inside
    omega
  apply SPromote.PrivateMemory.outside_of_region run.a.frames SPromote.Context.links
    (SPromote.ShiftedRegions.image run.a) 25904 run.entry.frameNoWrap
    (fun offset member => (SPromote.ProtectedMemory.link_bounds offset member).2)
    (by simpa only [Region.Disjoint,privateFrameRegion,show lexerS3.entry.frameBytes = 25904 from rfl] using disjoint.symm) address imageInside

open SClean.Split.Memory.Cleanup in
 theorem indirect (run : CleanRun) (head tail : List Instr) (target : FragmentV1Machine.State)
    (cursor : CleanCursor run (SClean.Split.Memory.Replay.stateAt run head) target)
    (split : run.instructions = head++cursor.instruction::tail)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (actual : cursor.instruction = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset))
    (retained : cursor.next = some cursor.instruction) : Primitive run.a cursor.instruction target := by
  let source := SClean.Split.Memory.Replay.stateAt run head
  have scope := SClean.Split.Memory.Replay.prefix_scope run head _ tail split
  have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base)
    SPromote.Context.proposal.taken source load size rt rn offset nonframe (by rw [actual] at scope; exact scope)
  have outsideLinks := SPromote.ProtectedMemory.classified _ _ _ run.entry.frameNoWrap classified
  have sourceEffects := (DemandSound.valid cursor.row cursor.instruction (cursor.certificate.source cursor.offset cursor.bound).2.2).checked
  have targetDemand := (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  obtain ⟨result,after,computed,afterEq,ran⟩ := cursor.symbolic_step
  change TargetDemand.rowCheck cursor.row cursor.nextDemand cursor.targetRow cursor.next = true at targetDemand
  rw [retained,actual] at targetDemand
  rw [actual] at sourceEffects computed
  rw [actual]
  have notLR : Recipe.reg rt ≠ (30 : Reg) := by
    intro equal
    exact ordinary (by simpa only [Recipe.reg_toNat,show (30 : Reg).toNat = 30 from rfl] using congrArg BitVec.toNat equal)
  simp only [Primitive,notLR,↓reduceIte,Arm64.address,Recipe.read_reg]
  cases load with
  | false =>
    have operands := store_operands cursor.row cursor.targetRow cursor.nextDemand (Tables.interpret cursor.before) result
      cursor.index (sourcePool run.base) (targetPool run.a) run.a.frames source.machine target.machine
      size rt rn offset nonframe ordinary scalar cursor.meaning sourceEffects cursor.next
      (cursor.certificate.targetRow cursor.offset cursor.bound).2.2 computed
    refine ⟨?_,by intro impossible; cases impossible⟩
    rw [←operands.2.1]
    exact outsideLinks
  | true =>
    have mode := LoadModeTrace.checked_prefix cursor.number cursor.block cursor.rows cursor.certificate.found
      cursor.certificate.demands cursor.certificate.loads cursor.offset cursor.bound
      (cursor.block.source.zipIdx.toList.take cursor.offset) (cursor.block.source.zipIdx.toList.drop (cursor.offset+1))
      (array_split cursor.block.source cursor.offset cursor.bound) cursor.before cursor.tableRun
    change LoadMode.row cursor.index cursor.instruction cursor.next cursor.targetRow.out (Tables.interpret cursor.before) = true at mode
    rw [retained,actual] at mode
    have notBase : Recipe.reg rn ≠ (6 : Reg) := by
      intro equal
      exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat equal)
    simp only [LoadMode.row,bne_iff_ne,Recipe.reg_toNat] at mode
    rw [if_pos notBase] at mode
    obtain ⟨environment,bases,related⟩ := cursor.meaning
    have sourceUses := UnknownDemand.load cursor.row size rt rn offset nonframe ordinary sourceEffects
    obtain ⟨effect,targetEffects⟩ := TargetEffects.checked cursor.row cursor.nextDemand cursor.targetRow _ targetDemand
    have targetUses := UnknownDemand.load (TargetEffects.row cursor.row cursor.targetRow effect) size rt rn offset nonframe ordinary targetEffects
    by_cases pool : cursor.index = 4996
    · rw [if_pos pool] at mode
      simp only [Bool.and_eq_true,decide_eq_true_eq] at mode
      rcases mode.1 with ⟨rfl,rfl⟩
      have left : ((Tables.interpret cursor.before).source rn.val).eval environment = source.machine.x rn := by
        simpa only [Interpretation.view,SPromote.WordView.view,rn.isLt,↓reduceDIte,show rn.val ≠ 33 by have := rn.isLt; omega,↓reduceIte] using
          related.1 rn.val (Or.inl sourceUses.1) (by simp [Interpretation.valid,SPromote.WordView.valid,rn.isLt])
      have right : ((Tables.interpret cursor.before).target rn.val).eval environment = target.machine.x rn := by
        simpa only [Interpretation.view,SPromote.WordView.view,rn.isLt,↓reduceDIte,show rn.val ≠ 33 by have := rn.isLt; omega,↓reduceIte] using
          related.2 rn.val (Or.inl targetUses.1) (by simp [Interpretation.valid,SPromote.WordView.valid,rn.isLt])
      obtain ⟨index,leftAddress,rightAddress⟩ := PoolValues.address environment _ _ _ _ bases mode.2
      rw [left] at leftAddress
      rw [right] at rightAddress
      have rnZero : rn = (0 : Fin 31) := by
        have shape := cursor.sourceShape
        have poolInstruction : SClean.Position.source 4996 = .memory true .b 0 0 (.offset 0) := by decide +kernel
        rw [pool,poolInstruction] at shape
        have equal := actual.symm.trans shape.symm
        have same := congrArg BitVec.toNat (Instr.memory.inj equal).2.2.2.1
        exact Fin.ext (by simpa only [Recipe.reg_toNat,show (0 : Reg).toNat = 0 from rfl,show (0 : Fin 31).val = 0 from rfl] using same)
      have inside := pool_inside run head cursor.instruction tail split
        ((SClean.Split.Memory.Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC).trans pool)
      rw [←rnZero,leftAddress] at inside
      have bound := PoolRead.offset_bound (sourcePool run.base) index inside
      have targetNoWrap := target_pool_nowrap run
      have numeric := Lower.add_toNat (targetPool run.a) index.toNat (by omega)
      simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq] at numeric
      have targetInside : PoolContains run.a (target.machine.x rn+0) := by
        unfold PoolContains
        change (targetPool run.a).toNat ≤ _ ∧ _ < (targetPool run.a).toNat+309
        have zero : target.machine.x rn+0 = target.machine.x rn := by bv_omega
        rw [zero,rightAddress,numeric]
        omega
      have footprint : ∀ byte, byte < (Size.b).bytes →
          PoolContains run.a (target.machine.x rn+0+BitVec.ofNat 64 byte) := by
        intro byte small
        have zero : byte = 0 := by change byte < 1 at small; omega
        subst byte
        have zero : target.machine.x rn+0+BitVec.ofNat 64 0 = target.machine.x rn+0 := by bv_omega
        rw [zero]
        exact targetInside
      exact ⟨fun byte small => pool_outside run _ (footprint byte small),fun _ byte small => Or.inr (footprint byte small)⟩
    · rw [if_neg pool] at mode
      have address := JointValues.register cursor.row.live cursor.targetRow.live _ environment run.a.frames
        source.machine target.machine related rn sourceUses.1 targetUses.1 mode
      have range := SClean.Split.Memory.ordinary_read_range run head cursor.instruction tail split size rt rn offset actual
        (by rw [SClean.Split.Memory.Replay.prefix_index run head cursor.index cursor.indexBound cursor.machine.sourcePC]; exact pool)
      refine ⟨?_,?_⟩
      · rw [←address]
        exact outsideLinks
      · intro _ byte small
        rw [←address]
        exact Or.inl (SClean.Split.Memory.Replay.caller_bytes run.a _ _ range byte small)

#print axioms direct
#print axioms indirect
end STune.Split.Values.SourceReads
