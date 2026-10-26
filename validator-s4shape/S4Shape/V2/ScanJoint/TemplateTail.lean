import S4Shape.V2.ScanJoint.TemplateInvocation
import S4Shape.V2.ScanJoint.ControlSelect

-- @ref LLP 0002.003#118-s4-the-route — execute the template Option tail and common emit after the named callee invocation.
namespace S4Shape.V2.ScanJoint.Quoted.Template
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
open ScanSplit.Quoted (testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false

theorem coordinates_kept (known : Inputs f (Color.coordinates begin next finish base))
    (_frame : t.frame = f.frame) (reads : ∀ name ∈ keep, t.frame.read t.state name = f.frame.read f.state name) :
    Inputs t (Color.coordinates begin next finish base) := by
  intro nv member
  rw [reads nv.1 (by
    simp only [Color.coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl | rfl | rfl <;> simp [keep,ScanSplit.Quoted.routeKeep,Scan.scanKeep,Scan.scanReadonly])]
  exact known nv member

theorem coordinates_read_cursor (known : Inputs f (Color.coordinates begin old finish base))
    (frame : t.frame = f.frame) (read : ReadEffect Color.keep f.frame f.state t.state)
    (cursor : t.frame.read t.state "i@1393" = .ok (u64 next)) :
    Inputs t (Color.coordinates begin next finish base) := by
  have kept (name : Name) (member : name ∈ Color.keep) : f.frame.read t.state name = f.frame.read f.state name :=
    read.1.2.2.2.2.2 name member
  intro nv member
  simp only [Color.coordinates,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with rfl | rfl | rfl | rfl
  · exact cursor
  all_goals
    rw [frame,kept _ (by simp [Color.keep,ScanSplit.Quoted.quoteKeep,Scan.scanReadonly])]
    exact known _ (by simp [Color.coordinates])

theorem after_call (emit : EmitRefines) (emits : EmitCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (q : Point o b r .template (arm false .template) (arm true .template)) (tp : CallPoint q)
    (data : ReturnedData tp f v) : Decimal.TailResult o b f v := by
  have protects (name : Name) (member : name ∈ Scan.scanKeep) : name ∈ keep := List.mem_append_left _ member
  obtain ⟨cf,cv,copied,copySync,agreeCF,agreeCV,todoCF,todoCV,keptCF,keptCV⟩ := scalar_pair data.sync protects
    (Simple.agrees_of_inputs data.frozenResult) (Simple.agrees_of_inputs data.variantResult) data.frozenTodo data.variantTodo
    (copies_certificate false _ _ _ _) (copies_certificate true _ _ _ _)
  have knownCF := coordinates_kept data.frozenKnown copied.frozen.frame keptCF
  have knownCV := coordinates_kept data.variantKnown copied.variant.frame keptCV
  let tailF := Identifier.commitRest false o b
  let tailV := Identifier.commitRest true o b
  let f0 := {cf with todo := .stmt (.seq (.seq (postBefore false) (refusal false)) (receivers false)) :: .stmt (success false) :: tailF}
  let v0 := {cv with todo := .stmt (.seq (.seq (postBefore true) (refusal true)) (receivers true)) :: .stmt (success true) :: tailV}
  have p0 : PairedPath o cf cv f0 v0 := seq_pair o cf cv
    (todoCF.trans (congrArg (fun s => Task.stmt s :: tailF) (post_shape false)))
    (todoCV.trans (congrArg (fun s => Task.stmt s :: tailV) (post_shape true)))
  let f1 := {cf with todo := .stmt (.seq (postBefore false) (refusal false)) :: .stmt (receivers false) :: .stmt (success false) :: tailF}
  let v1 := {cv with todo := .stmt (.seq (postBefore true) (refusal true)) :: .stmt (receivers true) :: .stmt (success true) :: tailV}
  have p1 : PairedPath o f0 v0 f1 v1 := seq_pair o f0 v0 rfl rfl
  let restF := .stmt (receivers false) :: .stmt (success false) :: tailF
  let restV := .stmt (receivers true) :: .stmt (success true) :: tailV
  let f2 := {cf with todo := .stmt (postBefore false) :: .stmt (refusal false) :: restF}
  let v2 := {cv with todo := .stmt (postBefore true) :: .stmt (refusal true) :: restV}
  have p2 : PairedPath o f1 v1 f2 v2 := seq_pair o f1 v1 rfl rfl
  obtain ⟨bf,bv,beforePath,beforeSync,agreeBF,agreeBV,todoBF,todoBV,keptBF,keptBV⟩ := scalar_pair
    (copySync.with_todo f2.todo v2.todo) protects agreeCF agreeCV rfl rfl
    (post_before_certificate false _ _ _ _) (post_before_certificate true _ _ _ _)
  have knownBF := coordinates_kept knownCF beforePath.frozen.frame keptBF
  have knownBV := coordinates_kept knownCV beforePath.variant.frame keptBV
  have prefix_ := copied.trans (p0.trans (p1.trans (p2.trans beforePath)))
  have testsF := test_certificate false data.tag data.payload b.cursor o.finish
  have testsV := test_certificate true data.tag data.payload b.cursor o.finish
  obtain ⟨sf,pf,liveF,frameF,localF,agreeF,todoF⟩ := control_select_path (p := lexerS3) (a := o.af)
    beforeSync.frozenLive agreeBF (todoBF.trans (congrArg (fun s => Task.stmt s :: restF) (refusal_shape false))) testsF.1 testsF.2
  obtain ⟨sv,pv,liveV,frameV,localV,agreeV,todoV⟩ := control_select_path (p := shapeProgram) (a := o.av)
    beforeSync.variantLive agreeBV (todoBV.trans (congrArg (fun s => Task.stmt s :: restV) (refusal_shape true))) testsV.1 testsV.2
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ keep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := effect_of_local beforeSync.frozenLive frameF pf.callers (localF.restrict names)
  have effectV := effect_of_local beforeSync.variantLive frameV pv.callers
    (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have selected := paired_read pf pv effectF effectV
  cases outcome : data.tag
  · exact Or.inl ⟨sf,sv,prefix_.trans selected,finish_after_read_effects beforeSync .templateFailure effectF effectV
      (by rw [ScanValues.frozen_return_site]; simpa only [outcome,Bool.not_false,Bool.true_eq,ite_true,ScanValues.ReturnSite.code] using todoF)
      (by rw [ScanValues.literal_return_site]; simpa only [outcome,Bool.not_false,Bool.true_eq,ite_true,ScanValues.ReturnSite.code] using todoV)⟩
  · let rf := {sf with todo := restF}
    let rv := {sv with todo := restV}
    have skip : PairedPath o sf sv rf rv := todo_pair o sf sv
      (by simp [step,perform,todoF,outcome,performStmt,Pure.pure,Except.pure])
      (by simp [step,perform,todoV,outcome,performStmt,Pure.pure,Except.pure])
    obtain ⟨mf,mfPath,liveMF,frameMF,localMF,agreeMF,todoMF⟩ := control_path (p := lexerS3) (a := o.af)
      (Split.live_todo liveF restF) (by simpa only [outcome] using agreeF) rfl (receivers_certificate false true _ _ _)
    obtain ⟨mv,mvPath,liveMV,frameMV,localMV,agreeMV,todoMV⟩ := control_path (p := shapeProgram) (a := o.av)
      (Split.live_todo liveV restV) (by simpa only [outcome] using agreeV) rfl (receivers_certificate true true _ _ _)
    obtain ⟨outF,runF,cursorF,kindF⟩ := success_certificate false data.payload b.cursor o.finish
    obtain ⟨outV,runV,cursorV,kindV⟩ := success_certificate true data.payload b.cursor o.finish
    obtain ⟨t,pt,_,frameT,localT,agreeT,todoT⟩ := control_path (p := lexerS3) (a := o.af) liveMF agreeMF todoMF runF
    obtain ⟨u,pu,_,frameU,localU,agreeU,todoU⟩ := control_path (p := shapeProgram) (a := o.av) liveMV agreeMV todoMV runV
    have keepSmall (name : Name) (member : name ∈ Color.keep) : name ∈ keep := by
      simp only [Color.keep,ScanSplit.Quoted.quoteKeep,List.mem_append] at member
      rcases member with member | member
      · exact List.mem_append_left _ (List.mem_append_left _ member)
      · exact List.mem_append_right _ member
    have readF : ReadEffect Color.keep bf.frame bf.state t.state :=
      (ReadEffect.localUpdate (localF.restrict keepSmall)).trans
        ((ReadEffect.localUpdate (by simpa only [frameF] using localMF.restrict keepSmall)).trans
          (ReadEffect.localUpdate (by simpa only [frameMF,frameF] using localT)))
    have readV : ReadEffect Color.keep bv.frame bv.state u.state :=
      (ReadEffect.localUpdate (localV.restrict keepSmall)).trans
        ((ReadEffect.localUpdate (by simpa only [frameV] using localMV.restrict keepSmall)).trans
          (ReadEffect.localUpdate (by simpa only [frameMV,frameV] using localU)))
    have pathF := pf.trans (skip.frozen.trans (mfPath.trans pt))
    have pathV := pv.trans (skip.variant.trans (mvPath.trans pu))
    have effF := effect_of_read beforeSync.frozenLive pathF.frame pathF.callers
      (ScanSplit.Quoted.read_restrict readF (fun name member => List.mem_append_left _ (Scan.scan_readonly ▸ member)))
    have effV := effect_of_read beforeSync.variantLive pathV.frame pathV.callers
      (ScanSplit.Quoted.read_restrict readV (by intro name member; rw [ScanProgress.params_eq] at member; exact List.mem_append_left _ (Scan.scan_readonly ▸ member)))
    have bounds := data.positive outcome
    have inv := ScanSplit.Quoted.invariant_of_read_cursor beforeSync.frozenInv pathF.frame readF
      (fun _ h => List.mem_append_left _ h) (Nat.le_of_lt bounds.1) bounds.2 (agreeT _ _ cursorF)
    obtain ⟨candidate,atF,atV⟩ := candidate_of_effect o b r beforeSync effF effV inv
      (ScanJoint.extras_of_coordinates (coordinates_read_cursor knownBF pathF.frame readF (agreeT _ _ cursorF)) (agreeT _ _ kindF))
      (ScanJoint.extras_of_coordinates (coordinates_read_cursor knownBV pathV.frame readV (agreeU _ _ cursorV)) (agreeU _ _ kindV))
      bounds.1 bounds.2 (by decide) todoT todoU
    obtain ⟨h,committed,larger⟩ := commit_pair emit emits o b r candidate
    rw [atF,atV] at committed
    exact Or.inr ⟨h,prefix_.trans ((paired_read pathF pathV effF effV).trans committed),larger⟩

theorem call_tail_of_invocation (emit : EmitRefines) (emits : EmitCalls) (calls : Invocation) : CallTailReplay := by
  intro o b r q tp
  obtain ⟨f,v,path,⟨data⟩⟩ := calls o b r q tp
  rcases after_call emit emits o b r q tp data with ⟨t,u,suffix_,finish⟩ | ⟨h,suffix_,larger⟩
  · exact Or.inl ⟨t,u,path.trans suffix_,finish⟩
  · exact Or.inr ⟨h,path.trans suffix_,larger⟩

#print axioms after_call
#print axioms call_tail_of_invocation
end S4Shape.V2.ScanJoint.Quoted.Template
