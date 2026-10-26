import S4Shape.V2.RootSplit
import Validator.S3.Source

-- @ref LLP 0002.003#118-s4-the-route — reuse the frozen root execution and contract, without reducing its body.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

theorem completed_results_equal (p : Program) (c : Config) (n k : Nat)
    (r s : Result) (hr : run p n c = r) (hs : run p k c = s)
    (nr : r.outcome ≠ .exhausted) (ns : s.outcome ≠ .exhausted) : r = s := by
  by_cases bound : n ≤ k
  · have eq := fuel_monotone p n k c bound (by rwa [hr])
    rw [hr, hs] at eq
    exact eq.symm
  · have eq := fuel_monotone p k n c (by omega) (by rwa [hs])
    rw [hr, hs] at eq
    exact eq

theorem observed_returned (a : EntryInput) (r : Result) (o : Observation)
    (observed : observeResult a r = some o) : ∃ vs, r.outcome = .returned vs := by
  cases out : r.outcome <;> simp [observeResult, out] at observed
  case returned vs => exact ⟨vs, rfl⟩

theorem frozen_post (a : EntryInput) (c : Config) (n : Nat) (r : Result)
    (pre : RootPre a c) (hr : run lexerS3 n c = r)
    (vs : List Value) (returned : r.outcome = .returned vs) :
    RootReturned a c vs r.config := by
  obtain ⟨_, m, contract, start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have function : c.frame.function = "lex_spans" := by rw [canonical]; rfl
  have callers : c.callers = [] := by rw [canonical]; rfl
  obtain ⟨k, s, hs, post, _, _⟩ := lex_spans_summary a (helper_summaries a) c c
    ⟨function, callers, rfl, m, contract, start⟩
  have complete : s.outcome ≠ .exhausted := by
    intro exhausted
    simp only [Posts.outcome, exhausted] at post
  have equal := completed_results_equal lexerS3 c n k r s hr hs
    (by rw [returned]; intro h; cases h) complete
  rw [← equal, returned] at post
  exact post

theorem frozen_effect (a : EntryInput) (c : Config) (n : Nat) (r : Result)
    (pre : RootPre a c) (hr : run lexerS3 n c = r)
    (vs : List Value) (returned : r.outcome = .returned vs) :
    Effect LaserFragment.fn_935 c r.config (rootWrites a) [] := by
  obtain ⟨_, _, _, _, _, _, _, _, _, _, _, effect⟩ :=
    frozen_post a c n r pre hr vs returned
  exact effect

theorem frozen_level_zero_initialized (a : EntryInput) (c : Config) (n : Nat) (r : Result)
    (pre : RootPre a c) (hr : run lexerS3 n c = r)
    (vs : List Value) (returned : r.outcome = .returned vs) :
    r.config.state.initialized a.scratch = true := by
  obtain ⟨s, count, _, _, resources, _⟩ := frozen_post a c n r pre hr vs returned
  have stack := resources.2.2.2.2.2.2
  have positive := stack.1
  have initialized := stack.2.2.2.1 0 (by omega) 0 (by decide)
  simpa using initialized

#print axioms frozen_post
#print axioms frozen_effect
#print axioms frozen_level_zero_initialized
end S4Shape.V2.RootMemory
