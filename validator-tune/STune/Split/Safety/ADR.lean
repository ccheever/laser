import STune.Split.Safety.Plain

/-! [inferred] Both literal pools retain the clean byte coordinates. ADR
results use the actual current PC and checked displacement. A deleted source
ADR receives its predetermined source-code value in the fixed valuation.
-- @ref LLP 0002.003#34-producers — interpret retained and disappearing PC-relative address producers.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks SClean.Links.proposal
  SClean.Position.point Certificate.point Certificate.kept Certificate.source Certificate.target

def poolTerm (index : Nat) (offset : Addr) : Term :=
  Symbolic.norm (.add .x64 false false) (Replay.atom 3 0 0)
    (.literal (BitVec.ofNat 64 (BitVec.ofNat 64 (4*index)+offset).toNat))

theorem poolTerm_eval (a : EntryInput) (environment : Variable → Addr) (bases : Bases a environment)
    (index : Nat) (offset : Addr) :
    (poolTerm index offset).eval environment = a.imageBase+BitVec.ofNat 64 (4*index)+offset := by
  simp [poolTerm,Symbolic.norm,Term.normalize_eval,apply_eval,Operation.eval,Arm64.Width.bits,Term.eval,Replay.atom,bases.1,
    BitVec.ofNat_toNat,Lower.add_value,BitVec.add_assoc]
  apply BitVec.eq_of_toNat_eq
  simp [BitVec.toNat_add,Nat.add_mod]

theorem adr_after (cursor : Cursor) (rd : Reg) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.adr false rd offset)) :
    ∀ q, SClean.Links.after (SClean.Links.atRow cursor.block.context cursor.index) cursor.row
      (SClean.Position.source cursor.index) q = SPromote.Abstract.lookup q (SClean.Links.atRow cursor.block.context cursor.index).known := by
  apply after_ordinary cursor
  · intro other equal
    rw [actual] at equal
    cases Option.some.inj equal
  · intro load other equal
    rw [actual] at equal
    cases Option.some.inj equal

theorem row_adr_deleted (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State) (rd : Reg) (offset : Addr)
    (actual : Local.sourceOption cursor.index = some (.adr false rd offset))
    (deleted : Local.targetOption cursor.index = none)
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (bases : Bases run.a environment) (heap : Heap run cursor.demand.memoryLive source target) (origins : Origins run cursor target)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target) :
    RawResult run cursor ⟨Replay.update values.source rd.toNat (Replay.atom 4 (SClean.Position.point cursor.index) 0),values.target⟩ source target := by
  have form := cursor.source_form _ actual
  have bounds : rd.toNat < 31 ∧ rd.toNat ≠ 30 := of_decide_eq_true form
  have carried := cursor.source_live
  rw [actual] at carried
  have targetCarried := cursor.target_live
  rw [deleted] at targetCarried
  have memory := cursor.memory_live
  rw [actual] at memory
  have after := adr_after cursor rd offset actual
  refine ⟨?_,⟨environment,?_,?_,bases⟩,
    heap_no_stores run _ _ source target (Local.sourceOption cursor.index) (Local.targetOption cursor.index) heap
      (subset_sound _ _ memory) ?_ ?_
      (source_base run cursor.index cursor.bounds.2.2 source heap.sourceBase)
      (target_base run cursor.index cursor.bounds.2.2 target heap.targetBase),?_,
    sequential_pc run cursor source target sourcePC targetPC ?_ ?_⟩
  · rw [deleted]
    intro candidate member
    cases member
  · rw [sourceStep,actual]
    apply meaning_adr _ _ values.source environment run.a.frames source.machine rd offset _ left cursor.source_out_bounds
      (carry_sound _ _ _ carried) bounds.1
    intro _
    change environment ⟨4,SClean.Position.point cursor.index,0⟩ = source.machine.pc+offset
    rw [bases.2]
    unfold adrValue
    rw [(source_candidate cursor.index _ actual).2,sourcePC]
  · rw [targetStep,deleted]
    exact meaning_restrict _ _ _ _ _ _ right (subset_sound _ _ targetCarried)
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · rw [deleted]
    intro candidate member
    cases member
  · rw [targetStep,deleted]
    intro q tag known
    rw [after q] at known
    exact origins q tag known
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · rw [deleted]
    intro candidate member
    cases member

theorem row_adr_retained (run : Run) (cursor : Cursor) (values : Replay.Pair) (environment : Variable → Addr)
    (source target : FragmentV1Machine.State) (rd other : Reg) (offset newOffset : Addr)
    (actual : Local.sourceOption cursor.index = some (.adr false rd offset))
    (selected : Local.targetOption cursor.index = some (.adr false other newOffset))
    (inPool : 24108 ≤ (BitVec.ofNat 64 (4*SClean.Position.point cursor.index)+offset).toNat)
    (left : Meaning cursor.demand.sourceLive values.source environment run.a.frames source.machine)
    (right : Meaning cursor.demand.targetLive values.target environment run.a.frames target.machine)
    (bases : Bases run.a environment) (heap : Heap run cursor.demand.memoryLive source target) (origins : Origins run cursor target)
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index))
    (targetPC : PC run cursor.index target) :
    RawResult run cursor
      ⟨Replay.update values.source rd.toNat (poolTerm (SClean.Position.point cursor.index) offset),
       Replay.update values.target other.toNat (poolTerm (SClean.Position.point cursor.index) offset)⟩ source target := by
  have sourceBounds : rd.toNat < 31 ∧ rd.toNat ≠ 30 := of_decide_eq_true (cursor.source_form _ actual)
  have targetBounds : other.toNat < 31 ∧ other.toNat ≠ 30 := of_decide_eq_true (cursor.target_form _ selected)
  have carried := cursor.source_live
  rw [actual] at carried
  have otherCarried := cursor.target_live
  rw [selected] at otherCarried
  have memory := cursor.memory_live
  rw [actual] at memory
  have mapped := control_checked (SClean.Position.point cursor.index) (clean_index_bound cursor.index cursor.bounds.2.2)
  unfold Checker.control at mapped
  rw [(source_candidate cursor.index _ actual).2,←selected_eq cursor.index _ actual,selected] at mapped
  have displacement : newOffset = Certificate.displacement (SClean.Position.point cursor.index) offset := of_decide_eq_true mapped
  have targetValue : (poolTerm (SClean.Position.point cursor.index) offset).eval environment = target.machine.pc+newOffset := by
    rw [poolTerm_eval run.a environment bases,displacement,targetPC,Sound.relative]
    unfold Certificate.bytePoint
    rw [if_neg (by omega),BitVec.ofNat_toNat,BitVec.setWidth_eq]
    bv_omega
  have after := adr_after cursor rd offset actual
  have targetOrigins := origin_write (codeOrigin run) run.a.frames (SClean.Links.atRow cursor.block.context cursor.index)
    target.machine other (target.machine.pc+newOffset) targetBounds.1 targetBounds.2
    (SClean.ClassifiedOrigins.names _ cursor.row cursor.links) origins
  refine ⟨?_,⟨environment,?_,?_,bases⟩,
    heap_no_stores run _ _ source target (Local.sourceOption cursor.index) (Local.targetOption cursor.index) heap
      (subset_sound _ _ memory) ?_ ?_
      (source_base run cursor.index cursor.bounds.2.2 source heap.sourceBase)
      (target_base run cursor.index cursor.bounds.2.2 target heap.targetBase),?_,
    sequential_pc run cursor source target sourcePC targetPC ?_ ?_⟩
  · rw [selected]
    intro candidate member event eventMember
    cases List.mem_singleton.mp member
    cases eventMember
  · rw [sourceStep,actual]
    apply meaning_adr _ _ values.source environment run.a.frames source.machine rd offset _ left cursor.source_out_bounds
      (carry_sound _ _ _ carried) sourceBounds.1
    intro _
    rw [poolTerm_eval run.a environment bases,sourcePC]
  · rw [targetStep,selected]
    exact meaning_adr _ _ values.target environment run.a.frames target.machine other newOffset _ right cursor.target_out_bounds
      (carry_sound _ _ _ otherCarried) targetBounds.1 (fun _ => targetValue)
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · intro candidate member
    rw [selected] at member
    cases List.mem_singleton.mp member
    rfl
  · rw [targetStep,selected]
    intro q tag known
    rw [after q] at known
    exact targetOrigins q tag known
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · intro candidate member
    rw [selected] at member
    cases List.mem_singleton.mp member
    rfl

end STune.Split.Safety
