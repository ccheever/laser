import S4Shape.V2.ScanJoint.SitesExecuteDecimal
import S4Shape.V2.ScanJoint.KindJoin
import S4Shape.V2.ScanJoint.ColorJoin
import S4Shape.V2.ScanJoint.StringTail
import S4Shape.V2.ScanJoint.TemplateTail

-- @ref LLP 0002.003#118-s4-the-route — reuse the existing finite route assembly with closed actual invocations instead of total caller maps.
namespace S4Shape.V2.ScanJoint

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint Header)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false


theorem kind_join_of_execution (emit : EmitRefines) (emits : Sites.EmitExecution)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (sync : ScanProgress.Sync o beforeF beforeV b.current b.cursor)
    (effectF : Effect LaserFragment.fn_934 beforeF f (fun _ => False))
    (effectV : Effect shapeScan beforeV v (fun _ => False))
    (inv : ScanInvariant o.af f o.initial b.current o.start o.finish next o.available)
    (knownF : Inputs f (Quoted.Color.coordinates b.cursor next o.finish o.initial.base))
    (knownV : Inputs v (Quoted.Color.coordinates b.cursor next o.finish o.initial.base))
    (advance : b.cursor < next) (bound : next ≤ o.finish) (codeBound : code ≤ 41)
    (todoF : f.todo = .stmt codeF :: Identifier.commitRest false o b)
    (todoV : v.todo = .stmt codeV :: Identifier.commitRest true o b)
    (runF : pureExec LaserFragment.fn_934.locals Quoted.Color.postKeep [] codeF = .ok (outF,.normal))
    (runV : pureExec shapeScan.locals Quoted.Color.postKeep [] codeV = .ok (outV,.normal))
    (kindF : Symbolic.read outF "kind@1773" = .ok (u32 code))
    (kindV : Symbolic.read outV "kind@1773" = .ok (u32 code)) :
    ∃ h : Header o, PairedPath o f v h.frozen h.variant ∧ b.cursor < h.cursor := by
  have liveF := Split.live_after sync.frozenLive effectF
  have liveV := Split.live_after sync.variantLive effectV
  obtain ⟨t,pf,_,frameF,localF,agreeF,todoT⟩ := control_path
    (p := lexerS3) (a := o.af) liveF
    (show Symbolic.Agrees f.frame f.state [] from by intro name value h; contradiction) todoF runF
  obtain ⟨u,pv,_,frameV,localV,agreeV,todoU⟩ := control_path
    (p := shapeProgram) (a := o.av) liveV
    (show Symbolic.Agrees v.frame v.state [] from by intro name value h; contradiction) todoV runV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ Quoted.Color.postKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effF := effect_of_local liveF frameF pf.callers (localF.restrict names)
  have effV := effect_of_local liveV frameV pv.callers
    (localV.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have invT := Scan.invariant_of_local inv frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
  obtain ⟨candidate,atF,atV⟩ := candidate_of_effect o b r sync (effectF.trans effF) (effectV.trans effV) invT
    (extras_of_coordinates (Quoted.Color.coordinates_after knownF frameF localF) (agreeF _ _ kindF))
    (extras_of_coordinates (Quoted.Color.coordinates_after knownV frameV localV) (agreeV _ _ kindV))
    advance bound codeBound todoT todoU
  obtain ⟨h,committed,larger⟩ := commit_pair_of_execution emit emits o b r candidate
  rw [atF,atV] at committed
  exact ⟨h,(paired_read pf pv effF effV).trans committed,larger⟩



end S4Shape.V2.ScanJoint

namespace S4Shape.V2.ScanJoint.Quoted.Color

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false


theorem color_of_post_of_execution (emit : EmitRefines) (emits : Sites.EmitExecution) (row : PostReplay) : ArmReplay .color := by
  intro o b r q
  obtain ⟨pp⟩ := post_point o b r q
  obtain ⟨f,v,path,data⟩ := row o b r q pp
  have effectF := pp.frozenEffect.trans data.frozenEffect
  have effectV := pp.variantEffect.trans data.variantEffect
  have prefix_ := pp.path.trans path
  rcases data.result with ⟨restF,restV,todoF,todoV⟩ | ⟨kindF,kindV,todoF,todoV⟩
  · exact Or.inl ⟨f,v,prefix_,finish_after_read_effects q.sync .colorFailure effectF effectV todoF todoV⟩
  · obtain ⟨candidate,atF,atV⟩ := candidate_of_effect o b r q.sync effectF effectV data.invariant
      (extras_of_coordinates data.frozenKnown kindF) (extras_of_coordinates data.variantKnown kindV)
      pp.lower pp.upper (by decide) todoF todoV
    obtain ⟨h,committed,larger⟩ := commit_pair_of_execution emit emits o b r candidate
    rw [atF,atV] at committed
    exact Or.inr ⟨h,prefix_.trans committed,larger⟩



end S4Shape.V2.ScanJoint.Quoted.Color

namespace S4Shape.V2.ScanJoint.Quoted.StringLiteral

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
open ScanSplit.Quoted (testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false


theorem string_of_loop_of_execution (emit : EmitRefines) (emits : Sites.EmitExecution) (row : LoopReplay) : ArmReplay .stringLiteral := by
  intro o b r q
  obtain ⟨sp⟩ := setup o b r q
  obtain ⟨lp⟩ := row o b r q sp
  have readF : ReadEffect Color.keep q.frozen.frame q.frozen.state lp.frozen.state :=
    sp.frozenRead.trans (by simpa only [sp.path.frozen.frame] using lp.frozenRead)
  have readV : ReadEffect Color.keep q.variant.frame q.variant.state lp.variant.state :=
    sp.variantRead.trans (by simpa only [sp.path.variant.frame] using lp.variantRead)
  have path := sp.path.trans lp.path
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ Color.keep :=
    List.mem_append_left _ (Scan.scan_readonly ▸ member)
  have effectF := effect_of_read q.sync.frozenLive path.frozen.frame path.frozen.callers
    (ScanSplit.Quoted.read_restrict readF names)
  have effectV := effect_of_read q.sync.variantLive path.variant.frame path.variant.callers
    (ScanSplit.Quoted.read_restrict readV (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  rcases lp.result with ⟨restF,restV,todoF,todoV⟩ | ⟨closed,closedF,closedV,todoF,todoV⟩
  · exact Or.inl ⟨lp.frozen,lp.variant,path,finish_after_read_effects q.sync .escapeEnd effectF effectV todoF todoV⟩
  · have lower : b.cursor < lp.next := by have := lp.lower; omega
    have inv := ScanSplit.Quoted.invariant_of_read_cursor q.sync.frozenInv path.frozen.frame readF
      (fun _ member => List.mem_append_left _ member) (Nat.le_of_lt lower) lp.upper
      (lp.facts.frozen.inputs ("i@1393",u64 lp.next) (by simp [ScanSplit.Quoted.colorEnv]))
    obtain ⟨knownF,knownV⟩ := loop_coordinates o b r q path lp.facts readF readV
    let restF := .stmt (kindCode false) :: Identifier.commitRest false o b
    let restV := .stmt (kindCode true) :: Identifier.commitRest true o b
    let f0 := {lp.frozen with todo := .stmt (refusal false) :: restF}
    let v0 := {lp.variant with todo := .stmt (refusal true) :: restV}
    have splitPath : PairedPath o lp.frozen lp.variant f0 v0 := seq_pair o lp.frozen lp.variant
      (todoF.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest false o b) (after_shape false)))
      (todoV.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest true o b) (after_shape true)))
    have liveF := Split.live_after q.sync.frozenLive effectF
    have liveV := Split.live_after q.sync.variantLive effectV
    obtain ⟨outF,runF,testF⟩ := refusal_certificate false closed
    obtain ⟨outV,runV,testV⟩ := refusal_certificate true closed
    have agreeF : Symbolic.Agrees f0.frame f0.state [("closed@2835",.bool closed)] :=
      Simple.agrees_of_inputs (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact closedF)
    have agreeV : Symbolic.Agrees v0.frame v0.state [("closed@2835",.bool closed)] :=
      Simple.agrees_of_inputs (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact closedV)
    obtain ⟨f,pf,_,frameF,localF,_,todoF⟩ := control_select_path (p := lexerS3) (a := o.af)
      (Split.live_todo liveF f0.todo) agreeF
      (congrArg (fun s => Task.stmt s :: restF) (refusal_shape false)) runF testF
    obtain ⟨v,pv,_,frameV,localV,_,todoV⟩ := control_select_path (p := shapeProgram) (a := o.av)
      (Split.live_todo liveV v0.todo) agreeV
      (congrArg (fun s => Task.stmt s :: restV) (refusal_shape true)) runV testV
    have formalNames (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ tailKeep :=
      List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
    have effF := effect_of_local liveF frameF pf.callers (localF.restrict formalNames)
    have effV := effect_of_local liveV frameV pv.callers
      (localV.restrict (by intro name member; apply formalNames name; rwa [ScanProgress.params_eq] at member))
    have totalF := effectF.trans effF
    have totalV := effectV.trans effV
    have selectedPath := splitPath.trans (paired_read pf pv effF effV)
    have prefix_ := path.trans selectedPath
    cases closed
    · exact Or.inl ⟨f,v,prefix_,finish_after_read_effects q.sync .stringUnclosed totalF totalV todoF todoV⟩
    · let f1 := {f with todo := restF}
      let v1 := {v with todo := restV}
      have skipPath : PairedPath o f v f1 v1 := todo_pair o f v
        (by simp [step,perform,todoF,performStmt,f1,Pure.pure,Except.pure])
        (by simp [step,perform,todoV,performStmt,v1,Pure.pure,Except.pure])
      have afterInv := Scan.invariant_of_local inv frameF (localF.restrict (fun _ h => List.mem_append_left _ h))
      have afterKnownF := Color.coordinates_after knownF frameF localF
      have afterKnownV := Color.coordinates_after knownV frameV localV
      obtain ⟨outF,runF,kindF⟩ := kind_certificate false
      obtain ⟨outV,runV,kindV⟩ := kind_certificate true
      obtain ⟨h,committed,larger⟩ := kind_join_of_execution emit emits o b r q.sync totalF totalV afterInv afterKnownF afterKnownV
        lower lp.upper (by decide : 3 ≤ 41) (f := f1) (v := v1) rfl rfl runF runV kindF kindV
      exact Or.inr ⟨h,prefix_.trans (skipPath.trans committed),larger⟩



end S4Shape.V2.ScanJoint.Quoted.StringLiteral

namespace S4Shape.V2.ScanJoint.Quoted.Template

open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open ScanProgress (BodyPoint LoadedPoint)
open ScanSplit.Quoted (testPrep testExpr)
set_option maxRecDepth 32768
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false


theorem after_call_of_execution (emit : EmitRefines) (emits : Sites.EmitExecution)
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
    obtain ⟨h,committed,larger⟩ := commit_pair_of_execution emit emits o b r candidate
    rw [atF,atV] at committed
    exact Or.inr ⟨h,prefix_.trans ((paired_read pathF pathV effF effV).trans committed),larger⟩


theorem call_tail_of_invocation_of_execution (emit : EmitRefines) (emits : Sites.EmitExecution) (calls : Invocation) : CallTailReplay := by
  intro o b r q tp
  obtain ⟨f,v,path,⟨data⟩⟩ := calls o b r q tp
  rcases after_call_of_execution emit emits o b r q tp data with ⟨t,u,suffix_,finish⟩ | ⟨h,suffix_,larger⟩
  · exact Or.inl ⟨t,u,path.trans suffix_,finish⟩
  · exact Or.inr ⟨h,path.trans suffix_,larger⟩



end S4Shape.V2.ScanJoint.Quoted.Template
