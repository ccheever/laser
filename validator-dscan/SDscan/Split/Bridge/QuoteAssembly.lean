import SDscan.Split.Bridge.Prefix
import SDscan.Split.Quote.Proof

/-! [inferred] Conditional assembly against the existing Quote proof.
The shared hypothesis supplies actual source-prefix footprints, not a
QuoteRow hypothesis. `StageBridge` itself remains unproved.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge the two existing memory premises without changing the frozen row.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000

theorem quote_slots : GoodSlots Quote.MemoryPremises.protectedHomes := by
  unfold GoodSlots
  decide +kernel

theorem quote_public_byte (a : EntryInput) (address : Addr) (domain : PublicByte a address) :
    Quote.commonByte a address := by
  rcases domain with outside | ⟨byte,bound,equal⟩
  · apply Or.inl
    change ¬ (a.imageBase.toNat ≤ address.toNat ∧
      address.toNat < a.imageBase.toNat+4*(before 2).words.length)
    rw [show (before 2).words.length = 6105 from word_count 2]
    exact outside
  · exact Or.inr ⟨byte,by omega,equal⟩

theorem quote_source_footprint (bridge : StageReplay 2 Quote.MemoryPremises.protectedHomes)
    (run : Run 2) (state : FragmentV1Machine.State) (i : Nat)
    (reached : Quote.SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    Footprint run.a Quote.MemoryPremises.protectedHomes (Quote.Dead.code i) state := by
  have admitted := Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 2 run.a run.memory run.target run.machine
  have entry := Reference.artifact 2 run.a run.target run.entry
  obtain ⟨old,_,_,⟨path⟩⟩ := bridge run.a (Quote.sourceInitial run).machine.mem
    (Quote.sourceInitial run) admitted machine entry
  have policyAt := path.prefix entry
  have runtime := Quote.source_runtime run [] trivial
  have truthful : SClean.ExecutablePath.Runtime lexerS3 Quote.sourceImage (Quote.sourceInitial run) :=
    ⟨runtime.placed,runtime.compatible,runtime.regions,runtime.aligned,runtime.nowrap,runtime.extent⟩
  obtain ⟨head,rfl,safe,located⟩ := reached
  have current : Word.Located Quote.sourceImage [Quote.Dead.code i]
      (Word.execute head (Quote.sourceInitial run)) := by
    refine ⟨⟨i,by simpa [Quote.sourceImage] using bound,?_,?_⟩,trivial⟩
    · change ((List.range 4359).map Quote.Dead.code)[i]? = some (Quote.Dead.code i)
      simp [List.getElem?_map,List.getElem?_range,bound]
    · rw [Word.execute_entry]
      exact pc
  exact located_prefix_policy Quote.sourceImage (Quote.sourceInitial run) _ policyAt
    Quote.source_placement truthful head (Quote.Dead.code i)
    safe located current

theorem quote_remaining_reads (bridge : StageReplay 2 Quote.MemoryPremises.protectedHomes)
    (run : Run 2) : Quote.ReadSites.RemainingReads run := by
  intro state i reached bound pc _direct _callback _excluded event member loaded byte small
  exact quote_public_byte run.a _
    ((quote_source_footprint bridge run state i reached bound pc).reads event member loaded byte small)

theorem quote_stores (bridge : StageReplay 2 Quote.MemoryPremises.protectedHomes)
    (run : Run 2) : Quote.MemoryPremises.Stores run := by
  intro state i reached bound pc direct _callback address bytes stored
  exact (quote_source_footprint bridge run state i reached bound pc).stores direct address bytes stored

theorem quote_of_stage_replay (bridge : StageReplay 2 Quote.MemoryPremises.protectedHomes) : QuoteRow :=
  Quote.proof_of_memory (quote_remaining_reads bridge) (quote_stores bridge)

theorem quote_of_bridge (bridge : StageBridge) : QuoteRow :=
  quote_of_stage_replay (bridge 2 (Or.inl rfl) _ quote_slots)

#print axioms quote_of_bridge
#print axioms quote_slots
end SDscan.Split.Bridge
