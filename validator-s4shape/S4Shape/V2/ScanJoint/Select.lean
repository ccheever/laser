import S4Shape.V2.ScanJoint.State

-- @ref LLP 0002.003#118-s4-the-route — pair the actual preparations and branch transitions while allowing different predicate syntax.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (Sync Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem select_pair (sync : Sync o f v current cursor)
    (protects : ∀ name ∈ Scan.scanKeep, name ∈ readonly)
    (agreeF : Agrees f.frame f.state envF) (agreeV : Agrees v.frame v.state envV)
    (todoF : f.todo = .stmt (.ite prepF conditionF yesF noF) :: restF)
    (todoV : v.todo = .stmt (.ite prepV conditionV yesV noV) :: restV)
    (execF : Symbolic.exec LaserFragment.fn_934.locals readonly noLengths envF prepF = .ok (outF,none))
    (execV : Symbolic.exec shapeScan.locals readonly noLengths envV prepV = .ok (outV,none))
    (testF : Symbolic.eval outF noLengths conditionF = .ok (.bool flag))
    (testV : Symbolic.eval outV noLengths conditionV = .ok (.bool flag)) :
    ∃ t u, PairedPath o f v t u ∧ Sync o t u current cursor ∧
      Agrees t.frame t.state outF ∧ Agrees u.frame u.state outV ∧
      t.todo = .stmt (if flag then yesF else noF) :: restF ∧
      u.todo = .stmt (if flag then yesV else noV) :: restV ∧
      (∀ name ∈ readonly, t.frame.read t.state name = f.frame.read f.state name) ∧
      (∀ name ∈ readonly, u.frame.read u.state name = v.frame.read v.state name) := by
  let tasksF := .stmt prepF :: .branch conditionF yesF noF :: restF
  let tasksV := .stmt prepV :: .branch conditionV yesV noV :: restV
  have first : PairedPath o f v {f with todo := tasksF} {v with todo := tasksV} :=
    todo_pair o f v (by simp [step,perform,todoF,performStmt,tasksF,Pure.pure,Except.pure])
      (by simp [step,perform,todoV,performStmt,tasksV,Pure.pure,Except.pure])
  obtain ⟨m,n,middle,after,readsF,readsV,todoM,todoN,keepsF,keepsV⟩ := scalar_pair (sync.with_todo tasksF tasksV)
    protects agreeF agreeV rfl rfl execF execV
  have testedF : evalBool m.frame m.state conditionF = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound readsF (noLengths_sound _ _) conditionF (.bool flag) testF]
    rfl
  have testedV : evalBool n.frame n.state conditionV = .ok flag := by
    unfold evalBool
    rw [Symbolic.eval_sound readsV (noLengths_sound _ _) conditionV (.bool flag) testV]
    rfl
  let finalF := .stmt (if flag then yesF else noF) :: restF
  let finalV := .stmt (if flag then yesV else noV) :: restV
  have last : PairedPath o m n {m with todo := finalF} {n with todo := finalV} :=
    todo_pair o m n
      (by simp [step,perform,todoM,testedF,Bind.bind,Except.bind,Pure.pure,Except.pure,finalF])
      (by simp [step,perform,todoN,testedV,Bind.bind,Except.bind,Pure.pure,Except.pure,finalV])
  exact ⟨_,_,first.trans (middle.trans last),after.with_todo finalF finalV,readsF,readsV,rfl,rfl,keepsF,keepsV⟩

#print axioms select_pair
end S4Shape.V2.ScanJoint
