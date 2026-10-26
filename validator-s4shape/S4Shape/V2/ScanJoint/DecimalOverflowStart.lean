import S4Shape.V2.ScanJoint.DecimalOverflowCode

-- @ref LLP 0002.003#118-s4-the-route — execute each real accepted-exponent prefix, stopping before the prepared number call.
namespace S4Shape.V2.ScanJoint.Decimal
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Path)
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def scanFn (variant : Bool) : Function := if variant then shapeScan else LaserFragment.fn_934
theorem scanFn_locals (variant : Bool) : (scanFn variant).locals = Identifier.locals variant := by
  cases variant <;> rfl

theorem seq_path (todo : c.todo = .stmt (.seq left right) :: rest) :
    Path p a c {c with todo := .stmt left :: .stmt right :: rest} :=
  Path.todoStep p a c (by
    have next := step_seq p {c with todo := rest} left right
    rwa [Split.restore_todo todo] at next)

theorem overflow_to_call (variant : Bool) (live : LiveFrame (scanFn variant) c)
    (inputs : Inputs c (overflowInput begin next))
    (todo : c.todo = .stmt (overflow variant) :: rest) :
    ∃ t, Path p a c t ∧ LiveFrame (scanFn variant) t ∧ t.frame = c.frame ∧
      LocalEffect c.frame tailKeep c.state t.state ∧ Agrees t.frame t.state (argsOut variant begin next) ∧
      t.todo = .stmt (overflowCall variant) :: .stmt (overflowCopy variant) ::
        .branch (overflowTest variant) (.ret [.lit (u32 3)]) .skip :: rest := by
  let branches := .branch (overflowTest variant) (.ret [.lit (u32 3)]) .skip :: rest
  let prepEntry := {c with todo := .stmt (overflowPrep variant) :: branches}
  have p0 : Path p a c prepEntry := Path.todoStep p a c (by
    rw [overflow_shape] at todo
    simp [step,perform,todo,performStmt,prepEntry,branches,Pure.pure,Except.pure])
  let firstEntry := {c with todo := .stmt (overflowFirst variant) :: .stmt (overflowRest variant) :: branches}
  have p1 : Path p a prepEntry firstEntry := seq_path (by
    change .stmt (overflowPrep variant) :: branches = _
    rw [overflow_prep_shape])
  obtain ⟨f,p2,liveF,frameF,localF,agreeF,todoF⟩ := control_path
    (p := p) (a := a) (Split.live_todo live firstEntry.todo) (Simple.agrees_of_inputs inputs)
    (show firstEntry.todo = .stmt (overflowFirst variant) :: _ from rfl)
    (by rw [scanFn_locals]; exact overflow_first_certificate variant begin next)
  let secondEntry := {f with todo := .stmt (overflowSecond variant) :: .stmt (overflowLook variant) :: branches}
  have p3 : Path p a f secondEntry := seq_path (by rw [overflow_rest_shape] at todoF; exact todoF)
  obtain ⟨v,p4,liveV,frameV,localV,agreeV,todoV⟩ := control_path
    (p := p) (a := a) (Split.live_todo liveF secondEntry.todo) agreeF rfl
    (by rw [scanFn_locals]; exact overflow_second_certificate variant begin next)
  obtain ⟨w,p5,liveW,frameW,localW,agreeW,todoW⟩ := control_select_path
    (p := p) (a := a) liveV agreeV
    (by rw [overflow_look_shape] at todoV; exact todoV)
    (show pureExec (scanFn variant).locals tailKeep (secondOut variant begin next) .skip =
      .ok (secondOut variant begin next,.normal) from rfl)
    (overflow_look_test variant begin next)
  let argsEntry := {w with todo := .stmt (overflowArgs variant) :: .stmt (overflowPair variant) :: branches}
  have p6 : Path p a w argsEntry := seq_path (by
    change w.todo = .stmt (overflowArm variant) :: _ at todoW
    rw [overflow_arm_shape] at todoW
    exact todoW)
  obtain ⟨u,p7,liveU,frameU,localU,agreeU,todoU⟩ := control_path
    (p := p) (a := a) (Split.live_todo liveW argsEntry.todo) agreeW rfl
    (by rw [scanFn_locals]; exact overflow_args_certificate variant begin next)
  let final := .stmt (overflowCall variant) :: .stmt (overflowCopy variant) :: branches
  have p8 : Path p a u {u with todo := final} := seq_path
    (by rw [overflow_pair_shape] at todoU; exact todoU)
  have frameV' : v.frame = c.frame := frameV.trans frameF
  have frameW' : w.frame = c.frame := frameW.trans frameV'
  have vLocal : LocalEffect c.frame tailKeep f.state v.state := by simpa only [frameF] using localV
  have wLocal : LocalEffect c.frame tailKeep v.state w.state := by simpa only [frameV'] using localW
  have uLocal : LocalEffect c.frame tailKeep w.state u.state := by simpa only [frameW'] using localU
  have fullLocal : LocalEffect c.frame tailKeep c.state u.state :=
    localF.trans (vLocal.trans (wLocal.trans uLocal))
  exact ⟨_,p0.trans (p1.trans (p2.trans (p3.trans (p4.trans (p5.trans (p6.trans (p7.trans p8))))))),
    Split.live_todo liveU final,frameU.trans frameW',fullLocal,agreeU,rfl⟩

#print axioms overflow_to_call
end S4Shape.V2.ScanJoint.Decimal
