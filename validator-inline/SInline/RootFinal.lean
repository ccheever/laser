import SInline.RootByteReplay
import SInline.ExtendLocals
import SInline.RootRead
import S4Shape.V2.RootMemory.FinalBoundary

-- @ref LLP 0002.003#118-s4-the-route — discharge the real final count selection and root return in the enlarged inline frame.
namespace SInline.RootFinal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape S4Shape.V2.RootMemory
open RootSplit.Observation (env keep visibleCount)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem literal_suffix (a : EntryInput) (d : Config) (s : LexState) (consumed : Nat)
    (live : LiveFrame inlineRoot d) (agree : Symbolic.Agrees d.frame d.state (env s consumed))
    (todo : d.todo = [.stmt Return.setup]) (callers : d.callers = []) (nref : s.nref < 2^64) :
    ∃ fuel result, run inlineProgram fuel d = result ∧
      result.outcome = .returned [u64 (visibleCount s),u64 s.nref,u64 consumed] ∧
      AccessSafe inlineProgram a fuel d ∧
      ImmutablePreserved inlineProgram a d.state.mem result.config.state.mem ∧
      Effect inlineRoot d result.config (fun _ => False) [] := by
  apply pure_return_suffix inlineProgram a inlineRoot d Return.setup (env s consumed)
    (Return.finalEnv s consumed) keep _ live
  · have params : inlineRoot.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
    intro name member
    rw [params] at member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> simp [keep]
  · exact agree
  · exact ExtendLocals.core_pure S4Shape.V2.shapeRoot.locals inlineRoot.locals CallerDeclarations.root
      keep Symbolic.noLengths Return.setup _ _ _ (Return.setup_exec s consumed nref)
  · exact todo
  · exact callers
  · rfl
  · have results : inlineRoot.results = List.replicate 3 (.int .w64 .unsigned .size) := rfl
    rw [results]
    simp [Ty.accepts,u64,BEq.beq,instBEqWidth.beq]

 theorem replay (a : EntryInput) (c d : Config) (facts : RootCheckpoints.Facts a .returned c d)
    (executed : run lexerS3 fuel c = frozen) (returned : frozen.outcome = .returned values) :
    Nonempty (RootReplay.Replayed (Public a) (rootWrites a) frozen d) := by
  obtain ⟨s,consumed,liveF,callersF,inputsF,todoF,nref⟩ := facts.source
  have inputsV : Inputs d (env s consumed) := RootRead.inputs (by
    intro nv member
    have named : nv.1 ∈ Stages.readNames .returned := by
      simp only [env,List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl | rfl <;> simp [Stages.readNames]
    exact (facts.pair.reads nv.1 named).symm.trans (inputsF nv member))
  have todoV : d.todo = [.stmt Return.setup] := by
    have law := facts.todo
    change d.todo = [.stmt (RootCode.rewrite Return.setup)] at law
    simpa only [RootCode.return_setup] using law
  obtain ⟨nf,rf,runF,returnF,_,_,effectF⟩ := pure_return_suffix lexerS3 a LaserFragment.fn_935 c
    RootSplit.returnSetup (env s consumed) (RootSplit.Observation.finalEnv s consumed)
    keep [u64 (visibleCount s),u64 s.nref,u64 consumed]
    liveF (by
      intro name member
      have params : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
      rw [params] at member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl <;> simp [keep])
    (agrees_of_inputs inputsF) (RootSplit.Observation.setup_exec s consumed nref) todoF callersF rfl
    (by
      have results : LaserFragment.fn_935.results = List.replicate 3 (.int .w64 .unsigned .size) := rfl
      rw [results]
      simp [Ty.accepts,u64,BEq.beq,instBEqWidth.beq])
  obtain ⟨nv,rv,runV,returnV,_,_,effectV⟩ := literal_suffix a d s consumed facts.live (agrees_of_inputs inputsV)
    todoV facts.pair.callers nref
  have equal : rf = frozen := completed_results_equal lexerS3 c nf fuel rf frozen runF executed
    (by rw [returnF]; intro impossible; cases impossible)
    (by rw [returned]; intro impossible; cases impossible)
  have before : PublicEqual (Public a) c d := facts.pair.memory
  have bytes : PublicEqual (Public a) rf.config rv.config :=
    public_equal_of_effects before effectF effectV (fun _ impossible => impossible.elim)
  have byteEffect : Hoare.ByteEffect (rootWrites a) d.state rv.config.state :=
    CallLockstep.effect_bytes (effectV.weaken (fun _ impossible => impossible.elim))
  exact ⟨⟨nv,rv,runV,returnV.trans (returnF.symm.trans (congrArg Result.outcome equal)),equal ▸ bytes,byteEffect⟩⟩

#print axioms literal_suffix
#print axioms replay
end SInline.RootFinal
