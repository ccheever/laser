import SInline.ScanControl

-- @ref LLP 0002.003#118-s4-the-route — transport both finite selector preparations and their actual branch tasks once for all token paths.
namespace SInline.ScanSelect
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open S4Shape.V2.ScanProgress
open S4Shape.V2.ScanJoint (pureExec)
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

theorem pair (o : S4Shape.V2.ScanProgress.Origin) (entry f v : Config)
    (originFrame : o.variant = Projection.config S4Shape.V2.shapeScan.locals.length entry)
    (entryLive : LiveFrame inlineScan entry) (live : LiveFrame inlineScan v)
    (sync : Sync o f (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state v) current cursor)
    (cumulative : Effect inlineScan entry v (scanWrites o.af o.initial o.start o.finish) scanMutable)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Agrees f.frame f.state envF) (agreeV : Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt (.ite prepF condF yesF noF) :: restF)
    (todoV : v.todo = .stmt (ScanCode.rewrite (.ite prepV condV yesV noV)) :: restV)
    (execF : pureExec LaserFragment.fn_934.locals readonly envF prepF = .ok (outF,.normal))
    (execV : pureExec S4Shape.V2.shapeScan.locals readonly envV prepV = .ok (outV,.normal))
    (testF : Symbolic.eval outF noLengths condF = .ok (.bool flag))
    (testV : Symbolic.eval outV noLengths condV = .ok (.bool flag)) :
    ∃ t u, ScanRelation.PairedPath o f v t u ∧
      Sync o t (PrivateProjection.config S4Shape.V2.shapeScan.locals.length entry.state u) current cursor ∧
      LiveFrame inlineScan u ∧ Effect inlineScan entry u (scanWrites o.af o.initial o.start o.finish) scanMutable ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧
      t.todo = .stmt (if flag then yesF else noF) :: restF ∧
      u.todo = .stmt (ScanCode.rewrite (if flag then yesV else noV)) :: restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  let f1 := {f with todo := (.stmt prepF :: .branch condF yesF noF :: restF)}
  let v1 := {v with todo := (.stmt (ScanCode.rewrite prepV) ::
    .branch condV (ScanCode.rewrite yesV) (ScanCode.rewrite noV) :: restV)}
  have firstF : Path lexerS3 o.af f f1 := Path.todoStep lexerS3 o.af f (by
    simp only [step,perform,todoF,performStmt,Pure.pure,Except.pure])
  have firstV : Path inlineProgram o.av v v1 := Path.todoStep inlineProgram o.av v (by
    simp only [step,perform,todoV,ScanCode.rewrite,_root_.inlineBody,performStmt,Pure.pure,Except.pure])
  obtain ⟨t,u,middle,after,afterLive,effect,afterF,afterV,todoT,todoU,keepF,keepV⟩ := ScanControl.pair o entry f1 v1
    originFrame entryLive (Split.live_todo live _) (sync.with_todo f1.todo v1.todo) cumulative
    protects agreeF agreeV rfl rfl execF execV
  have testedF : evalBool t.frame t.state condF = .ok flag := by
    unfold evalBool
    rw [eval_sound afterF (noLengths_sound _ _) _ _ testF]
    rfl
  have testedV : evalBool u.frame u.state condV = .ok flag := by
    unfold evalBool
    rw [eval_sound afterV (noLengths_sound _ _) _ _ testV]
    rfl
  let t1 := {t with todo := (.stmt (if flag then yesF else noF) :: restF)}
  let u1 := {u with todo := (.stmt (ScanCode.rewrite (if flag then yesV else noV)) :: restV)}
  have lastF : Path lexerS3 o.af t t1 := Path.todoStep lexerS3 o.af t (by
    simp only [step,perform,todoT,testedF,Bind.bind,Except.bind,Pure.pure,Except.pure])
  have lastV : Path inlineProgram o.av u u1 := Path.todoStep inlineProgram o.av u (by
    cases flag <;> simp only [step,perform,todoU,testedV,Bind.bind,Except.bind,Pure.pure,Except.pure,
      Bool.false_eq_true,ite_true,ite_false])
  exact ⟨t1,u1,(ScanRelation.PairedPath.mk firstF firstV (Hoare.ByteEffect.refl _ _)).trans
      (middle.trans ⟨lastF,lastV,Hoare.ByteEffect.refl _ _⟩),after.with_todo _ _,Split.live_todo afterLive _,effect,
    afterF,afterV,rfl,rfl,keepF,keepV⟩

#print axioms pair
end SInline.ScanSelect
