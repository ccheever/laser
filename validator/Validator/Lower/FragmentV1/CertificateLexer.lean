import Validator.Lower.FragmentV1.CertificateLexerParts
open Validator Validator.Showcase.FragmentV1 Validator.Lower.FragmentV1
/-!
[observed] The concrete lexer image satisfies the syntactic certificate.
This theorem asserts no execution refinement or IR termination.
-- @ref LLP 0002.003#34-producers — assemble checked lowering, labels, nodes, calls and image fields.
-/
namespace ConcreteCertificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem state_append (head tail : Lower.FragmentV1Alloc.BuildState) :
    state (Lower.FragmentV1Alloc.appendFunction head tail) = Certificate.appendFunction (state head) (state tail) := by
  simp only [state, Lower.FragmentV1Alloc.appendFunction, Certificate.appendFunction, List.map_append, List.map_reverse]

@[simp] theorem state_fresh (s : Lower.FragmentV1Alloc.BuildState) : (state s).fresh = s.fresh := rfl

theorem lowered : Certificate.lowerProgram lexerS3 Lower.FragmentV1Alloc.lexerAllocation = .ok (state Lower.FragmentV1Alloc.lexerSymbolic) := by
  rw [Certificate.lowerProgram_from_root lexerS3 Lower.FragmentV1Alloc.lexerAllocation LaserFragment.fn_935 Lower.FragmentV1Alloc.lexer_root,
    Lower.FragmentV1Alloc.lexer_others]
  rw [Certificate.lowerFunctions_step lowered00, state_fresh, Certificate.lowerFunctions_step lowered01, state_fresh,
    Certificate.lowerFunctions_step lowered02, state_fresh, Certificate.lowerFunctions_step lowered03, state_fresh,
    Certificate.lowerFunctions_step lowered04, state_fresh, Certificate.lowerFunctions_step lowered05, state_fresh,
    Certificate.lowerFunctions_step lowered06, state_fresh, Certificate.lowerFunctions_step lowered07, state_fresh,
    Certificate.lowerFunctions_step lowered08, state_fresh, Certificate.lowerFunctions_step lowered09, state_fresh,
    Certificate.lowerFunctions_step lowered10, state_fresh, Certificate.lowerFunctions_step lowered11, state_fresh,
    Certificate.lowerFunctions_step lowered12, state_fresh, Certificate.lowerFunctions_step lowered13, state_fresh,
    Certificate.lowerFunctions_step lowered14, state_fresh, Certificate.lowerFunctions_step lowered15, state_fresh,
    Certificate.lowerFunctions_step lowered16, state_fresh, Certificate.lowerFunctions_step lowered17, state_fresh, Certificate.lowerFunctions]
  simp only [Lower.FragmentV1Alloc.lexerSymbolic, state_append, bind, Except.bind, pure, Except.pure]
  rfl

theorem gather (items : List Encode.Item) (pc : Nat) (labels : Certificate.Labels) :
    Certificate.gatherLabels (items.map item) pc labels = Lower.FragmentV1Alloc.gatherLabels items pc labels := by
  induction items generalizing pc labels with
  | nil => rfl
  | cons head tail ih =>
    cases head <;> simp only [List.map_cons,item,Certificate.gatherLabels,Lower.FragmentV1Alloc.gatherLabels]
    all_goals split <;> simp_all [bind,Except.bind]

theorem resolve_item (code all : Certificate.Labels) (pc : Nat) (i : Encode.Item) :
    Certificate.resolveItem code all pc (item i) = Lower.FragmentV1Alloc.resolveItem code all pc i := by
  cases i <;> rfl

theorem resolve_items (code all : Certificate.Labels) (items : List Encode.Item) (pc : Nat) :
    Certificate.resolveItems code all (items.map item) pc = Lower.FragmentV1Alloc.resolveItems code all items pc := by
  induction items generalizing pc with
  | nil => rfl
  | cons head tail ih =>
    simp only [List.map_cons,Certificate.resolveItems,Lower.FragmentV1Alloc.resolveItems,resolve_item]
    cases h : Lower.FragmentV1Alloc.resolveItem code all pc head with
    | error e => simp [h,bind,Except.bind]
    | ok instruction =>
      cases instruction <;> simp [h,ih,bind,Except.bind,pure,Except.pure]

theorem resolve_node (labels : Certificate.Labels) (n : Lower.FragmentV1Alloc.SymbolicNode) :
    Certificate.resolveNode labels (node n) = Lower.FragmentV1Alloc.resolveNode labels n := rfl

theorem resolve_nodes (labels : Certificate.Labels) (nodes : List Lower.FragmentV1Alloc.SymbolicNode) :
    (nodes.map node).mapM (Certificate.resolveNode labels) = nodes.mapM (Lower.FragmentV1Alloc.resolveNode labels) := by
  induction nodes with
  | nil => rfl
  | cons head tail ih => simp only [List.map_cons,List.mapM_cons,resolve_node,ih]

theorem resolve_call (labels : Certificate.Labels) (c : Lower.FragmentV1Alloc.SymbolicCall) :
    Certificate.resolveCall labels (call c) = Lower.FragmentV1Alloc.resolveCall labels c := rfl

theorem resolve_calls (labels : Certificate.Labels) (calls : List Lower.FragmentV1Alloc.SymbolicCall) :
    (calls.map call).mapM (Certificate.resolveCall labels) = calls.mapM (Lower.FragmentV1Alloc.resolveCall labels) := by
  induction calls with
  | nil => rfl
  | cons head tail ih => simp only [List.map_cons,List.mapM_cons,resolve_call,ih]

theorem pools_agree (labels : Certificate.Labels) (pools : List FragmentV1Machine.PoolOffset) :
    Certificate.withPools labels pools = Lower.FragmentV1Alloc.withPools labels pools := rfl

def resolved : Certificate.Resolved :=
  ⟨Lower.FragmentV1Alloc.lexerResolvedData.instructions,Lower.FragmentV1Alloc.lexerResolvedData.nodes,Lower.FragmentV1Alloc.lexerResolvedData.calls⟩

theorem resolved_eq : Certificate.resolve Lower.FragmentV1Alloc.lexerPools.offsets (state Lower.FragmentV1Alloc.lexerSymbolic) = .ok resolved := by
  apply Certificate.resolve_of_parts Lower.FragmentV1Alloc.lexerPools.offsets (state Lower.FragmentV1Alloc.lexerSymbolic)
    Lower.FragmentV1Alloc.lexerLabels17 Lower.FragmentV1Alloc.lexerAllLabels.1 resolved
  · exact (gather Lower.FragmentV1Alloc.lexerSymbolic.items 0 {}).trans Lower.FragmentV1Alloc.lexer_labels
  · exact (pools_agree Lower.FragmentV1Alloc.lexerLabels17.1 Lower.FragmentV1Alloc.lexerPools.offsets).trans Lower.FragmentV1Alloc.lexer_allLabels
  · exact (resolve_items Lower.FragmentV1Alloc.lexerLabels17.1 Lower.FragmentV1Alloc.lexerAllLabels.1 Lower.FragmentV1Alloc.lexerSymbolic.items 0).trans
      Lower.FragmentV1Alloc.lexer_resolved_instructions
  · exact (resolve_nodes Lower.FragmentV1Alloc.lexerLabels17.1 Lower.FragmentV1Alloc.lexerSymbolic.nodes).trans Lower.FragmentV1Alloc.lexer_resolved_nodes
  · exact (resolve_calls Lower.FragmentV1Alloc.lexerLabels17.1 Lower.FragmentV1Alloc.lexerSymbolic.calls).trans Lower.FragmentV1Alloc.lexer_resolved_calls

theorem pool_offsets : Lower.FragmentV1Alloc.lexerImage.poolOffsets = Lower.FragmentV1Alloc.lexerPools.offsets := by snapshot_rfl

theorem lexer_certificate : Certificate.LoweringCertificate lexerS3 Lower.FragmentV1Alloc.lexerAllocation Lower.FragmentV1Alloc.lexerImage := by
  apply Certificate.of_resolved lexerS3 Lower.FragmentV1Alloc.lexerAllocation Lower.FragmentV1Alloc.lexerImage (state Lower.FragmentV1Alloc.lexerSymbolic) resolved
  · rw [Lower.FragmentV1Alloc.lexerImage_allocation]
    exact ⟨rfl,rfl⟩
  · rfl
  · exact Lower.FragmentV1Alloc.lexer_entryShape
  · exact Lower.FragmentV1Alloc.lexer_no_lanes
  · exact Certificate.lexer_loop_preparations_supported
  · exact lowered
  · rw [pool_offsets]
    exact resolved_eq
  · exact congrArg Lower.FragmentV1Alloc.Resolved.instructions Lower.FragmentV1Alloc.lexerResolved_eq
  · exact congrArg Lower.FragmentV1Alloc.Resolved.nodes Lower.FragmentV1Alloc.lexerResolved_eq
  · exact congrArg Lower.FragmentV1Alloc.Resolved.calls Lower.FragmentV1Alloc.lexerResolved_eq

#print axioms lowered
#print axioms resolved_eq
#print axioms lexer_certificate
end ConcreteCertificate
