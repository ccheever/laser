import SInline.ScanNumberCall
import SInline.ScanPure
import SInline.ScanFinishEffect
import SInline.ScanTaskPair
import S4Shape.V2.ScanJoint.DecimalAfterCall

-- @ref LLP 0002.003#118-s4-the-route — join the actual number result to the overflow refusal or common numeric candidate under the inline caller effects.
namespace SInline.ScanDecimalAfterCall
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2
open ScanJoint
open ScanJoint.Decimal
set_option maxRecDepth 1000000
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem copy_unchanged : ScanCode.rewrite (overflowCopy true) = overflowCopy true := by rfl
 theorem kind_unchanged : ScanCode.rewrite (kind true) = kind true := by rfl

theorem after_call (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry) (r : ScanLoaded.Point o entry b)
    (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q) (cp : ScanDecimalCallPoint.Point np)
    (data : ScanNumberCall.Data cp f v result) :
    (∃ t u, ScanRelation.PairedPath o f v t u ∧ ScanFinished.Finished o entry t u) ∨
      ∃ c : ScanCandidate.Point o entry b r, ScanRelation.PairedPath o f v c.logical.frozen c.actual := by
  have liveF := Split.live_after q.sync.frozenLive data.frozenEffect
  have liveV := Split.live_after q.live data.actualEffect
  obtain ⟨outF,execF,testF⟩ := overflow_copy_certificate false result
  obtain ⟨outV,execV,testV⟩ := overflow_copy_certificate true result
  obtain ⟨m,pathF,liveM,frameM,localM,agreeM,todoM⟩ := control_path
    (p := lexerS3) (a := o.af) liveF (Simple.agrees_of_inputs data.frozenResult) data.frozenTodo execF
  obtain ⟨n,pathV,liveN,frameN,localN,agreeN,todoN⟩ := ScanPure.path
    (a := o.av) liveV (Simple.agrees_of_inputs data.actualResult) (by change v.todo = .stmt (ScanCode.rewrite (overflowCopy true)) :: _; rw [copy_unchanged]; exact data.actualTodo) execV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ tailKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectM := effect_of_local liveF frameM pathF.callers (localM.restrict names)
  have effectN := effect_of_local liveV frameN pathV.callers
    (localN.restrict (by intro name member; apply names name; rwa [scan_params,ScanProgress.params_eq] at member))
  have copied := ScanTaskPair.read pathF pathV effectM effectN
  have testedF : evalBool m.frame m.state (overflowTest false) = .ok result := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeM (noLengths_sound _ _) (overflowTest false) (.bool result) testF]
    rfl
  have testedV : evalBool n.frame n.state (overflowTest true) = .ok result := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeN (noLengths_sound _ _) (overflowTest true) (.bool result) testV]
    rfl
  let restF := .stmt (kind false) :: Identifier.commitRest false o b.logical
  let restV := .stmt (kind true) :: ScanNondash.commitRest o entry b
  let finalF := .stmt (if result then .ret [.lit (u32 3)] else .skip) :: restF
  let finalV := .stmt (if result then .ret [.lit (u32 3)] else .skip) :: restV
  have branch : ScanRelation.PairedPath o m n {m with todo := finalF} {n with todo := finalV} := ScanTaskPair.pair o m n
    (by simp [step,perform,todoM,callRest,testedF,finalF,restF,Bind.bind,Except.bind,Pure.pure,Except.pure])
    (by simp [step,perform,todoN,ScanDecimalCallPoint.targetRest,testedV,finalV,restV,Bind.bind,Except.bind,Pure.pure,Except.pure])
  have prefix_ := copied.trans branch
  cases outcome : result with
  | true =>
    exact Or.inl ⟨_,_,prefix_,ScanFinishEffect.finish q.sync q.live q.effect
      (data.frozenEffect.trans effectM) (data.actualEffect.trans effectN)
      ⟨3,restF,restV,(by change finalF = _; simp [finalF,outcome]),
        (by change finalV = _; simp [finalV,outcome])⟩⟩
  | false =>
    let kf := {m with todo := restF}
    let kv := {n with todo := restV}
    have skip : ScanRelation.PairedPath o {m with todo := finalF} {n with todo := finalV} kf kv := ScanTaskPair.pair o _ _
      (by simp only [finalF,outcome,Bool.false_eq_true,ite_false]; exact step_skip lexerS3 kf)
      (by simp only [finalV,outcome,Bool.false_eq_true,ite_false]; exact step_skip inlineProgram kv)
    obtain ⟨outF,execF,kindF⟩ := kind_certificate false
    obtain ⟨outV,execV,kindV⟩ := kind_certificate true
    obtain ⟨t,kindPathF,_,frameT,localT,agreeT,todoT⟩ := control_path
      (p := lexerS3) (a := o.af) (Split.live_todo liveM restF)
      (Simple.agrees_of_inputs (by intro nv member; cases member)) rfl execF
    obtain ⟨u,kindPathV,_,frameU,localU,agreeU,todoU⟩ := ScanPure.path
      (a := o.av) (Split.live_todo liveN restV)
      (Simple.agrees_of_inputs (by intro nv member; cases member)) (by change kv.todo = .stmt (ScanCode.rewrite (kind true)) :: _; rw [kind_unchanged]) execV
    have effectT := effect_of_local (Split.live_todo liveM restF) frameT kindPathF.callers (localT.restrict names)
    have effectU := effect_of_local (Split.live_todo liveN restV) frameU kindPathV.callers
      (localU.restrict (by intro name member; apply names name; rwa [scan_params,ScanProgress.params_eq] at member))
    have suffix_ := ScanTaskPair.read kindPathF kindPathV effectT effectU
    have mInv := Scan.invariant_of_local data.invariant frameM (localM.restrict (fun _ h => List.mem_append_left _ h))
    have tInv := Scan.invariant_of_local mInv frameT (localT.restrict (fun _ h => List.mem_append_left _ h))
    have knownM := ScanDecimal.preserved_inputs frameM (ReadEffect.localUpdate localM) data.frozenKnown ScanDecimal.token_stable_names
    have knownN := ScanDecimal.preserved_inputs frameN (ReadEffect.localUpdate localN) data.actualKnown ScanDecimal.token_stable_names
    have knownT := ScanDecimal.preserved_inputs frameT (ReadEffect.localUpdate localT) knownM ScanDecimal.token_stable_names
    have knownU := ScanDecimal.preserved_inputs frameU (ReadEffect.localUpdate localU) knownN ScanDecimal.token_stable_names
    obtain ⟨candidate,atF,atV⟩ := ScanCandidateEffect.candidate o entry b r q.live q.effect q.sync
      (data.frozenEffect.trans (effectM.trans effectT)) (data.actualEffect.trans (effectN.trans effectU)) tInv
      (extras_of_known knownT (agreeT _ _ kindF)) (extras_of_known knownU (agreeU _ _ kindV))
      np.advance np.bound (by decide) todoT todoU
    refine Or.inr ⟨candidate,?_⟩
    rw [atF,atV]
    exact prefix_.trans (skip.trans suffix_)

#print axioms after_call
end SInline.ScanDecimalAfterCall
