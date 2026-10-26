import S4Shape.V2.RootMemory.Return
import S4Shape.V2.RootMemory.Cells

-- @ref LLP 0002.003#118-s4-the-route — close the actual frozen/literal final suffix together at a shared scalar boundary.
namespace S4Shape.V2.RootMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxHeartbeats 2000000

/-- A local control boundary, before the final count-selection subtree. Only
the three scalar inputs to the suffix are related; private temporaries may
differ. Every public byte and initialized bit uses the existing relation. -/
def FinalBoundary (af : EntryInput) (c d : Config) : Prop :=
  PublicEqual (Public af) c d ∧ ∃ s : LexState, ∃ consumed : Nat,
    LiveFrame LaserFragment.fn_935 c ∧ LiveFrame shapeRoot d ∧
    Symbolic.Agrees c.frame c.state (RootSplit.Observation.env s consumed) ∧
    Symbolic.Agrees d.frame d.state (RootSplit.Observation.env s consumed) ∧
    c.todo = [.stmt RootSplit.returnSetup] ∧ d.todo = [.stmt Return.setup] ∧
    c.callers = [] ∧ d.callers = [] ∧ s.nref < 2^64

theorem final_boundary_replay (boundary : FinalBoundary af c d)
    (executed : run lexerS3 fuel c = frozen) (returned : frozen.outcome = .returned values) :
    Nonempty (ByteLockstep.Replayed (Public af) (rootWrites af) frozen d) := by
  obtain ⟨before,s,consumed,liveF,liveV,readsF,readsV,todoF,todoV,callersF,callersV,nref⟩ := boundary
  obtain ⟨nf,rf,runF,returnF,_,_,effectF⟩ := pure_return_suffix lexerS3 af LaserFragment.fn_935 c
    RootSplit.returnSetup (RootSplit.Observation.env s consumed) (RootSplit.Observation.finalEnv s consumed)
    RootSplit.Observation.keep [u64 (RootSplit.Observation.visibleCount s),u64 s.nref,u64 consumed]
    liveF (by
      intro name member
      have params : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
      rw [params] at member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp [RootSplit.Observation.keep])
    readsF (RootSplit.Observation.setup_exec s consumed nref) todoF callersF rfl
    (by
      have results : LaserFragment.fn_935.results = List.replicate 3 (.int .w64 .unsigned .size) := rfl
      rw [results]
      simp [Ty.accepts,u64,BEq.beq,instBEqWidth.beq])
  obtain ⟨nv,rv,runV,returnV,_,_,effectV⟩ := Return.literal_suffix af d s consumed liveV readsV todoV callersV nref
  have equal : rf = frozen := completed_results_equal lexerS3 c nf fuel rf frozen runF executed
    (by rw [returnF]; intro impossible; cases impossible)
    (by rw [returned]; intro impossible; cases impossible)
  have bytes : PublicEqual (Public af) rf.config rv.config :=
    public_equal_of_effects before effectF effectV (fun _ impossible => impossible.elim)
  have byteEffect : Hoare.ByteEffect (rootWrites af) d.state rv.config.state := by
    have effect := effectV.weaken (allowed := rootWrites af) (fun _ impossible => impossible.elim)
    exact ⟨effect.2.2.2.2.1,effect.2.2.2.2.2.1,effect.2.2.2.2.2.2.2.2⟩
  exact ⟨⟨nv,rv,runV,returnV.trans (returnF.symm.trans (congrArg Result.outcome equal)),
    equal ▸ bytes,byteEffect⟩⟩

#print axioms final_boundary_replay
end S4Shape.V2.RootMemory
