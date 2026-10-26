import S4Shape.Effects
import S4Shape.V2.ScanMemory.Steps
import Validator.Showcase.LexerCore.Composition
import Validator.Showcase.LexerCore.Helpers

-- @ref LLP 0002.003#118-s4-the-route — reuse S3's actual frozen scan execution and its complete footprint.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

variable {a : EntryInput} {c : Config} {s : LexState} {start finish available : Nat}

/-- Read the exact mathematical values packed by ScanPre, without evaluating
the optimized body or replacing the frozen entry predicate by its postcondition. -/
theorem scan_writes_eq (ready : ScanReady a c s start finish available)
    (inputs : Inputs c (s.values "s@1319" ++ [("start@1300",u64 start),
      ("end@1289",u64 finish),("bad_col@1360",u32 1)])) :
    scanWritesFor a c = scanWrites a s start finish := by
  have inputBound : a.n ≤ 16777214 := ready.1.1.1.1
  have tokenBound : a.tokenCapacity < 2^53 := ready.1.1.1.2.2.1
  have startBound : start ≤ a.n := Nat.le_trans (Nat.le_of_lt ready.2.2.2.2.2.2.1) ready.2.2.2.2.2.2.2.1
  have finishBound : finish ≤ a.n := ready.2.2.2.2.2.2.2.1
  have bounded := ready.2.2.2.1
  have ntok : localNat c "s@1319.ntok" = s.ntok := by
    have read := inputs ("s@1319.ntok",u64 s.ntok) (by simp [LexState.values])
    simp only [localNat,read,u64]
    exact Nat.mod_eq_of_lt (by have := bounded.1; omega)
  have startValue : localNat c "start@1300" = start := by
    have read := inputs ("start@1300",u64 start) (by simp)
    simp only [localNat,read,u64]
    exact Nat.mod_eq_of_lt (by omega)
  have finishValue : localNat c "end@1289" = finish := by
    have read := inputs ("end@1289",u64 finish) (by simp)
    simp only [localNat,read,u64]
    exact Nat.mod_eq_of_lt (by omega)
  simp only [scanWritesFor,scanWrites,ntok,startValue,finishValue]

structure FrozenRun (a : EntryInput) (c : Config) where
  values : List Value
  exit : Config
  fuel : Nat
  segment : Segment lexerS3 LaserFragment.fn_934.body c .returned values exit fuel
  safe : AccessSafe lexerS3 a fuel {c with todo := .stmt LaserFragment.fn_934.body :: c.todo}
  immutable : ImmutablePreserved lexerS3 a c.state.mem exit.state.mem
  effect : Effect LaserFragment.fn_934 c exit (scanWritesFor a c) scanMutable

/-- S3 supplies this witness directly. There is no new execution premise,
callee-summary premise, or assumption of the scan's eventual output. -/
theorem frozen_run (pre : ScanPre a c) : Nonempty (FrozenRun a c) := by
  rcases pre with ⟨s,start,finish,available,entry,ready,inputs⟩
  have summary := scan_line_summary a (helper_summaries a) c s start finish available
    LaserFragment.fn_934 (by rfl)
  obtain ⟨exit_,vs,t,n,segment,post,safe,immutable⟩ := summary c ⟨entry.2.1,entry,ready,inputs⟩
  cases exit_ <;> simp only [Posts.at,returns] at post
  case returned =>
    have effect : Effect LaserFragment.fn_934 c t (scanWrites a s start finish) scanMutable := by
      rcases post with ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,effect⟩
      exact effect.2
    exact ⟨⟨vs,t,n,segment,safe,immutable,scan_writes_eq ready inputs ▸ effect⟩⟩

theorem FrozenRun.trace (run : FrozenRun a c) :
    ∃ ws, Trace c.state run.exit.state ws ∧ WritesWithin (scanWritesFor a c) ws := by
  obtain ⟨ws,trace⟩ := segment_trace run.segment run.safe
  obtain ⟨_,_,_,_,_,_,_,_,delta,accesses,bounded⟩ := run.effect
  exact ⟨ws,trace,trace.within_of_log accesses bounded⟩

#print axioms frozen_run
#print axioms FrozenRun.trace
end S4Shape.V2.ScanMemory
