import STune.Split.Safety.Plain
import STune.Split.Safety.MemoryCheck
import STune.Split.Safety.ReadValues

/-! [inferred] Permission transfers at the checked numerical address. Load
names are assigned actual source reads, and a live target result uses the
separately proved read equality. Saved-link results are outside scalar demand.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge actual retained and disappearing loads.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.proposal SClean.Demand.proposal SClean.BlockData.blocks

theorem row_load (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target)
    (size : Size) (rt rn : Reg) (mode : Address) (otherRt otherRn : Reg) (otherMode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory true size rt rn mode))
    (selected : Local.targetOption cursor.index = some (.memory true size otherRt otherRn otherMode))
    (prior : Replay.prior cursor.index (Replay.interpret before) = true)
    (terms : ∃ term, Symbolic.address rn mode (Replay.interpret before).source = some term ∧
      Symbolic.address otherRn otherMode (Replay.interpret before).target = some term)
    (sourceSafe : OptionalSafe (Local.sourceOption cursor.index) source)
    (link : rt.toNat = 30 → otherRt.toNat = 30)
    (reads : otherRt.toNat ∈ cursor.demand.targetOut →
      (source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes).setWidth 64 =
        (target.machine.mem.readLE (Arm64.address target.machine otherRn otherMode).1 size.bytes).setWidth 64)
    (afterOrigins : AfterOrigins run cursor (targetStep cursor target))
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor
      ⟨Replay.update (Replay.interpret before).source rt.toNat (if rt.toNat = 30 then zero else Replay.atom 2 cursor.index 0),
       Replay.update (Replay.interpret before).target otherRt.toNat (if rt.toNat = 30 then zero else Replay.atom 2 cursor.index 0)⟩ source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  have sourceForm := memory_form true size rt rn mode (cursor.source_form _ actual)
  have targetForm := memory_form true size otherRt otherRn otherMode (cursor.target_form _ selected)
  have sourceNoWriteback := mode_noWriteback source.machine rn mode sourceForm.2
  have targetNoWriteback := mode_noWriteback target.machine otherRn otherMode targetForm.2
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [selected] at targetLive
  have address := memory_address cursor (Replay.interpret before) environment run source target true size rt rn mode otherRt otherRn otherMode
    actual selected left right terms
  let fresh : Variable → Addr := fun _ => (source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes).setWidth 64
  let nextEnvironment := SClean.Interpretation.extend environment cursor.index fresh
  have stable := Replay.prior_sound cursor.index (Replay.interpret before) prior
  have memory := cursor.memory_live
  rw [actual] at memory
  refine ⟨?_,⟨nextEnvironment,?_,?_,bases_extend run.a environment fresh cursor.index bases⟩,
    heap_no_stores run _ _ source target (Local.sourceOption cursor.index) (Local.targetOption cursor.index) active.heap
      (subset_sound _ _ memory) ?_ ?_
      (source_base run cursor.index cursor.bounds.2.2 source active.heap.sourceBase)
      (target_base run cursor.index cursor.bounds.2.2 target active.heap.targetBase),afterOrigins,
    sequential_pc run cursor source target sourcePC active.pc ?_ ?_⟩
  · rw [selected]
    intro candidate member
    cases List.mem_singleton.mp member
    apply memory_safe source target true size rt rn otherRt otherRn mode otherMode active.heap.regions active.heap.ghosts address
    exact sourceSafe _ (by rw [actual]; simp)
  · rw [sourceStep,actual]
    apply meaning_load _ _ _ environment nextEnvironment run.a.frames source.machine size rt rn mode _ left cursor.source_out_bounds
      (load_carry size rt rn mode _ _ _ _ sourceLive) sourceForm.1.1 sourceForm.1.2.1 sourceNoWriteback
      (extended_old _ environment fresh cursor.index (fun q bound => (stable q bound).1))
    intro demanded
    by_cases saved : rt.toNat = 30
    · exact False.elim ((cursor.source_out_bounds rt.toNat demanded).2.1 saved)
    · rw [if_neg saved]
      exact extended_load environment fresh cursor.index
  · rw [targetStep,selected]
    apply meaning_load _ _ _ environment nextEnvironment run.a.frames target.machine size otherRt otherRn otherMode _ right cursor.target_out_bounds
      (load_carry size otherRt otherRn otherMode _ _ _ _ targetLive) targetForm.1.1 targetForm.1.2.1 targetNoWriteback
      (extended_old _ environment fresh cursor.index (fun q bound => (stable q bound).2))
    intro demanded
    by_cases saved : rt.toNat = 30
    · exact False.elim ((cursor.target_out_bounds otherRt.toNat demanded).2.1 (link saved))
    · rw [if_neg saved,extended_load]
      exact reads demanded
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · intro candidate member
    rw [selected] at member
    cases List.mem_singleton.mp member
    rfl
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · intro candidate member
    rw [selected] at member
    cases List.mem_singleton.mp member
    rfl

theorem row_load_deleted (run : Run) (cursor : Cursor) (before : Replay.State) (source target : FragmentV1Machine.State)
    (active : Active run cursor before source target) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : Local.sourceOption cursor.index = some (.memory true size rt rn mode))
    (deleted : Local.targetOption cursor.index = none)
    (prior : Replay.prior cursor.index (Replay.interpret before) = true)
    (afterOrigins : AfterOrigins run cursor (targetStep cursor target))
    (sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*SClean.Position.point cursor.index)) :
    RawResult run cursor
      ⟨Replay.update (Replay.interpret before).source rt.toNat (Replay.atom 2 cursor.index 0),(Replay.interpret before).target⟩ source target := by
  obtain ⟨environment,left,right,bases⟩ := active.values
  have sourceForm := memory_form true size rt rn mode (cursor.source_form _ actual)
  have sourceNoWriteback := mode_noWriteback source.machine rn mode sourceForm.2
  have sourceLive := cursor.source_live
  have targetLive := cursor.target_live
  rw [actual] at sourceLive
  rw [deleted] at targetLive
  let fresh : Variable → Addr := fun _ => (source.machine.mem.readLE (Arm64.address source.machine rn mode).1 size.bytes).setWidth 64
  let nextEnvironment := SClean.Interpretation.extend environment cursor.index fresh
  have stable := Replay.prior_sound cursor.index (Replay.interpret before) prior
  have memory := cursor.memory_live
  rw [actual] at memory
  refine ⟨?_,⟨nextEnvironment,?_,?_,bases_extend run.a environment fresh cursor.index bases⟩,
    heap_no_stores run _ _ source target (Local.sourceOption cursor.index) (Local.targetOption cursor.index) active.heap
      (subset_sound _ _ memory) ?_ ?_
      (source_base run cursor.index cursor.bounds.2.2 source active.heap.sourceBase)
      (target_base run cursor.index cursor.bounds.2.2 target active.heap.targetBase),afterOrigins,
    sequential_pc run cursor source target sourcePC active.pc ?_ ?_⟩
  · rw [deleted]
    intro candidate member
    cases member
  · rw [sourceStep,actual]
    apply meaning_load _ _ _ environment nextEnvironment run.a.frames source.machine size rt rn mode _ left cursor.source_out_bounds
      (load_carry size rt rn mode _ _ _ _ sourceLive) sourceForm.1.1 sourceForm.1.2.1 sourceNoWriteback
      (extended_old _ environment fresh cursor.index (fun q bound => (stable q bound).1))
    exact fun _ => extended_load environment fresh cursor.index
  · rw [targetStep,deleted]
    apply meaning_restrict _ _ _ _ _ _ _ (subset_sound _ _ targetLive)
    exact meaning_extend _ _ environment fresh cursor.index run.a.frames target.machine right cursor.target_bounds
      (fun q bound => (stable q bound).2)
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · rw [deleted]
    intro candidate member
    cases member
  · intro candidate member
    rw [actual] at member
    cases List.mem_singleton.mp member
    rfl
  · rw [deleted]
    intro candidate member
    cases member

end STune.Split.Safety
