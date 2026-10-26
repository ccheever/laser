import S4Shape.V2.ScanJoint.PunctTail
import S4Shape.V2.ScanJoint.PunctResultCode
import S4Shape.V2.ScanJoint.Failure

-- @ref LLP 0002.003#118-s4-the-route — isolate punctuation's actual helper invocation; all later scalar, failure and emit paths use the joint relation.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

structure PunctReturned (cp : PunctCallPoint o b r p q) where
  frozen : Config
  variant : Config
  path : PairedPath o cp.frozen cp.variant frozen variant
  sync : Sync o frozen variant b.current b.cursor
  frozenReads : Inputs frozen (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  variantReads : Inputs variant (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
    b.cursor o.finish (b.cursor-b.current.base+1))
  frozenResult : Inputs frozen [("$callResult377",u32 cp.code)]
  variantResult : Inputs variant [("$callResult377",u32 cp.code)]
  bound : cp.code ≤ 41
  two : 0 < cp.code → cp.code ≤ 22 → cp.right ≠ 0
  frozenTodo : frozen.todo = punctCallRest false o b
  variantTodo : variant.todo = punctCallRest true o b

/-- Residual, not a closed or permitted callee assumption: execute precisely
the two pending punct calls and restore their caller checkpoint. -/
def PunctInvocation : Prop :=
  ∀ (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (q : PunctPoint o b r p) (cp : PunctCallPoint o b r p q), Nonempty (PunctReturned cp)

theorem punct_body_of_invocation (emit : EmitRefines) (emits : EmitCalls) (calls : PunctInvocation) : PunctBody := by
  intro o b r p q
  obtain ⟨cp⟩ := punct_read o b r p q
  obtain ⟨returned⟩ := calls o b r p q cp
  have protects : ∀ name ∈ Scan.scanKeep, name ∈ routeKeep := fun _ h => List.mem_append_left _ h
  obtain ⟨outF,execF,readF⟩ := punct_result_certificate false cp.code
  obtain ⟨outV,execV,readV⟩ := punct_result_certificate true cp.code
  obtain ⟨f1,v1,p1,s1,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := scalar_pair returned.sync protects
    (Simple.agrees_of_inputs returned.frozenResult) (Simple.agrees_of_inputs returned.variantResult)
    returned.frozenTodo returned.variantTodo execF execV
  have carryF := carry_preserved returned.frozenReads keepF
  have carryV := carry_preserved returned.variantReads keepV
  have resultF : Inputs f1 [("$assignmentRhs378",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeF _ _ readF
  have resultV : Inputs v1 [("$callResult377",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeV _ _ readV
  let restF := .stmt (punctLast false) :: commitRest false o b
  let restV := .stmt (punctLast true) :: commitRest true o b
  let f2 := {f1 with todo := .stmt (punctKind false) :: .stmt (punctCheck false) :: restF}
  let v2 := {v1 with todo := .stmt (punctKind true) :: .stmt (punctCheck true) :: restV}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 todoF todoV
  obtain ⟨outF,execF,readF⟩ := punct_kind_certificate false cp.code
  obtain ⟨outV,execV,readV⟩ := punct_kind_certificate true cp.code
  obtain ⟨f3,v3,p3,s3,agreeF,agreeV,todoF,todoV,keepF,keepV⟩ := scalar_pair
    (s1.with_todo f2.todo v2.todo) protects
    (Simple.agrees_of_inputs resultF) (Simple.agrees_of_inputs resultV) rfl rfl execF execV
  have carryF := carry_preserved carryF keepF
  have carryV := carry_preserved carryV keepV
  have kindF : Inputs f3 [("kind@1773",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeF _ _ readF
  have kindV : Inputs v3 [("kind@1773",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact agreeV _ _ readV
  obtain ⟨outF,execF,testF⟩ := punct_check_certificate false cp.code returned.bound
  obtain ⟨outV,execV,testV⟩ := punct_check_certificate true cp.code returned.bound
  have avoids (variant : Bool) : ScanSplit.IdentPunct.Avoids ["kind@1773"] (punctCheckPrep variant) := by
    cases variant
    · change ScanSplit.IdentPunct.Avoids ["kind@1773"] ScanSplit.IdentPunct.punctCheckPrep
      simp [ScanSplit.IdentPunct.punctCheckPrep_shape,ScanSplit.IdentPunct.Avoids]
    · change ScanSplit.IdentPunct.Avoids ["kind@1773"] (.seq .skip .skip)
      trivial
  have runF := (ScanSplit.IdentPunct.exec_protect ["kind@1773"] routeKeep LaserFragment.fn_934.locals noLengths
    (punctCheckPrep false) (avoids false) _).trans execF
  have runV := (ScanSplit.IdentPunct.exec_protect ["kind@1773"] routeKeep shapeScan.locals noLengths
    (punctCheckPrep true) (avoids true) _).trans execV
  obtain ⟨f,v,p4,s4,_,_,todoF,todoV,keepF,keepV⟩ := select_pair s3
    (fun name member => List.mem_append_left _ (protects name member))
    (Simple.agrees_of_inputs kindF) (Simple.agrees_of_inputs kindV)
    (by rw [punct_check_shape] at todoF; exact todoF)
    (by rw [punct_check_shape] at todoV; exact todoV) runF runV testF testV
  have carryF := carry_preserved carryF (fun name member => keepF name (List.mem_append_left _ member))
  have carryV := carry_preserved carryV (fun name member => keepV name (List.mem_append_left _ member))
  have kindF' : Inputs f [("kind@1773",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (keepF "kind@1773" (by simp)).trans (kindF ("kind@1773",u32 cp.code) (by simp))
  have kindV' : Inputs v [("kind@1773",u32 cp.code)] := by
    intro nv member; rcases List.mem_singleton.mp member with rfl
    exact (keepV "kind@1773" (by simp)).trans (kindV ("kind@1773",u32 cp.code) (by simp))
  have prefix_ := cp.path.trans (returned.path.trans (p1.trans (p2.trans (p3.trans p4))))
  by_cases zero : cp.code = 0
  · exact Or.inl ⟨f,v,prefix_,finish_at_site s4 .punctuationFailure
      (by change f.todo = .stmt (punctRefuse false) :: restF; simpa only [zero,decide_true,ite_true] using todoF)
      (by change v.todo = .stmt (punctRefuse true) :: restV; simpa only [zero,decide_true,ite_true] using todoV)⟩
  · obtain ⟨h,tail,larger⟩ := punct_tail emit emits o b r p q cp s4 carryF carryV kindF' kindV'
      zero returned.bound returned.two
      (by change f.todo = .stmt (punctOk false) :: restF; simpa only [zero,decide_false,Bool.false_eq_true,ite_false] using todoF)
      (by change v.todo = .stmt (punctOk true) :: restV; simpa only [zero,decide_false,Bool.false_eq_true,ite_false] using todoV)
    exact Or.inr ⟨h,prefix_.trans tail,larger⟩

#print axioms punct_body_of_invocation
end S4Shape.V2.ScanJoint.Identifier
