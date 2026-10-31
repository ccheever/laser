import SDscan.Split.Bridge.Slices
import SDscan.Split.Bridge.PolicyAdapters
import SDscan.Split.Bridge.IdentifierAssembly
import SDscan.Split.Bridge.QuoteAssembly

/-! [observed] Instrument Quote.transfer_of_source_facts with one suffix
policy. The same positive-progress traversal consumes actual source snippets
and appends complete target paths, including recovery. X1 and X2 are the only
open hypotheses of QuoteExtension.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the same shape observation through the stage-3 extension.
-/
namespace SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem quote_source_facts (identifiers : IdentifierBridge) (run : Run 2) : Quote.SourceFacts run := by
  have stores := quote_stores (identifiers _ quote_slots) run
  have reads := Quote.ReadSites.reads_of_remaining run stores
    (quote_remaining_reads (identifiers _ quote_slots) run)
  have base := Quote.RootEnd.base_stores run (Quote.MemoryPremises.base_stores run stores)
  have protectedStores := Quote.quote_store_protected run (Quote.FramePointer.source_quote_stores run base)
  exact ⟨Quote.source_reads_of_indirect run (Quote.FramePointer.source_indirect_reads run base reads),
    Quote.MemoryPremises.source_flow run stores,
    Quote.source_entry_of_limit run protectedStores (Quote.MemoryPremises.quote_limit run stores)⟩

theorem quote_prepend_policy (run : Run 2) (slots : List Nat)
    (s t : FragmentV1Machine.State) (future : Quote.Future run s)
    (left right : List Instr) (next : Quote.Future run (Word.execute left s))
    (split : future.code = left++next.code) (path : Quote.TargetPath right t)
    (held : PolicyPath (Footprint run.a slots) right t)
    (rest : Quote.FutureResult run (Word.execute left s) (Word.execute right t) next)
    (later : PolicyPath (Footprint run.a slots) rest.code (Word.execute right t)) :
    ∃ result : Quote.FutureResult run s t future,
      PolicyPath (Footprint run.a slots) result.code t := by
  refine ⟨⟨right++rest.code,path.append _ _ t rest.path,?_,?_,?_⟩,
    (policyPath_append _ right rest.code t).mpr ⟨held,later⟩⟩
  · simpa only [split,Word.execute_append] using rest.registers
  · simpa only [split,Word.execute_append] using rest.memory
  · simpa only [split,Word.execute_append] using rest.ghosts

/-- [observed] This is the existing Quote traversal with policy threaded
through both branches. No new source provenance induction is a premise. -/
theorem quote_transfer_with_policy (x1 : X1Slice) (x2 : X2Slice)
    (run : Run 2) (slots : List Nat) (good : GoodSlots slots) (facts : Quote.SourceFacts run)
    (i : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s)
    (boundary : Quote.ContextBoundary run i s t)
    (held : PolicyPath (Footprint run.a slots) future.code s) :
    ∃ result : Quote.FutureResult run s t future,
      PolicyPath (Footprint run.a slots) result.code t := by
  have solve : ∀ n, ∀ (i : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s),
      Quote.ContextBoundary run i s t → PolicyPath (Footprint run.a slots) future.code s →
      future.code.length = n → ∃ result : Quote.FutureResult run s t future,
        PolicyPath (Footprint run.a slots) result.code t := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro i s t future boundary held length
      by_cases changed : i = 3669
      · subst i
        obtain ⟨outcome,macroPolicy⟩ := x2 run slots good s t future boundary
          (facts.quoteEntry s future.history boundary.sourcePC) held
        obtain ⟨next,split⟩ := future.consume run s outcome.sourceCode outcome.located
        have less : next.code.length < n := by
          rw [←length]
          exact Quote.consumed_shorter _ _ _ split outcome.progress
        rw [split,policyPath_append] at held
        obtain ⟨rest,later⟩ := ih next.code.length less outcome.join _ _ next outcome.boundary held.2 rfl
        exact quote_prepend_policy run slots s t future _ _ next split outcome.path macroPolicy rest later
      · have nonempty := Quote.future_nonempty run i s t future boundary
        cases shape : future.code with
        | nil => exact False.elim (nonempty shape)
        | cons instruction tail =>
          have actual := Quote.future_head run i s t future boundary instruction tail shape
          subst instruction
          cases tail with
          | nil => exact x1.terminal run slots good i s t future boundary changed shape held
          | cons second rest =>
            have located := Quote.boundary_current_located run i s t future boundary
            obtain ⟨next,split⟩ := future.consume run s [Quote.Dead.code i] located
            have nextShape : next.code = second::rest := by
              rw [shape] at split
              exact (List.cons.inj split).2.symm
            have safe := future.safe
            rw [split,Word.safe_append] at safe
            have notHost := next.not_host run _ (by rw [nextShape]; simp)
            rcases facts.flow s i future.history boundary.bound boundary.sourcePC with returned | ⟨j,edge,pc⟩
            · exact False.elim (notHost returned)
            · rw [split,policyPath_append] at held
              obtain ⟨path,stepPolicy,nextBoundary⟩ := x1.ordinary run slots good i j s t future
                boundary changed edge pc safe.1
                (facts.reads s i future.history boundary.bound boundary.sourcePC) held.1.1
              have less : next.code.length < n := by
                rw [←length]
                exact Quote.consumed_shorter _ _ _ split (by simp)
              obtain ⟨result,later⟩ := ih next.code.length less j _ _ next nextBoundary held.2 rfl
              exact quote_prepend_policy run slots s t future _ _ next split path stepPolicy result later
  exact solve future.code.length i s t future boundary held rfl

theorem quote_stage_run (identifiers : IdentifierBridge)
    (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (before 3).machine.mem (before 3).machine.initialized
      (before 3).machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 (before 3).toArtifact a initial) :
    ∃ run : Run 2, run.a = a ∧ run.target = initial := by
  have first := refines_of_transfer 0 SShape.lexer_shaped_refines HelperIdent.proof
  have second := refines_of_transfer 1 first
    (inline_of_stage_replay (identifiers [] (by intro offset member; contradiction)))
  obtain ⟨run,input,_memory,target,_rest⟩ := SourceWitness.paired 2 second a memory initial contract machine entry
  exact ⟨run,input,target⟩

theorem quote_stage_path (x1 : X1Slice) (x2 : X2Slice) (identifiers : IdentifierBridge)
    (run : Run 2) (slots : List Nat) (good : GoodSlots slots) :
    ∃ old : SShape.Run, old.a = run.a ∧ old.target = scalarInitial 3 run.a run.target ∧
      Nonempty (ReplayPath 3 run.a run.target old.observation slots) := by
  have contract := Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 2 run.a run.memory run.target run.machine
  have entry := Reference.artifact 2 run.a run.target run.entry
  obtain ⟨old,input,initial,⟨certificate⟩⟩ := identifiers slots good run.a
    (Quote.sourceInitial run).machine.mem (Quote.sourceInitial run) contract machine entry
  have observation := completion_observation_unique (before 2) run.a (Quote.sourceInitial run)
    old.observation run.observation (certificate.completion contract machine entry) run.sourceCompletion
  obtain ⟨source⟩ := Quote.source_path run
  have outside : ¬ InsideImage (before 2).words (Quote.sourceInitial run).entry.input.imageBase
      ((Quote.sourceInitial run).entry.machine.x 30) := by
    unfold Quote.sourceInitial
    rw [entry.canonical]
    exact entry.returnOutside
  obtain ⟨tail,split⟩ := decoded_prefix (before 2) source.instructions certificate.code
    (Quote.sourceInitial run) _ source.decoded source.inCode certificate.decoded certificate.returned outside
  have sourcePolicy := certificate.footprints
  rw [split,policyPath_append] at sourcePolicy
  let future : Quote.Future run (Quote.sourceInitial run) := {
    code := source.instructions
    located := Quote.source_located run source
    safe := source.safe
    returned := by
      have returned := source.returned
      change (Word.execute source.instructions (Quote.sourceInitial run)).machine.pc = run.target.machine.x 30 at returned
      rw [run.entry.canonical]
      exact returned
    observed := source.observed
    abi := source.abi
    history := ⟨[],rfl,trivial,trivial⟩ }
  obtain ⟨result,footprints⟩ := quote_transfer_with_policy x1 x2 run slots good
    (quote_source_facts identifiers run) 0 _ _ future (Quote.initial_context run) sourcePolicy.1
  have observed := Quote.observe_pair run _ _ 0 result.registers result.memory result.ghosts future.observed
  rw [←observation] at observed
  have path : ReplayPath 3 run.a run.target old.observation slots := {
    code := result.code
    decoded := result.path.decoded
    safe := result.path.safe
    inCode := result.path.inCode
    reserved := result.path.reserved
    footprints := footprints
    returned := result.registers.pc.symm.trans future.returned
    observed := observed
    abi := Quote.abi_pair run _ _ 0 result.registers future.abi }
  exact ⟨old,input,initial,⟨path⟩⟩

theorem quoteExtension_of_slices (x1 : X1Slice) (x2 : X2Slice) : QuoteExtension := by
  intro identifiers slots good a memory initial contract machine entry
  obtain ⟨run,input,target⟩ := quote_stage_run identifiers a memory initial contract machine entry
  obtain ⟨old,oldInput,oldTarget,path⟩ := quote_stage_path x1 x2 identifiers run slots good
  rw [input,target] at oldTarget path
  exact ⟨old,oldInput.trans input,oldTarget,path⟩

#print axioms quote_source_facts
#print axioms quote_transfer_with_policy
#print axioms quoteExtension_of_slices
end SDscan.Split.Bridge
