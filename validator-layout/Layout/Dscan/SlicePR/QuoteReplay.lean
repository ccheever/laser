import Layout.Dscan.SlicePR.IdentifierReplay
import Layout.Dscan.SlicePR.QuoteOrdinary
import Layout.Dscan.SlicePR.Prefix
import SDscan.Split.Bridge.Headline

/-! [inferred] Stage-3 Quote replay retains the stronger read monitor through recovery.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — all ordinary and macro interiors share one completed path.
-/
namespace Layout.Dscan.SlicePR.QuoteReads
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem quote_prepend_policy (run : Run 2) (slots : List Nat)
    (s t : FragmentV1Machine.State) (future : Quote.Future run s)
    (left right : List Instr) (next : Quote.Future run (Word.execute left s))
    (split : future.code = left++next.code) (path : Quote.TargetPath right t)
    (held : PolicyPath (ReadFootprint run.a slots) right t)
    (rest : Quote.FutureResult run (Word.execute left s) (Word.execute right t) next)
    (later : PolicyPath (ReadFootprint run.a slots) rest.code (Word.execute right t)) :
    ∃ result : Quote.FutureResult run s t future,
      PolicyPath (ReadFootprint run.a slots) result.code t := by
  refine ⟨⟨right++rest.code,path.append _ _ t rest.path,?_,?_,?_⟩,
    (policyPath_append _ right rest.code t).mpr ⟨held,later⟩⟩
  · simpa only [split,Word.execute_append] using rest.registers
  · simpa only [split,Word.execute_append] using rest.memory
  · simpa only [split,Word.execute_append] using rest.ghosts

/-- [observed] This is the existing Quote traversal with policy threaded
through both branches. No new source provenance induction is a premise. -/
theorem quote_transfer_with_policy
    (run : Run 2) (slots : List Nat) (good : GoodSlots slots) (facts : Quote.SourceFacts run)
    (i : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s)
    (boundary : Quote.ContextBoundary run i s t)
    (held : PolicyPath (ReadFootprint run.a slots) future.code s) :
    ∃ result : Quote.FutureResult run s t future,
      PolicyPath (ReadFootprint run.a slots) result.code t := by
  have solve : ∀ n, ∀ (i : Nat) (s t : FragmentV1Machine.State) (future : Quote.Future run s),
      Quote.ContextBoundary run i s t → PolicyPath (ReadFootprint run.a slots) future.code s →
      future.code.length = n → ∃ result : Quote.FutureResult run s t future,
        PolicyPath (ReadFootprint run.a slots) result.code t := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro i s t future boundary held length
      by_cases changed : i = 3669
      · subst i
        obtain ⟨outcome,macroPolicy⟩ := macro_policy run slots s t future boundary
          (facts.quoteEntry s future.history boundary.sourcePC)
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
          | nil => exact terminal run slots good i s t future boundary changed shape held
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
              obtain ⟨decoded,targetSafe,inCode,nextBoundary⟩ := Quote.context_step run i j s t
                boundary changed edge pc safe.1
                (facts.reads s i future.history boundary.bound boundary.sourcePC)
              have path : Quote.TargetPath [Quote.Dead.code i] t := ⟨decoded,targetSafe,inCode,by
                intro instruction member
                have equal : instruction = Quote.Dead.code i := by simpa using member
                rw [equal]
                exact (Quote.source_decode_reserved i boundary.bound).2⟩
              have stepPolicy : PolicyPath (ReadFootprint run.a slots) [Quote.Dead.code i] t :=
                ⟨ordinary_guard run i s t boundary held.1.1,trivial⟩
              have less : next.code.length < n := by
                rw [←length]
                exact Quote.consumed_shorter _ _ _ split (by simp)
              obtain ⟨result,later⟩ := ih next.code.length less j _ _ next nextBoundary held.2 rfl
              exact quote_prepend_policy run slots s t future _ _ next split path stepPolicy result later
  exact solve future.code.length i s t future boundary held rfl


theorem completed_path (run : Run 2) : ∃ code,
    Word.Decodes code run.target ∧ Word.InCode (before 3).toArtifact code run.target ∧
    PolicyPath (ReadGuard run.a) code run.target ∧
    (Word.execute code run.target).machine.pc = run.target.entry.machine.x 30 := by
  have contract := Reference.admitted 2 run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine 2 run.a run.memory run.target run.machine
  have entry := Reference.artifact 2 run.a run.target run.entry
  have policyAt := Identifiers.prefix_reads run.a (Quote.sourceInitial run).machine.mem
    (Quote.sourceInitial run) contract machine entry
  obtain ⟨source⟩ := Quote.source_path run
  have held := prefix_path (before 2) (Quote.sourceInitial run) (ReadGuard run.a) policyAt
    source.instructions source.decoded source.inCode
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
  obtain ⟨result,guard⟩ := quote_transfer_with_policy run [] (by intro off member; contradiction)
    (quote_source_facts identifier_bridge run) 0 _ _ future (Quote.initial_context run) held
  exact ⟨result.code,result.path.decoded,result.path.inCode,guard,
    result.registers.pc.symm.trans future.returned⟩

theorem prefix_reads (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 (before 3).machine.mem (before 3).machine.initialized
      (before 3).machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 (before 3).toArtifact a initial) :
    PrefixPolicy (before 3) initial (ReadGuard a) := by
  obtain ⟨run,input,target⟩ := quote_stage_run identifier_bridge a memory initial contract machine entry
  obtain ⟨code,decoded,inCode,guard,returned⟩ := completed_path run
  rw [input,target] at guard
  rw [target] at decoded inCode returned
  apply prefix_policy (before 3) initial (ReadGuard a) code decoded inCode guard returned
  have input : initial.entry.input = a := by rw [entry.canonical]; rfl
  have snapshot : initial.entry.machine = initial.machine := by rw [entry.canonical]; rfl
  simpa only [input,snapshot] using entry.returnOutside

#print axioms completed_path
#print axioms prefix_reads
end Layout.Dscan.SlicePR.QuoteReads
