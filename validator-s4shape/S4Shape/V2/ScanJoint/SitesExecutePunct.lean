import S4Shape.V2.ScanJoint.SitesExecuteIdent
import S4Shape.V2.ScanJoint.PunctTail
import S4Shape.V2.ScanJoint.Punct

-- @ref LLP 0002.003#118-s4-the-route — reuse the existing finite route assembly with closed actual invocations instead of total caller maps.
namespace S4Shape.V2.ScanJoint.Identifier

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false


theorem punct_tail_of_execution (emit : EmitRefines) (calls : Sites.EmitExecution)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b) (p : RoutedPoint o b r)
    (q : PunctPoint o b r p) (cp : PunctCallPoint o b r p q)
    (sync : Sync o f v b.current b.cursor)
    (carryF : Inputs f (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)))
    (carryV : Inputs v (carry (b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor))
      b.cursor o.finish (b.cursor-b.current.base+1)))
    (kindF : Inputs f [("kind@1773",u32 cp.code)]) (kindV : Inputs v [("kind@1773",u32 cp.code)])
    (nonzero : cp.code ≠ 0) (kb : cp.code ≤ 41)
    (two : 0 < cp.code → cp.code ≤ 22 → cp.right ≠ 0)
    (todoF : f.todo = .stmt .skip :: .stmt (punctLast false) :: commitRest false o b)
    (todoV : v.todo = .stmt .skip :: .stmt (punctLast true) :: commitRest true o b) :
    ∃ h : Header o, PairedPath o f v h.frozen h.variant ∧ b.cursor < h.cursor := by
  let f1 := {f with todo := .stmt (punctLast false) :: commitRest false o b}
  let v1 := {v with todo := .stmt (punctLast true) :: commitRest true o b}
  have first : PairedPath o f v f1 v1 := todo_pair o f v
    (by
      have step := step_skip lexerS3 {f with todo := .stmt (punctLast false) :: commitRest false o b}
      rwa [Split.restore_todo todoF] at step)
    (by
      have step := step_skip shapeProgram {v with todo := .stmt (punctLast true) :: commitRest true o b}
      rwa [Split.restore_todo todoV] at step)
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have inputF : Inputs f1 (punctTailInput byte b.cursor cp.code b.current.depth) := by
    intro nv member
    simp only [punctTailInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact carryF _ (by simp [carry,byte])
    · exact frozen_state_inputs sync _ (by simp)
    · exact kindF _ (by simp)
    · exact frozen_state_inputs sync _ (by simp [LexState.values])
  have inputV : Inputs v1 (punctTailInput byte b.cursor cp.code b.current.depth) := by
    intro nv member
    simp only [punctTailInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl
    · exact carryV _ (by simp [carry,byte])
    · exact sync.cursorRead _ (by simp)
    · exact kindV _ (by simp)
    · exact variant_state_inputs sync _ (by simp [LexState.values])
  have cb : b.cursor ≤ 16777214 := by
    have := b.inside; have := sync.finish_bound; have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  have db : b.current.depth+1 ≤ 16777214 := by
    have charge := sync.frozenInv.2.2.2.2.2.2.2.2.2.2.2.1
    have initial : o.initial.depth ≤ o.start := o.ready.2.2.2.2.2.2.2.2.1
    have ordered := sync.frozenInv.2.2.2.2.1
    have inside := b.inside
    have upper := sync.finish_bound
    have : o.af.n ≤ 16777214 := sync.frozenInv.1.1.1.1
    omega
  obtain ⟨outF,execF,readsF⟩ := punct_tail_certificate false byte b.cursor cp.code b.current.depth cb kb db
  obtain ⟨outV,execV,readsV⟩ := punct_tail_certificate true byte b.cursor cp.code b.current.depth cb kb db
  obtain ⟨t,pathF,_,frameF,localF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) (Split.live_todo sync.frozenLive f1.todo) (Simple.agrees_of_inputs inputF) rfl execF
  obtain ⟨u,pathV,_,frameV,localV,agreeV,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) (Split.live_todo sync.variantLive v1.todo) (Simple.agrees_of_inputs inputV) rfl execV
  obtain ⟨advance,bound,_⟩ := Scan.punctuation_cursor_progress o.af b.frozen.state.mem b.cursor o.finish byte cp.right
    b.inside sync.finish_bound (sync.frozenInv.1.1.1.1) cp.look nonzero two
  obtain ⟨candidate,paired⟩ := candidate_of_local o b r (sync.with_todo f1.todo v1.todo) carryF carryV pathF pathV
    (localF.restrict (fun _ h => List.mem_append_left _ h))
    (localV.restrict (fun _ h => List.mem_append_left _ h))
    (inputs_of_agrees agreeF readsF) (inputs_of_agrees agreeV readsV)
    advance bound kb (ScanSplit.IdentPunct.depth_bounds byte b.current.depth).2 todoT todoU
  obtain ⟨h,committed,larger⟩ := commit_pair_of_execution emit calls o b r candidate
  exact ⟨h,first.trans (paired.trans committed),larger⟩



end S4Shape.V2.ScanJoint.Identifier

namespace S4Shape.V2.ScanJoint.Identifier

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false


theorem punct_body_of_invocation_of_execution (emit : EmitRefines) (emits : Sites.EmitExecution) (calls : PunctInvocation) : PunctBody := by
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
  · obtain ⟨h,tail,larger⟩ := punct_tail_of_execution emit emits o b r p q cp s4 carryF carryV kindF' kindV'
      zero returned.bound returned.two
      (by change f.todo = .stmt (punctOk false) :: restF; simpa only [zero,decide_false,Bool.false_eq_true,ite_false] using todoF)
      (by change v.todo = .stmt (punctOk true) :: restV; simpa only [zero,decide_false,Bool.false_eq_true,ite_false] using todoV)
    exact Or.inr ⟨h,prefix_.trans tail,larger⟩



end S4Shape.V2.ScanJoint.Identifier
