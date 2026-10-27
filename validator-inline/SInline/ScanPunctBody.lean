import SInline.ScanPunctTail
import SInline.ScanFinished
import S4Shape.V2.ScanJoint.PunctResultCode

-- @ref LLP 0002.003#118-s4-the-route — compose punctuation result assignment, local refusal, cursor/depth updates and the actual cloned call under one scanner relation.
namespace SInline.ScanPunctBody
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint.Identifier
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem execute (o : S4Shape.V2.ScanProgress.Origin) (entry : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (p : ScanNondash.Point o entry b) (q : ScanPunctEntry.Point o entry b p) :
    (∃ f v, ScanRelation.PairedPath o q.frozen q.actual f v ∧ ScanFinished.Finished o entry f v) ∨
    ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o q.frozen q.actual c.logical.frozen c.actual := by
  obtain ⟨cp⟩ := ScanPunctRead.read o entry originFrame entryLive b p q
  obtain ⟨returned⟩ := ScanPunctInvoke.invoke o entry originFrame entryLive b p q cp
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  obtain ⟨outF,execF,readF⟩ := punct_result_certificate false (ScanPunctInvoke.code cp)
  obtain ⟨outV,execV,readV⟩ := punct_result_certificate true (ScanPunctInvoke.code cp)
  obtain ⟨f1,v1,p1,s1,l1,e1,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := ScanControl.pair o entry returned.frozen returned.actual originFrame entryLive returned.live returned.sync returned.effect protects
    (Simple.agrees_of_inputs returned.frozenResult) (Simple.agrees_of_inputs returned.actualResult)
    returned.frozenTodo returned.actualTodo (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV)
  have carryF := carry_preserved returned.frozenReads keepF
  have carryV := carry_preserved returned.actualReads keepV
  have resultF : Inputs f1 [("$assignmentRhs378",u32 (ScanPunctInvoke.code cp))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeF _ _ readF
  have resultV : Inputs v1 [("$callResult377",u32 (ScanPunctInvoke.code cp))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeV _ _ readV
  let restF := .stmt (punctLast false) :: S4Shape.V2.ScanJoint.Identifier.commitRest false o b.logical
  let restV := .stmt (ScanCode.rewrite (punctLast true)) :: ScanNondash.commitRest o entry b
  let f2 := {f1 with todo := .stmt (punctKind false) :: .stmt (punctCheck false) :: restF}
  let v2 := {v1 with todo := .stmt (ScanCode.rewrite (punctKind true)) :: .stmt (ScanCode.rewrite (punctCheck true)) :: restV}
  have p2 : ScanRelation.PairedPath o f1 v1 f2 v2 := ScanTasks.seq_pair o f1 v1 todoF todoV
  obtain ⟨outF,execF,readF⟩ := punct_kind_certificate false (ScanPunctInvoke.code cp)
  obtain ⟨outV,execV,readV⟩ := punct_kind_certificate true (ScanPunctInvoke.code cp)
  obtain ⟨f3,v3,p3,s3,l3,e3,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := ScanControl.pair o entry f2 v2
    originFrame entryLive (Split.live_todo l1 _) (s1.with_todo f2.todo v2.todo) e1 protects
    (Simple.agrees_of_inputs resultF) (Simple.agrees_of_inputs resultV) rfl rfl (CorePureControl.execute _ _ _ _ _ _ execF) (CorePureControl.execute _ _ _ _ _ _ execV)
  have carryF := carry_preserved carryF keepF
  have carryV := carry_preserved carryV keepV
  have kindF : Inputs f3 [("kind@1773",u32 (ScanPunctInvoke.code cp))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeF _ _ readF
  have kindV : Inputs v3 [("kind@1773",u32 (ScanPunctInvoke.code cp))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeV _ _ readV
  obtain ⟨outF,execF,testF⟩ := punct_check_certificate false (ScanPunctInvoke.code cp) returned.bound
  obtain ⟨outV,execV,testV⟩ := punct_check_certificate true (ScanPunctInvoke.code cp) returned.bound
  have avoids (variant : Bool) : ScanSplit.IdentPunct.Avoids ["kind@1773"] (punctCheckPrep variant) := by
    cases variant
    · change ScanSplit.IdentPunct.Avoids ["kind@1773"] ScanSplit.IdentPunct.punctCheckPrep
      simp [ScanSplit.IdentPunct.punctCheckPrep_shape,ScanSplit.IdentPunct.Avoids]
    · change ScanSplit.IdentPunct.Avoids ["kind@1773"] (.seq .skip .skip)
      trivial
  have runF := (ScanSplit.IdentPunct.exec_protect ["kind@1773"] routeKeep LaserFragment.fn_934.locals noLengths
    (punctCheckPrep false) (avoids false) _).trans execF
  have runV := (ScanSplit.IdentPunct.exec_protect ["kind@1773"] routeKeep S4Shape.V2.shapeScan.locals noLengths
    (punctCheckPrep true) (avoids true) _).trans execV
  obtain ⟨f,v,p4,s4,l4,e4,_,_,todoF,todoV,keepF,keepV⟩ := ScanSelect.pair o entry f3 v3 originFrame entryLive l3 s3 e3
    (fun name member => List.mem_append_left _ (protects name member))
    (Simple.agrees_of_inputs kindF) (Simple.agrees_of_inputs kindV)
    (by rw [punct_check_shape] at todoF; exact todoF)
    (by rw [punct_check_shape] at todoV; exact todoV) (CorePureControl.execute _ _ _ _ _ _ runF) (CorePureControl.execute _ _ _ _ _ _ runV) testF testV
  have carryF := carry_preserved carryF (fun name member => keepF name (List.mem_append_left _ member))
  have carryV := carry_preserved carryV (fun name member => keepV name (List.mem_append_left _ member))
  have kindF' : Inputs f [("kind@1773",u32 (ScanPunctInvoke.code cp))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (keepF "kind@1773" (by simp)).trans (kindF ("kind@1773",u32 (ScanPunctInvoke.code cp)) (by simp))
  have kindV' : Inputs v [("kind@1773",u32 (ScanPunctInvoke.code cp))] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (keepV "kind@1773" (by simp)).trans (kindV ("kind@1773",u32 (ScanPunctInvoke.code cp)) (by simp))
  have prefix_ := cp.path.trans (returned.path.trans (p1.trans (p2.trans (p3.trans p4))))
  by_cases zero : ScanPunctInvoke.code cp = 0
  · have returnF : f.todo = .stmt (.ret [.lit (u32 S4Shape.V2.ScanValues.ReturnSite.punctuationFailure.code)]) :: restF := by
      change f.todo = .stmt (punctRefuse false) :: restF
      simpa only [zero,decide_true,ite_true] using todoF
    have returnV : v.todo = .stmt (.ret [.lit (u32 S4Shape.V2.ScanValues.ReturnSite.punctuationFailure.code)]) :: restV := by
      change v.todo = .stmt (ScanCode.rewrite (punctRefuse true)) :: restV
      simpa only [zero,decide_true,ite_true] using todoV
    exact Or.inl ⟨f,v,prefix_,ScanFinished.of_sync o entry f v s4 l4 e4
      ⟨S4Shape.V2.ScanValues.ReturnSite.punctuationFailure.code,restF,restV,returnF,returnV⟩⟩
  · obtain ⟨candidate,tail⟩ := ScanPunctTail.tail o entry b r p q cp l4 e4 s4 carryF carryV kindF' kindV'
      zero returned.bound returned.two
      (by change f.todo = .stmt (punctOk false) :: restF; simpa only [zero,decide_false,Bool.false_eq_true,ite_false] using todoF)
      (by change v.todo = .stmt (ScanCode.rewrite (punctOk true)) :: restV; simpa only [zero,decide_false,Bool.false_eq_true,ite_false] using todoV)
    exact Or.inr ⟨candidate,prefix_.trans tail⟩

#print axioms execute
end SInline.ScanPunctBody
