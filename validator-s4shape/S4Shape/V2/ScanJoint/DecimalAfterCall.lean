import S4Shape.V2.ScanJoint.DecimalNumberCall

-- @ref LLP 0002.003#118-s4-the-route — the actual overflow result either reaches the shared refusal site or the common kind/emit tail.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync BodyPoint LoadedPoint)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem overflow_copy_certificate (variant : Bool) (result : Bool) :
    ∃ out, pureExec (Identifier.locals variant) tailKeep [("$callResult206",.bool result)] (overflowCopy variant) =
      .ok (out,.normal) ∧ Symbolic.eval out noLengths (overflowTest variant) = .ok (.bool result) := by
  refine ⟨[("$shortCircuitResult203",.bool result),("$callResult206",.bool result)],?_,?_⟩
  all_goals cases variant <;> rfl

theorem after_call (emit : EmitRefines) (emits : EmitCalls)
    (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r) (np : NumberPoint o b r entry) (cp : CallPoint o b r entry np)
    (data : ReturnedData cp f v result) : TailResult o b f v := by
  have liveF := Split.live_after entry.sync.frozenLive data.frozenEffect
  have liveV := Split.live_after entry.sync.variantLive data.variantEffect
  obtain ⟨outF,execF,testF⟩ := overflow_copy_certificate false result
  obtain ⟨outV,execV,testV⟩ := overflow_copy_certificate true result
  obtain ⟨m,pathF,liveM,frameM,localM,agreeM,todoM⟩ := control_path
    (p := lexerS3) (a := o.af) liveF (Simple.agrees_of_inputs data.frozenResult) data.frozenTodo execF
  obtain ⟨n,pathV,liveN,frameN,localN,agreeN,todoN⟩ := control_path
    (p := shapeProgram) (a := o.av) liveV (Simple.agrees_of_inputs data.variantResult) data.variantTodo execV
  have names (name : Name) (member : name ∈ LaserFragment.fn_934.params.flatMap paramNames) : name ∈ tailKeep :=
    List.mem_append_left _ (List.mem_append_left _ (Scan.scan_readonly ▸ member))
  have effectM := effect_of_local liveF frameM pathF.callers (localM.restrict names)
  have effectN := effect_of_local liveV frameN pathV.callers
    (localN.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
  have copied := paired_read pathF pathV effectM effectN
  have testedF : evalBool m.frame m.state (overflowTest false) = .ok result := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeM (noLengths_sound _ _) (overflowTest false) (.bool result) testF]
    rfl
  have testedV : evalBool n.frame n.state (overflowTest true) = .ok result := by
    unfold evalBool
    rw [Symbolic.eval_sound agreeN (noLengths_sound _ _) (overflowTest true) (.bool result) testV]
    rfl
  let restF := .stmt (kind false) :: Identifier.commitRest false o b
  let restV := .stmt (kind true) :: Identifier.commitRest true o b
  let finalF := .stmt (if result then .ret [.lit (u32 3)] else .skip) :: restF
  let finalV := .stmt (if result then .ret [.lit (u32 3)] else .skip) :: restV
  have branch : PairedPath o m n {m with todo := finalF} {n with todo := finalV} := todo_pair o m n
    (by simp [step,perform,todoM,callRest,testedF,finalF,restF,Bind.bind,Except.bind,Pure.pure,Except.pure])
    (by simp [step,perform,todoN,callRest,testedV,finalV,restV,Bind.bind,Except.bind,Pure.pure,Except.pure])
  have prefix_ := copied.trans branch
  cases outcome : result with
  | true =>
    exact Or.inl ⟨_,_,prefix_,finish_after_read_effects entry.sync .numberOverflow
      (data.frozenEffect.trans effectM) (data.variantEffect.trans effectN)
      (by change finalF = .stmt (.ret [.lit (u32 3)]) :: restF; simp [finalF,outcome])
      (by change finalV = .stmt (.ret [.lit (u32 3)]) :: restV; simp [finalV,outcome])⟩
  | false =>
    let kf := {m with todo := restF}
    let kv := {n with todo := restV}
    have skip : PairedPath o {m with todo := finalF} {n with todo := finalV} kf kv := todo_pair o _ _
      (by simp only [finalF,outcome,Bool.false_eq_true,ite_false]; exact step_skip lexerS3 kf)
      (by simp only [finalV,outcome,Bool.false_eq_true,ite_false]; exact step_skip shapeProgram kv)
    obtain ⟨outF,execF,kindF⟩ := kind_certificate false
    obtain ⟨outV,execV,kindV⟩ := kind_certificate true
    obtain ⟨t,kindPathF,_,frameT,localT,agreeT,todoT⟩ := control_path
      (p := lexerS3) (a := o.af) (Split.live_todo liveM restF)
      (Simple.agrees_of_inputs (by intro nv member; cases member)) rfl execF
    obtain ⟨u,kindPathV,_,frameU,localU,agreeU,todoU⟩ := control_path
      (p := shapeProgram) (a := o.av) (Split.live_todo liveN restV)
      (Simple.agrees_of_inputs (by intro nv member; cases member)) rfl execV
    have effectT := effect_of_local (Split.live_todo liveM restF) frameT kindPathF.callers (localT.restrict names)
    have effectU := effect_of_local (Split.live_todo liveN restV) frameU kindPathV.callers
      (localU.restrict (by intro name member; apply names name; rwa [ScanProgress.params_eq] at member))
    have suffix_ := paired_read kindPathF kindPathV effectT effectU
    have mInv := Scan.invariant_of_local data.invariant frameM (localM.restrict (fun _ h => List.mem_append_left _ h))
    have tInv := Scan.invariant_of_local mInv frameT (localT.restrict (fun _ h => List.mem_append_left _ h))
    have knownM := ScanDecimal.preserved_inputs frameM (ReadEffect.localUpdate localM) data.frozenKnown ScanDecimal.token_stable_names
    have knownN := ScanDecimal.preserved_inputs frameN (ReadEffect.localUpdate localN) data.variantKnown ScanDecimal.token_stable_names
    have knownT := ScanDecimal.preserved_inputs frameT (ReadEffect.localUpdate localT) knownM ScanDecimal.token_stable_names
    have knownU := ScanDecimal.preserved_inputs frameU (ReadEffect.localUpdate localU) knownN ScanDecimal.token_stable_names
    obtain ⟨candidate,atF,atV⟩ := candidate_of_effect o b r entry.sync
      (data.frozenEffect.trans (effectM.trans effectT)) (data.variantEffect.trans (effectN.trans effectU)) tInv
      (extras_of_known knownT (agreeT _ _ kindF)) (extras_of_known knownU (agreeU _ _ kindV))
      np.advance np.bound (by decide) todoT todoU
    obtain ⟨h,committed,larger⟩ := commit_pair emit emits o b r candidate
    rw [atF,atV] at committed
    exact Or.inr ⟨h,prefix_.trans (skip.trans (suffix_.trans committed)),larger⟩

theorem exponent_tail_of_invocation (emit : EmitRefines) (emits : EmitCalls) (calls : NumberInvocation) : ExponentTail := by
  intro o b r entry np accepted
  obtain ⟨cp⟩ := call_point o b r entry np accepted
  obtain ⟨f,v,result,path,data⟩ := calls o b r entry np cp
  rcases after_call emit emits o b r entry np cp data with ⟨t,u,tail,finish⟩ | ⟨h,tail,larger⟩
  · exact Or.inl ⟨t,u,cp.path.trans (path.trans tail),finish⟩
  · exact Or.inr ⟨h,cp.path.trans (path.trans tail),larger⟩

#print axioms after_call
#print axioms exponent_tail_of_invocation
end S4Shape.V2.ScanJoint.Decimal
