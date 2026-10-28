import SInline.ScanTemplateCall
import SInline.ScanPure
import SInline.ScanFinishEffect
import SInline.ScanCandidateEffect
import S4Shape.V2.ScanJoint.TemplateTail

-- @ref LLP 0002.003#118-s4-the-route — execute template's unchanged Option receiver tail, keeping its local refusal and successful cursor assignment in the actual inline frame.
namespace SInline.ScanTemplateTail
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2 ScanJoint ScanJoint.Quoted ScanJoint.Quoted.Template
open ScanSplit.Quoted (testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
 theorem rewrite_skip : ScanCode.rewrite .skip = .skip := rfl
 theorem rewrite_ret6 : ScanCode.rewrite (.ret [.lit (u32 6)]) = .ret [.lit (u32 6)] := rfl
theorem after_call (o : ScanProgress.Origin) (entry : Config) (originFrame : o.variant = Projection.config shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (q : ScanQuotedEntry.Point o entry b startF startV .template (arm false .template) (arm true .template)) (tp : ScanTemplateSetup.Point q)
    (data : ScanTemplateCall.Data tp f v) :
    (∃ t u, ScanRelation.PairedPath o f v t u ∧ ScanFinished.Finished o entry t u) ∨
      ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o f v c.logical.frozen c.actual := by
  have protects (name : Name) (member : name ∈ Scan.scanKeep) : name ∈ keep := List.mem_append_left _ member
  obtain ⟨cf,cv,copied,copySync,copyLive,copyEffect,agreeCF,agreeCV,todoCF,todoCV,keptCF,keptCV⟩ := ScanControl.pair (codeV := copies true) o entry f v originFrame entryLive data.live data.sync data.effect protects
    (Simple.agrees_of_inputs data.frozenResult) (Simple.agrees_of_inputs data.actualResult) data.frozenTodo data.actualTodo
    (CorePureControl.execute _ _ _ _ _ none (copies_certificate false _ _ _ _)) (CorePureControl.execute _ _ _ _ _ none (copies_certificate true _ _ _ _))
  have knownCF := coordinates_kept data.frozenKnown copied.frozen.frame keptCF
  have knownCV := coordinates_kept data.actualKnown copied.variant.frame keptCV
  let tailF := Identifier.commitRest false o b.logical
  let tailV := ScanNondash.commitRest o entry b
  let f0 := {cf with todo := .stmt (.seq (.seq (postBefore false) (refusal false)) (receivers false)) :: .stmt (success false) :: tailF}
  let v0 := {cv with todo := .stmt (.seq (.seq (postBefore true) (refusal true)) (receivers true)) :: .stmt (success true) :: tailV}
  have p0 : ScanRelation.PairedPath o cf cv f0 v0 := ScanTaskPair.seq o cf cv
    (todoCF.trans (congrArg (fun s => Task.stmt s :: tailF) (post_shape false)))
    (todoCV.trans (congrArg (fun s => Task.stmt s :: tailV) (post_shape true)))
  let f1 := {cf with todo := .stmt (.seq (postBefore false) (refusal false)) :: .stmt (receivers false) :: .stmt (success false) :: tailF}
  let v1 := {cv with todo := .stmt (.seq (postBefore true) (refusal true)) :: .stmt (receivers true) :: .stmt (success true) :: tailV}
  have p1 : ScanRelation.PairedPath o f0 v0 f1 v1 := ScanTaskPair.seq o f0 v0 rfl rfl
  let restF := .stmt (receivers false) :: .stmt (success false) :: tailF
  let restV := .stmt (receivers true) :: .stmt (success true) :: tailV
  let f2 := {cf with todo := .stmt (postBefore false) :: .stmt (refusal false) :: restF}
  let v2 := {cv with todo := .stmt (postBefore true) :: .stmt (refusal true) :: restV}
  have p2 : ScanRelation.PairedPath o f1 v1 f2 v2 := ScanTaskPair.seq o f1 v1 rfl rfl
  obtain ⟨bf,bv,beforePath,beforeSync,beforeLive,beforeEffect,agreeBF,agreeBV,todoBF,todoBV,keptBF,keptBV⟩ := ScanControl.pair (codeV := postBefore true) o entry f2 v2 originFrame entryLive (Split.live_todo copyLive _) (copySync.with_todo f2.todo v2.todo) copyEffect protects agreeCF agreeCV rfl rfl
    (CorePureControl.execute _ _ _ _ _ none (post_before_certificate false _ _ _ _)) (CorePureControl.execute _ _ _ _ _ none (post_before_certificate true _ _ _ _))
  have knownBF := coordinates_kept knownCF beforePath.frozen.frame keptBF
  have knownBV := coordinates_kept knownCV beforePath.variant.frame keptBV
  have prefix_ := copied.trans (p0.trans (p1.trans (p2.trans beforePath)))
  have testsF := test_certificate false data.tag data.payload b.logical.cursor o.finish
  have testsV := test_certificate true data.tag data.payload b.logical.cursor o.finish
  obtain ⟨sf,pf,liveF,frameF,localF,agreeF,todoF⟩ := control_select_path (p := lexerS3) (a := o.af)
    beforeSync.frozenLive agreeBF (todoBF.trans (congrArg (fun s => Task.stmt s :: restF) (refusal_shape false))) testsF.1 testsF.2
  obtain ⟨sv,pv,liveV,frameV,localV,agreeV,todoV⟩ := ScanPure.select (prep := testPrep (refusal true)) (a := o.av)
    beforeLive agreeBV (todoBV.trans (congrArg (fun s => Task.stmt (ScanCode.rewrite s) :: restV) (refusal_shape true))) testsV.1 testsV.2
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ keep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectF := effect_of_local beforeSync.frozenLive frameF pf.callers (localF.restrict names)
  have effectV := effect_of_local beforeLive frameV pv.callers
    (localV.restrict (by intro name member; apply names name; rwa [scan_params,ScanProgress.params_eq] at member))
  have selected := ScanTaskPair.read pf pv effectF effectV
  cases outcome : data.tag
  · exact Or.inl ⟨sf,sv,prefix_.trans selected,ScanFinishEffect.finish beforeSync beforeLive beforeEffect effectF effectV
      ⟨6,restF,restV,by simpa only [outcome,Bool.not_false,Bool.true_eq,ite_true] using todoF,
        by simpa only [outcome,Bool.not_false,Bool.true_eq,ite_true,rewrite_ret6] using todoV⟩⟩
  · let rf := {sf with todo := restF}
    let rv := {sv with todo := restV}
    have skip : ScanRelation.PairedPath o sf sv rf rv := ScanTaskPair.pair o sf sv
      (by simp [step,perform,todoF,outcome,performStmt,Pure.pure,Except.pure])
      (by simp [step,perform,todoV,outcome,rewrite_skip,performStmt,Pure.pure,Except.pure])
    obtain ⟨mf,mfPath,liveMF,frameMF,localMF,agreeMF,todoMF⟩ := control_path (p := lexerS3) (a := o.af)
      (Split.live_todo liveF restF) (by simpa only [outcome] using agreeF) rfl (receivers_certificate false true _ _ _)
    obtain ⟨mv,mvPath,liveMV,frameMV,localMV,agreeMV,todoMV⟩ := ScanPure.path (a := o.av)
      (Split.live_todo liveV restV) (by simpa only [outcome] using agreeV) rfl (receivers_certificate true true _ _ _)
    obtain ⟨outF,runF,cursorF,kindF⟩ := success_certificate false data.payload b.logical.cursor o.finish
    obtain ⟨outV,runV,cursorV,kindV⟩ := success_certificate true data.payload b.logical.cursor o.finish
    obtain ⟨t,pt,_,frameT,localT,agreeT,todoT⟩ := control_path (p := lexerS3) (a := o.af) liveMF agreeMF todoMF runF
    obtain ⟨u,pu,_,frameU,localU,agreeU,todoU⟩ := ScanPure.path (code := success true) (a := o.av) liveMV agreeMV todoMV runV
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
    have effV := effect_of_read beforeLive pathV.frame pathV.callers
      (ScanSplit.Quoted.read_restrict readV (by intro name member; rw [scan_params,ScanProgress.params_eq] at member; exact List.mem_append_left _ (Scan.scan_readonly ▸ member)))
    have bounds := data.positive outcome
    have inv := ScanSplit.Quoted.invariant_of_read_cursor beforeSync.frozenInv pathF.frame readF
      (fun _ h => List.mem_append_left _ h) (Nat.le_of_lt bounds.1) bounds.2 (agreeT _ _ cursorF)
    obtain ⟨candidate,atF,atV⟩ := ScanCandidateEffect.candidate o entry b r beforeLive beforeEffect beforeSync effF effV inv
      (ScanJoint.extras_of_coordinates (coordinates_read_cursor knownBF pathF.frame readF (agreeT _ _ cursorF)) (agreeT _ _ kindF))
      (ScanJoint.extras_of_coordinates (coordinates_read_cursor knownBV pathV.frame readV (agreeU _ _ cursorV)) (agreeU _ _ kindV))
      bounds.1 bounds.2 (by decide) todoT todoU
    exact Or.inr ⟨candidate,by simpa only [atF,atV] using prefix_.trans (ScanTaskPair.read pathF pathV effF effV)⟩

#print axioms after_call
end SInline.ScanTemplateTail
