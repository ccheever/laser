import SInline.ScanVendorRouting
import SInline.ScanIdentAssign
import SInline.ScanTasks
import S4Shape.V2.ScanJoint.IdentVendor

-- @ref LLP 0002.003#118-s4-the-route — vendor-recognized identifiers bypass the cloned ident loop and reach the already checked common assignment and candidate.
namespace SInline.ScanVendorPositive
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open S4Shape.V2 ScanProgress ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
theorem candidate (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (p : ScanVendorRouting.Point o entry b)
    (selected : ScanSplit.IdentPunct.identifierFlag
      (b.logical.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.logical.cursor)) p.value b.logical.cursor = true)
    (advance : b.logical.cursor < p.value) : ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o p.frozen p.actual c.logical.frozen c.actual := by
  let f1 := {p.frozen with todo := .stmt (identPair false) :: .stmt (identAssign false) :: commitRest false o b.logical}
  let v1 := {p.actual with todo := .stmt (ScanCode.rewrite (identPair true)) :: .stmt (ScanCode.rewrite (identAssign true)) :: ScanNondash.commitRest o entry b}
  have first : ScanRelation.PairedPath o p.frozen p.actual f1 v1 := ScanTasks.seq_pair o p.frozen p.actual
    (by change p.frozen.todo = .stmt (identifierArm false) :: _; simpa only [selected,ite_true] using p.frozenTodo)
    (by change p.actual.todo = .stmt (ScanCode.rewrite (identifierArm true)) :: _; simpa only [selected,ite_true] using p.actualTodo)
  have inputF : Inputs f1 [("vendor@1684",u64 p.value),("i@1393",u64 b.logical.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.frozenVendor _ (by simp)
    · exact frozen_state_inputs p.sync nv (List.mem_append_right _ member)
  have inputV : Inputs v1 [("vendor@1684",u64 p.value),("i@1393",u64 b.logical.cursor)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact p.actualVendor _ (by simp)
    · exact ProjectionObservations.reads _ _ _ _ p.live.distinct _ _ (p.sync.cursorRead nv member)
  have boundV : p.value < 2^64 := by
    have := p.sync.finish_bound
    have : o.af.n ≤ 16777214 := p.sync.frozenInv.1.1.1.1
    have := p.upper
    omega
  have boundC : b.logical.cursor < 2^64 := Nat.lt_trans advance boundV
  obtain ⟨outF,execF,readsF⟩ := ident_vendor_certificate false p.value b.logical.cursor boundV boundC advance
  obtain ⟨outV,execV,readsV⟩ := ident_vendor_certificate true p.value b.logical.cursor boundV boundC advance
  obtain ⟨f,v,paired,sync,live,effect,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := ScanScalar.pair o entry f1 v1 originFrame entryLive (Split.live_todo p.live _)
    (p.sync.with_todo f1.todo v1.todo) p.effect (fun _ h => List.mem_append_left _ h)
    (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV) rfl rfl execF execV
  have carryF := carry_preserved p.frozenReads keepF
  have carryV := carry_preserved p.actualReads keepV
  have resultF : Inputs f [("$assignmentRhs72",u64 p.value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeF _ _ readsF
  have resultV : Inputs v [("$ifResult66",u64 p.value)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeV _ _ readsV
  obtain ⟨candidate,assigned⟩ := ScanIdentAssign.assign o entry b r f v sync live effect carryF carryV resultF resultV
    advance p.upper todoF todoV
  exact ⟨candidate,first.trans (paired.trans assigned)⟩

#print axioms candidate
end SInline.ScanVendorPositive
