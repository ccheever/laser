import S4Shape.V2.ScanJoint.IdentCandidate
import S4Shape.V2.ScanJoint.Identifier

-- @ref LLP 0002.003#118-s4-the-route — close the vendor-recognized identifier arm through assignment, emit and the shared loop back edge.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem vendor_positive (emit : EmitRefines) (calls : EmitCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (selected : ScanSplit.IdentPunct.identifierFlag
      (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)) p.vendor b.cursor = true)
    (advance : b.cursor < p.vendor) : TailResult o b r p := by
  let f1 := {p.frozen with todo := .stmt (identPair false) :: .stmt (identAssign false) :: commitRest false o b}
  let v1 := {p.variant with todo := .stmt (identPair true) :: .stmt (identAssign true) :: commitRest true o b}
  have first : PairedPath o p.frozen p.variant f1 v1 := seq_pair o p.frozen p.variant
    (by change p.frozen.todo = .stmt (identifierArm false) :: _; simpa only [selected,ite_true] using p.frozenTodo)
    (by change p.variant.todo = .stmt (identifierArm true) :: _; simpa only [selected,ite_true] using p.variantTodo)
  have inputF : Inputs f1 [("vendor@1684",u64 p.vendor),("i@1393",u64 b.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.frozenVendor _ (by simp)
    · exact frozen_state_inputs p.sync nv (List.mem_append_right _ member)
  have inputV : Inputs v1 [("vendor@1684",u64 p.vendor),("i@1393",u64 b.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.variantVendor _ (by simp)
    · exact p.sync.cursorRead nv member
  have boundV : p.vendor < 2^64 := by
    have := p.sync.finish_bound
    have : o.af.n ≤ 16777214 := p.sync.frozenInv.1.1.1.1
    have := p.upper
    omega
  have boundC : b.cursor < 2^64 := Nat.lt_trans advance boundV
  obtain ⟨outF,execF,readsF⟩ := ident_vendor_certificate false p.vendor b.cursor boundV boundC advance
  obtain ⟨outV,execV,readsV⟩ := ident_vendor_certificate true p.vendor b.cursor boundV boundC advance
  obtain ⟨f,v,paired,sync,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := scalar_pair
    (p.sync.with_todo f1.todo v1.todo) (fun _ h => List.mem_append_left _ h)
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl execF execV
  have carryF := carry_preserved p.frozenReads keepF
  have carryV := carry_preserved p.variantReads keepV
  have resultF : Inputs f [("$assignmentRhs72",u64 p.vendor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeF _ _ readsF
  have resultV : Inputs v [("$ifResult66",u64 p.vendor)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeV _ _ readsV
  obtain ⟨candidate,assigned⟩ := assigned_candidate o b r sync carryF carryV resultF resultV
    advance p.upper todoF todoV
  obtain ⟨h,committed,larger⟩ := commit_pair emit calls o b r candidate
  exact Or.inr ⟨h,first.trans (paired.trans (assigned.trans committed)),larger⟩

#print axioms vendor_positive
end S4Shape.V2.ScanJoint.Identifier
