import S4Shape.V2.RootMemory.LiteralStores

-- @ref LLP 0002.003#117-s3-the-generic-verified-lowering-proved — inherit direct-store bounds from the completed frozen effect, without rederiving root credits.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 1000000

private theorem prefix_exhausted (path : Steps p count c t) (bound : fuel ≤ count) :
    (run p fuel c).outcome = .exhausted := by
  induction path generalizing fuel with
  | refl _ =>
    have : fuel = 0 := by omega
    subst fuel
    rfl
  | cons first _ ih =>
    cases fuel with
    | zero => rfl
    | succ fuel => simpa only [run,first] using ih (by omega)

theorem prefix_shorter (path : Steps p count c t)
    (executed : run p fuel c = result) (returned : result.outcome = .returned values) : count < fuel := by
  by_cases shorter : count < fuel
  · exact shorter
  · have exhausted := prefix_exhausted path (show fuel ≤ count by omega)
    rw [executed,returned] at exhausted
    cases exhausted

theorem safe_tail (path : Steps p count c t) (safe : AccessSafe p a (count+fuel) c) :
    AccessSafe p a fuel t := by
  induction path with
  | refl _ => simpa only [Nat.zero_add] using safe
  | cons first _ ih =>
    simp only [Nat.succ_add,AccessSafe,first] at safe
    exact ih safe.2

theorem returned_after_prefix (path : Steps p count c t)
    (executed : run p fuel c = result) (returned : result.outcome = .returned values) :
    run p (fuel-count) t = result := by
  have bound := prefix_shorter path executed returned
  have equality := path.run_eq (fuel-count)
  rw [Nat.add_sub_of_le (Nat.le_of_lt bound),executed] at equality
  exact equality.symm

theorem safe_next_after_prefix (path : Steps p count initial c)
    (executed : run p fuel initial = result) (returned : result.outcome = .returned values)
    (safe : AccessSafe p a fuel initial) (next : step p c = .next t) :
    SafeTransition p a c.state t.state := by
  have whole := path.trans (.single next)
  have bound := prefix_shorter whole executed returned
  have budget : count+(1+(fuel-(count+1))) = fuel := by omega
  rw [← budget] at safe
  have localSafe := safe_tail path safe
  simp only [Nat.one_add,AccessSafe,next] at localSafe
  exact localSafe.1

/-- Every write of a selected actual frozen step lies in the root footprint.
This uses the S3 postcondition on the same completed run, including writes
later overwritten or outside the selected observation prefix. -/
theorem frozen_step_writes (pre : RootPre af initial)
    (executed : run lexerS3 fuel initial = result)
    (returned : result.outcome = .returned values)
    (safe : AccessSafe lexerS3 af fuel initial) (path : Steps lexerS3 count initial c)
    (next : step lexerS3 c = .next t)
    (trace : ScanMemory.Trace c.state t.state localWrites) :
    ScanMemory.WritesWithin (rootWrites af) localWrites := by
  have whole := path.trans (.single next)
  have bound := prefix_shorter whole executed returned
  obtain ⟨before,beforeTrace⟩ := ScanMemory.steps_trace path
    (safe_prefix path (by omega) safe)
  have suffixRun := returned_after_prefix whole executed returned
  have budget : (count+1)+(fuel-(count+1)) = fuel := by omega
  have suffixSafe := safe_tail whole (budget ▸ safe)
  obtain ⟨after,afterTrace⟩ := returned_trace suffixRun returned suffixSafe
  have completeTrace := beforeTrace.trans (trace.trans afterTrace)
  have effect := frozen_effect af initial fuel result pre executed values returned
  obtain ⟨_,_,_,_,_,_,_,_,delta,accesses,stores⟩ := effect
  have bounded := completeTrace.within_of_log accesses stores
  intro w member j fit
  exact bounded w (List.mem_append_right _ (List.mem_append_left _ member)) j fit

/-- All nineteen literal stores now form memory-preserving replay chunks on
actual frozen root paths. Only their two scalar evaluations and control
alignment remain to be supplied by the enclosing loop relation. -/
theorem literal_store_chunk_on_run (i : Fin 19) (af : EntryInput)
    (initial c d t : Config) (restF restV : List Task)
    (pre : RootPre af initial) (executed : run lexerS3 fuel initial = result)
    (returned : result.outcome = .returned values) (safe : AccessSafe lexerS3 af fuel initial)
    (path : Steps lexerS3 count initial c) (before : PublicEqual (Public af) c d)
    (inputs : LiteralStores.Inputs i c d)
    (todoF : c.todo = .stmt (LiteralStores.frozenAt i).stmt :: restF)
    (todoV : d.todo = .stmt (LiteralStores.variantAt i).stmt :: restV)
    (next : step lexerS3 c = .next t) :
    ∃ u, Nonempty (ByteLockstep.Chunk (rootWrites af) c d t u) ∧ PublicEqual (Public af) t u :=
  LiteralStores.chunk i af c d t restF restV before inputs todoF todoV next
    (safe_next_after_prefix path executed returned safe next)
    (fun _ trace => frozen_step_writes pre executed returned safe path next trace)

#print axioms frozen_step_writes
#print axioms literal_store_chunk_on_run
end S4Shape.V2.RootMemory
