import SClean.IRTerminal

/-!
[inferred] Finite interpreter replay composes actual next and returned steps.
Fuel is unchanged because relocation preserves the frozen IR control graph;
target safety and readonly memory are established independently at each row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lift local pool transport to actual successful interpreter runs.
-/
namespace SClean.IRReplay
open Validator Showcase.FragmentV1 Lower.FragmentV1 IREnvironment
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem returned (a b : EntryInput) (sourcePool targetPool : Addr) (sourceMemory targetMemory : Mem)
    (facts : Facts a b sourcePool targetPool sourceMemory targetMemory) (fuel : Nat) (source target final : Config) (values : List Value)
    (origins : Origins a source) (related : IRRelation.Related a sourcePool targetPool source target)
    (ran : Showcase.FragmentV1.run lexerS3 fuel source = ⟨.returned values,final⟩) :
    ∃ targetFinal, Showcase.FragmentV1.run lexerS3 fuel target = ⟨.returned values,targetFinal⟩ ∧
      IRRelation.Related a sourcePool targetPool final targetFinal ∧ AccessSafe lexerS3 b fuel target ∧
      ImmutablePreserved lexerS3 b target.state.mem targetFinal.state.mem := by
  induction fuel generalizing source target final with
  | zero => cases ran
  | succ fuel ih =>
    cases stepped : Showcase.FragmentV1.step lexerS3 source with
    | next next =>
      have ranNext : Showcase.FragmentV1.run lexerS3 fuel next = ⟨.returned values,final⟩ := by
        simpa only [Showcase.FragmentV1.run,stepped] using ran
      obtain ⟨targetNext,targetStepped,relationNext,safe,immutable⟩ := IRNext.advance a b sourcePool targetPool sourceMemory targetMemory facts
        source target next origins related stepped
      have originsNext : Origins a next := BufferDescriptors.step _ lexerS3 source next origins stepped
      obtain ⟨targetFinal,targetRan,relationFinal,safeFinal,immutableFinal⟩ := ih next targetNext final originsNext relationNext ranNext
      refine ⟨targetFinal,?_,relationFinal,?_,Validator.Showcase.FragmentV1.immutable_trans immutable immutableFinal⟩
      · simpa only [Showcase.FragmentV1.run,targetStepped] using targetRan
      · simpa only [AccessSafe,targetStepped] using And.intro safe safeFinal
    | halt outcome stopped =>
      have same : (⟨outcome,stopped⟩ : Result) = ⟨.returned values,final⟩ := by
        simpa only [Showcase.FragmentV1.run,stepped] using ran
      have outcomeEq := congrArg Result.outcome same
      have finalEq := congrArg Result.config same
      change outcome = .returned values at outcomeEq
      change stopped = final at finalEq
      subst outcome
      subst stopped
      obtain ⟨targetFinal,targetStepped,relationFinal,safe,immutable⟩ := IRTerminal.returned a b sourcePool targetPool source target final values related stepped
      exact ⟨targetFinal,(by simp only [Showcase.FragmentV1.run,targetStepped]),relationFinal,
        (by simpa only [AccessSafe,targetStepped] using safe),immutable⟩

#print axioms returned
end SClean.IRReplay
