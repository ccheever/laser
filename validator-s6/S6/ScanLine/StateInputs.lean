import S6.ScanLine.ScalarIR
import S6.ScanLine.FieldsUpdate

/-!
[inferred] Replace one scalarized State field while retaining every other field
and bad_col through a checked read path. Source record order is irrelevant.
-- @ref LLP 0002.003.001#8-the-s6-pilot — whole-State reconstruction after bracket updates.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {c t : Config} {s : Scope} {state : LexState} {depth bad : Nat}

theorem depth_inputs_update (input : Inputs c (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]))
    (path : CoreRules.ReadPath lexerS3 a keep c t)
    (kept : ∀ name ∈ Scan.scanReadonly, name ≠ "s@1319.depth" → name ∈ keep)
    (depthRead : t.frame.read t.state "s@1319.depth" = .ok (u64 depth)) :
    Inputs t (({state with depth}).values "s@1319" ++ [("bad_col@1360",u32 bad)]) := by
  obtain ⟨_,_,_,_,frame,_,effect⟩ := path
  intro nv member
  simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | rfl
  all_goals first
    | exact depthRead
    | (rw [frame]; exact (effect.1.2.2.2.2.2 _ (kept _ (by simp [Scan.scanReadonly]) (by simp only [Prod.fst]; decide))).trans (input _ (by simp [LexState.values])))

theorem shared_fields (fields : FieldsAgree s.context state)
    (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 bad))
    (input : Inputs t (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]))
    (memory : t.state.mem = s.context.heap.mem) (initialized : t.state.initialized = s.context.heap.initialized) :
    SharedStateAgree scanLineFn t.frame t.state s.context :=
  ⟨memory,initialized,state_inouts fields badRead input⟩

end S6.ScanLine
