import S6.SurfaceFrameExact
import S6.Completion

-- @ref LLP 0002.003.001#8-the-s6-pilot — reuse frame_exec with exact bytes and initialized bits.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Surface Validator.Showcase.FragmentV1.Lexer
open Validator.Showcase.FragmentV1.Lexer.Simple Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

/-- The frozen callee certificate retains its exact store model, unlike the
weaker public frame summary. This is reusable at all three template call sites. -/
theorem frame_joint (a : EntryInput) (c : Config) (index : Nat) (depth : BitVec 32)
    (ready : FrameReady LaserFragment.fn_946 c) (tokens : Tokens a c)
    (hi : index < a.tokenCapacity)
    (inputs : Inputs c [("at@1288",u64 index),("depth@1298",.bits .w32 depth)]) :
    ∃ t, Checked lexerS3 a LaserFragment.fn_946.body c .returned [] t ∧ t.frame = c.frame ∧
      t.state.mem = (frameModel a c.state index depth).mem ∧
      t.state.initialized = (frameModel a c.state index depth).initialized := by
  obtain ⟨env,run⟩ := frame_exec a c.state index depth tokens.1.1.2.2.1 hi
  rw [← frame_code] at run
  obtain ⟨t,path,hframe,rel,_⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (storeRelation_refl c _) (token_lengths tokens) run
  exact ⟨t,path,hframe,rel.2.2.1,rel.2.2.2.1⟩

theorem frame_refines_surface (a : EntryInput) (c : Config) (index fuel : Nat) (depth : BitVec 32)
    (ready : FrameReady LaserFragment.fn_946 c) (tokens : Tokens a c)
    (hi : index < a.tokenCapacity)
    (inputs : Inputs c [("at@1288",u64 index),("depth@1298",.bits .w32 depth)])
    (callers : c.callers = []) (values : List Value)
    (normal : (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_946.body :: c.todo}).outcome = .returned values) :
    ∃ final, BodyPath layouts p frame.body (frameScope a c.state index depth ["at","depth"]) .normal
      ⟨final,[],["at","depth"]⟩ ∧
      values = [] ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_946.body :: c.todo}).config.state.mem = final.heap.mem ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_946.body :: c.todo}).config.state.initialized = final.heap.initialized := by
  obtain ⟨t,checked,hframe,mem,init⟩ := frame_joint a c index depth ready tokens hi inputs
  obtain ⟨madeFuel,madeFinal,madeRun,madeState,_⟩ := checked_return_run lexerS3 a
    LaserFragment.fn_946.body c t [] checked callers
    (by rw [hframe,ready.2.1]; exact ⟨rfl,rfl⟩)
  have actual := (completed_unique lexerS3 {c with todo := .stmt LaserFragment.fn_946.body :: c.todo}
    fuel madeFuel (by rw [normal]; intro bad; cases bad) (by rw [madeRun]; intro bad; cases bad)).trans madeRun
  have align : a.tokens.toNat % 4 = 0 :=
    (tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2
  refine ⟨frameContext a (frameModel a c.state index depth) index depth,
    frame_source_path a c.state index depth ["at","depth"] hi (token_nowrap tokens) align,?_,?_,?_⟩
  · rw [actual] at normal
    exact (Outcome.returned.inj normal).symm
  · rw [actual]
    exact (congrArg State.mem madeState).trans mem
  · rw [actual]
    exact (congrArg State.initialized madeState).trans init

#print axioms frame_refines_surface
end S6.Pilot
