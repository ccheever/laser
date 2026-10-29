import STune.Split.Values.MemoryForms

/-!
[inferred] Actual ordinary accesses use actual interpreted addresses and
payloads. A retained load receives a shared name only after byte equality.
-- @ref LLP 0002.003#34-producers — close ordinary memory rows of the tuned interpreter.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem ordinary_memory (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (load : Bool) (size : Arm64.Size) (rt rn dst base : Reg) (mode addr : Address) (term : Term)
    (sourceForm : instructionForm (.memory load size rt rn mode) = true)
    (targetForm : instructionForm (.memory load size dst base addr) = true)
    (sourceOrdinary : rt ≠ 30) (targetOrdinary : dst ≠ 30)
    (stableSource : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.source q))
    (stableTarget : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.target q))
    (sourceAddress : Symbolic.address rn mode values.source = some term)
    (targetAddress : Symbolic.address base addr values.target = some term)
    (payload : load = false → read values.source rt = read values.target dst)
    (primitive : SourceReads.Primitive run.a (.memory load size rt rn mode) source) :
    Meaning run.a.imageBase
      (if load then ⟨Replay.update values.source rt.toNat (Replay.atom 2 index 0),
        Replay.update values.target dst.toNat (Replay.atom 2 index 0)⟩ else values)
      (Word.exec (.memory load size rt rn mode) source).machine
      (Word.exec (.memory load size dst base addr) target).machine ∧
    DataAfter run (Word.exec (.memory load size rt rn mode) source) (Word.exec (.memory load size dst base addr) target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have first := memory_form load size rt rn mode sourceForm
  have second := memory_form load size dst base addr targetForm
  have address := memory_address values environment source.machine target.machine left right load size rt rn dst base mode addr term
    sourceForm targetForm sourceAddress targetAddress
  cases load with
  | true =>
    have reads := ordinary_read run index source target pair size rt rn dst base mode addr sourceOrdinary primitive address
    let new : Environment := fun _ => loadValue source.machine size rn mode
    have leftHolds := load_holds values.source environment index source.machine new stableSource left size rt rn mode first.1 first.2.1 rfl
    have rightHolds := load_holds values.target environment index target.machine new stableTarget right size dst base addr second.1 second.2.1 reads
    refine ⟨⟨SClean.Interpretation.extend environment index new,based_extend environment _ index new based,
      adr_based_extend environment _ index new adrs,leftHolds,rightHolds⟩,?_⟩
    apply frame_fields run index source target _ _ pair
      (no_store_frame _ source rfl) (no_store_frame _ target rfl)
    change Links.Tagged run.a.imageBase (run.target.machine.x 30) ((Arm64.exec (.memory true size rt rn mode) source.machine).x 30) ((Arm64.exec (.memory true size dst base addr) target.machine).x 30)
    rw [load_link_frame source.machine size rt rn mode first.1 first.2.1 sourceOrdinary,
      load_link_frame target.machine size dst base addr second.1 second.2.1 targetOrdinary]
    exact pair.link
  | false =>
    have leftOrdinary : rt.toNat ≠ 30 := fun same => sourceOrdinary (BitVec.eq_of_toNat_eq same)
    have rightOrdinary : dst.toNat ≠ 30 := fun same => targetOrdinary (BitVec.eq_of_toNat_eq same)
    have value : source.machine.readX rt = target.machine.readX dst := by
      rw [←read_holds values.source environment source.machine left rt false leftOrdinary,
        ←read_holds values.target environment target.machine right dst false rightOrdinary,payload rfl]
    have outside : SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address source.machine rn mode).1 size.bytes := by
      have actual := primitive
      simp only [SourceReads.Primitive,sourceOrdinary,↓reduceIte] at actual
      exact actual.1
    have sourceOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (.memory false size rt rn mode) source.machine →
        SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes := by
      intro location bytes member
      simp only [Arm64.Conformance.stores,List.mem_singleton,Prod.mk.injEq] at member
      rcases member with ⟨rfl,rfl⟩
      exact outside
    have targetOutside : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (.memory false size dst base addr) target.machine →
        SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes := by
      intro location bytes member
      simp only [Arm64.Conformance.stores,List.mem_singleton,Prod.mk.injEq] at member
      rcases member with ⟨rfl,rfl⟩
      rw [←address]
      exact outside
    refine ⟨⟨environment,based,adrs,
      store_holds values.source environment source.machine left size rt rn mode first.1 first.2.1,
      store_holds values.target environment target.machine right size dst base addr second.1 second.2.1⟩,
      common_store _ source target size rt rn dst base mode addr first.1 first.2.1 second.2.1 address value pair.memory,?_,
      Links.link_pairs_outside run.a.frames _ source target _ _ pair.words sourceOutside targetOutside⟩
    change Links.Tagged run.a.imageBase (run.target.machine.x 30) ((Arm64.exec (.memory false size rt rn mode) source.machine).x 30) ((Arm64.exec (.memory false size dst base addr) target.machine).x 30)
    rw [store_link_frame source.machine size rt rn mode first.1 first.2.1,
      store_link_frame target.machine size dst base addr second.1 second.2.1]
    exact pair.link

theorem deleted_load (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (sourceForm : instructionForm (.memory true size rt rn mode) = true) (ordinary : rt ≠ 30)
    (stableSource : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.source q))
    (stableTarget : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.target q)) :
    Meaning run.a.imageBase ⟨Replay.update values.source rt.toNat (Replay.atom 2 index 0),values.target⟩
      (Word.exec (.memory true size rt rn mode) source).machine target.machine ∧
    DataAfter run (Word.exec (.memory true size rt rn mode) source) target := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  have form := memory_form true size rt rn mode sourceForm
  let new : Environment := fun _ => loadValue source.machine size rn mode
  refine ⟨⟨SClean.Interpretation.extend environment index new,based_extend environment _ index new based,
    adr_based_extend environment _ index new adrs,
    load_holds values.source environment index source.machine new stableSource left size rt rn mode form.1 form.2.1 rfl,
    holds_extend values.target environment index target.machine new stableTarget right⟩,?_⟩
  apply frame_fields run index source target _ target pair (no_store_frame _ source rfl) (fun _ => ⟨rfl,rfl⟩)
  change Links.Tagged run.a.imageBase (run.target.machine.x 30) ((Arm64.exec (.memory true size rt rn mode) source.machine).x 30) (target.machine.x 30)
  rw [load_link_frame source.machine size rt rn mode form.1 form.2.1 ordinary]
  exact pair.link

#print axioms ordinary_memory
#print axioms deleted_load
end STune.Split.Values
