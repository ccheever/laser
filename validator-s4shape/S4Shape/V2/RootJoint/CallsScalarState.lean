import S4Shape.V2.RootJoint.CallsScalarPair

-- @ref LLP 0002.003#118-s4-the-route — restore the joint root relation from live reads after a direct read-only helper return.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootMemory RootSplit Snapshot
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem scalar_state (current : Current a c s count) (pair : Stages.StatePair a stage c d)
    (effectF : Effect LaserFragment.fn_935 c t (fun _ => False) [])
    (effectV : Effect shapeRoot d u (fun _ => False) [])
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (memory : PublicEqual (Public a) t u)
    (readsF : ∀ name, name ≠ dst → t.frame.read t.state name = c.frame.read c.state name)
    (readsV : ∀ name, name ≠ dst → u.frame.read u.state name = d.frame.read d.state name)
    (outside : ∀ name ∈ Stages.readNames stage, name ≠ dst)
    (stateOutside : ∀ name ∈ stateKeep, name ≠ dst) :
    Current a t s count ∧ Stages.StatePair a stage t u := by
  refine ⟨current_after_scalar current effectF immutable (fun name member => readsF name (stateOutside name member)),?_⟩
  refine ⟨memory,?_,Split.live_after pair.live effectV,effectV.2.1.trans pair.callers,?_,?_⟩
  · intro name member
    rw [effectF.1,effectV.1]
    exact pair.buffers name member
  · intro name member
    exact (readsF name (outside name member)).trans ((pair.reads name member).trans (readsV name (outside name member)).symm)
  · rw [effectV.1]; exact pair.bufferDistinct

#print axioms scalar_state
end S4Shape.V2.RootJoint.CallsReadTransport
