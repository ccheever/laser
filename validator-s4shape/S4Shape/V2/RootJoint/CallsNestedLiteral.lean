import S4Shape.V2.RootJoint.CallsNestedRuns

-- @ref LLP 0002.003#118-s4-the-route — check the two literal call graphs before restoring the suspended lex_spans frame under nested scan execution.
namespace S4Shape.V2.RootJoint.CallsNestedCallers
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem frozen_no_root_calls : NoRootCalls lexerS3 := by unfold NoRootCalls; decide +kernel

theorem variant_no_root_calls : NoRootCalls shapeProgram := by unfold NoRootCalls; decide +kernel

theorem root_saved_names (setup : CallSetup p fn c base) (scope : c.callers = [])
    (function : c.frame.function = "lex_spans") :
    ∀ caller ∈ base.callers, caller.frame.function = "lex_spans" := by
  intro caller member
  rw [setup.callers,scope] at member
  have eq := List.mem_singleton.mp member
  subst caller
  exact function

#print axioms frozen_no_root_calls
#print axioms variant_no_root_calls
end S4Shape.V2.RootJoint.CallsNestedCallers
