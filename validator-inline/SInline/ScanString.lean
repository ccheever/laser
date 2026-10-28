import SInline.ScanStringInterior
import SInline.ScanPure
import SInline.ScanFinishEffect
import SInline.ScanTokenRows
import S4Shape.V2.ScanJoint.StringTail

-- @ref LLP 0002.003#118-s4-the-route — finish the actual inline string arm through both local refusals or the shared candidate; the loop remains V2's checked joint loop.
namespace SInline.ScanString
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2
open ScanJoint
open ScanJoint.Quoted
open ScanJoint.Quoted.StringLiteral
open ScanSplit.Quoted (testPrep testExpr)
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem after_unchanged : ScanCode.rewrite (after true) = after true := by rfl

 theorem execute (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (q : ScanQuotedEntry.Point o entry b startF startV .stringLiteral (arm false .stringLiteral) (arm true .stringLiteral)) :
    (∃ f v, ScanRelation.PairedPath o q.frozen q.actual f v ∧ ScanFinished.Finished o entry f v) ∨
      ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o q.frozen q.actual c.logical.frozen c.actual := by
   obtain ⟨lp⟩ := ScanStringInterior.run o entry b q
   have names : ∀ name ∈ Scan.scanReadonly, name ∈ Color.keep := fun _ member => List.mem_append_left _ member
   have effectF := ScanReadEffects.frozen q.sync.frozenLive lp.path.frozen lp.frozenRead names
   have effectV := ScanReadEffects.actual q.live lp.path.variant lp.actualRead names
   have liveF := Split.live_after q.sync.frozenLive effectF
   have liveV := Split.live_after q.live effectV
   rcases lp.stopped with ⟨restF,restV,todoF,todoV⟩ | ⟨closed,closedF,closedV,todoF,todoV⟩
   · exact Or.inl ⟨lp.frozen,lp.actual,lp.path,ScanFinishEffect.finish q.sync q.live q.effect effectF effectV
       ⟨4,restF,restV,todoF,todoV⟩⟩
   · let restF := .stmt (kindCode false) :: Identifier.commitRest false o b.logical
     let restV := .stmt (ScanCode.rewrite (kindCode true)) :: ScanNondash.commitRest o entry b
     let f0 := {lp.frozen with todo := .stmt (refusal false) :: restF}
     let v0 := {lp.actual with todo := .stmt (ScanCode.rewrite (refusal true)) :: restV}
     have splitPath : ScanRelation.PairedPath o lp.frozen lp.actual f0 v0 := ScanTasks.seq_pair o lp.frozen lp.actual
       (todoF.trans (congrArg (fun s => Task.stmt s :: Identifier.commitRest false o b.logical) (after_shape false)))
       (by
         rw [←after_unchanged] at todoV
         exact todoV.trans (congrArg (fun s => Task.stmt (ScanCode.rewrite s) :: ScanNondash.commitRest o entry b) (after_shape true)))
     obtain ⟨outF,runF,testF⟩ := refusal_certificate false closed
     obtain ⟨outV,runV,testV⟩ := refusal_certificate true closed
     have inputF : Agrees f0.frame f0.state [("closed@2835",.bool closed)] :=
       Simple.agrees_of_inputs (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact closedF)
     have inputV : Agrees v0.frame v0.state [("closed@2835",.bool closed)] :=
       Simple.agrees_of_inputs (by intro nv member; rcases List.mem_singleton.mp member with rfl; exact closedV)
     obtain ⟨f,pf,lf,frameF,localF,agreeF,selectedF⟩ := control_select_path (p := lexerS3) (a := o.af)
       (Split.live_todo liveF _) inputF
       (congrArg (fun s => Task.stmt s :: restF) (refusal_shape false)) runF testF
     obtain ⟨v,pv,lv,frameV,localV,agreeV,selectedV⟩ := ScanPure.select (a := o.av)
       (Split.live_todo liveV _) inputV
       (congrArg (fun s => Task.stmt (ScanCode.rewrite s) :: restV) (refusal_shape true)) runV testV
     have keepSmall : ∀ name ∈ Color.keep, name ∈ tailKeep := by
       intro name member
       simp only [Color.keep,ScanSplit.Quoted.quoteKeep,List.mem_append] at member
       rcases member with member | member
       · exact List.mem_append_left _ (List.mem_append_left _ member)
       · exact List.mem_append_right _ member
     have readF := lp.frozenRead.trans
       (ReadEffect.localUpdate (by simpa only [f0,lp.path.frozen.frame] using localF.restrict keepSmall))
     have readV := lp.actualRead.trans
       (ReadEffect.localUpdate (by simpa only [v0,lp.path.variant.frame] using localV.restrict keepSmall))
     have pathF := lp.path.frozen.trans (splitPath.frozen.trans pf)
     have pathV := lp.path.variant.trans (splitPath.variant.trans pv)
     have knownF := Color.coordinates_after lp.frozenKnown frameF localF
     have knownV := Color.coordinates_after lp.actualKnown frameV localV
     cases closed with
     | false =>
       exact Or.inl ⟨f,v,⟨pathF,pathV,HomeExtension.read_bytes readV⟩,
         ScanFinishEffect.finish q.sync q.live q.effect
           (ScanReadEffects.frozen q.sync.frozenLive pathF readF names)
           (ScanReadEffects.actual q.live pathV readV names)
           ⟨5,restF,restV,selectedF,selectedV⟩⟩
     | true =>
       let f1 := {f with todo := restF}
       let v1 := {v with todo := restV}
       have skipF : ScanProgress.Path lexerS3 o.af f f1 := ScanProgress.Path.todoStep lexerS3 o.af f (by
         have pending : f.todo = .stmt .skip :: restF := selectedF
         have next := step_skip lexerS3 f1
         change step lexerS3 {f with todo := .stmt .skip :: restF} = _ at next
         rwa [Split.restore_todo pending] at next)
       have skipV : ScanProgress.Path inlineProgram o.av v v1 := ScanProgress.Path.todoStep inlineProgram o.av v (by
         have pending : v.todo = .stmt .skip :: restV := selectedV
         have next := step_skip inlineProgram v1
         change step inlineProgram {v with todo := .stmt .skip :: restV} = _ at next
         rwa [Split.restore_todo pending] at next)
       obtain ⟨outF,runF,kindF⟩ := kind_certificate false
       obtain ⟨outV,runV,kindV⟩ := kind_certificate true
       obtain ⟨t,pt,_,frameT,localT,agreeT,todoT⟩ := control_path (p := lexerS3) (a := o.af)
         (Split.live_todo lf _) (Simple.agrees_of_inputs (by intro nv member; cases member)) rfl runF
       obtain ⟨u,pu,_,frameU,localU,agreeU,todoU⟩ := ScanPure.path (a := o.av)
         (Split.live_todo lv _) (Simple.agrees_of_inputs (by intro nv member; cases member)) rfl runV
       have readF := readF.trans (ReadEffect.localUpdate (by simpa only [pathF.frame] using localT.restrict keepSmall))
       have readV := readV.trans (ReadEffect.localUpdate (by simpa only [pathV.frame] using localU.restrict keepSmall))
       have allF := pathF.trans (skipF.trans pt)
       have allV := pathV.trans (skipV.trans pu)
       have knownT := Color.coordinates_after knownF frameT localT
       have knownU := Color.coordinates_after knownV frameU localU
       obtain ⟨c,path⟩ := ScanCandidateRead.candidate o entry b r q.live q.effect q.sync allF allV readF readV names
         (extras_of_coordinates knownT (agreeT _ _ kindF)) (extras_of_coordinates knownU (agreeU _ _ kindV))
         (by have := lp.lower; omega) lp.upper (by decide) todoT todoU
       exact Or.inr ⟨c,path⟩

#print axioms execute
end SInline.ScanString
