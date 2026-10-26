import S4Shape.V2.Root.ProgressCalls
import S4Shape.V2.Root.ProgressAssembly

/-!
[inferred] Macro replay consumes a nonempty frozen prefix and an independently
sized variant prefix. Thus an emit/scan refinement can replay an entire call,
without relating every internal frozen callee instruction to the optimized body.
-- @ref LLP 0002.003#118-s4-the-route — compose the actual frozen path with the closed local refinements.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

theorem exhausted_of_steps (p : Program) (c t : Config) (count fuel : Nat)
    (path : Steps p count c t) (bound : fuel ≤ count) :
    (run p fuel c).outcome = .exhausted := by
  induction path generalizing fuel with
  | refl c =>
    have zero : fuel = 0 := by omega
    subst fuel
    rfl
  | @cons c d count t first path ih =>
    cases fuel with
    | zero => rfl
    | succ fuel =>
      simpa only [run,first] using ih fuel (by omega)

theorem steps_shorter_than_completion (p : Program) (c t : Config) (count fuel : Nat)
    (path : Steps p count c t) (complete : (run p fuel c).outcome ≠ .exhausted) : count < fuel := by
  by_cases short : count < fuel
  · exact short
  · exact False.elim (complete (exhausted_of_steps p c t count fuel path (by omega)))

structure ReplayChunk (av : EntryInput) (c d t u : Config) where
  count : Nat
  positive : 0 < count
  frozen : Steps lexerS3 count c t
  variant : ReplayPrefix av d u

def ChunkReplay (related : Config → Config → Prop) (av : EntryInput) : Prop :=
  ∀ c d, related c d → (∃ t, step lexerS3 c = .next t) →
    ∃ t u, Nonempty (ReplayChunk av c d t u) ∧ related t u

theorem replay_returned_chunks (related : Config → Config → Prop) (af av : EntryInput)
    (next : ChunkReplay related av) (finish : ReturnReplay related af av)
    (fuel : Nat) (c d : Config) (frozen : Result) (pair : related c d)
    (executed : run lexerS3 fuel c = frozen)
    (returned : ∃ values, frozen.outcome = .returned values) :
    Nonempty (ReplayResult af av frozen d) := by
  induction fuel using Nat.strongRecOn generalizing c d with
  | ind fuel ih =>
    cases fuel with
    | zero =>
      obtain ⟨values,valuesEq⟩ := returned
      have exhausted : frozen.outcome = .exhausted := by rw [← executed]; rfl
      simp [exhausted] at valuesEq
    | succ fuel =>
      cases first : step lexerS3 c with
      | next firstState =>
        obtain ⟨t,u,⟨chunk⟩,paired⟩ := next c d pair ⟨firstState,first⟩
        have complete : (run lexerS3 (fuel+1) c).outcome ≠ .exhausted := by
          rw [executed]
          obtain ⟨values,valuesEq⟩ := returned
          rw [valuesEq]
          intro impossible
          cases impossible
        have short := steps_shorter_than_completion lexerS3 c t chunk.count (fuel+1) chunk.frozen complete
        have less : fuel+1-chunk.count < fuel+1 := by have := chunk.positive; omega
        have rest : run lexerS3 (fuel+1-chunk.count) t = frozen := by
          calc
            run lexerS3 (fuel+1-chunk.count) t =
                run lexerS3 (chunk.count+(fuel+1-chunk.count)) c := (chunk.frozen.run_eq _).symm
            _ = frozen := by rw [Nat.add_sub_of_le (Nat.le_of_lt short)]; exact executed
        obtain ⟨tail⟩ := ih (fuel+1-chunk.count) less t u paired rest
        exact ⟨tail.prepend chunk.variant⟩
      | halt outcome t =>
        have result : (⟨outcome,t⟩ : Result) = frozen := by simpa only [run,first] using executed
        obtain ⟨values,valuesEq⟩ := returned
        have out : outcome = .returned values := (congrArg Result.outcome result).trans valuesEq
        subst outcome
        exact result ▸ finish c d t values pair first

structure ChunkRows (related : EntryInput → EntryInput → Config → Config → Prop) : Prop where
  initial : AtRootEntries fun af av c d _ => Started d → related af av c d
  next : EmitRefines → ScanRefines → ∀ af av, ChunkReplay (related af av) av
  returned : EmitRefines → ScanRefines → ∀ af av, ReturnReplay (related af av) af av

theorem chunk_rows_of_step_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : StepRows related) : ChunkRows related where
  initial := rows.initial
  next := by
    intro emit scan af av c d paired ⟨t,first⟩
    obtain ⟨u,⟨prefix_⟩,pair⟩ := rows.next emit scan af av c d t paired first
    exact ⟨t,u,⟨⟨1,by decide,.single first,prefix_⟩⟩,pair⟩
  returned := rows.returned

theorem certified_replay_of_chunk_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : ChunkRows related) (emit : EmitRefines) (scan : ScanRefines) : CertifiedReplay := by
  intro af av c d pre entries same contract pools started frozen
  exact replay_returned_chunks (related af av) af av (rows.next emit scan af av)
    (rows.returned emit scan af av) frozen.fuel c d frozen.result
    (rows.initial af av c d pre entries same contract pools started) frozen.run
    ⟨frozen.values,frozen.returned⟩

theorem replay_rows_of_chunk_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : ChunkRows related) : Rows :=
  replay_rows_of_certified (certified_replay_of_chunk_rows related rows)

theorem root_progress_of_chunk_rows
    (related : EntryInput → EntryInput → Config → Config → Prop)
    (rows : ChunkRows related) : EmitRefines → ScanRefines → RootCompletes :=
  root_progress_of_certified_replay (certified_replay_of_chunk_rows related rows)

#print axioms replay_returned_chunks
#print axioms root_progress_of_chunk_rows
end S4Shape.V2.RootProgress
