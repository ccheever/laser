import S4Shape.V2.ScanJoint.ControlSelect

-- @ref LLP 0002.003#118-s4-the-route — expose the literal selected return after an actual checked predicate with calls.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem checked_select_path (todo : c.todo = .stmt (.ite prep condition yes no) :: rest)
    (checked : Checked p a prep {c with todo := .branch condition yes no :: rest} .normal [] t)
    (frame : t.frame = c.frame) (test : evalBool t.frame t.state condition = .ok selected) :
    Path p a c {t with todo := .stmt (if selected then yes else no) :: rest} := by
  let first := {c with todo := .stmt prep :: .branch condition yes no :: rest}
  have enter : Path p a c first := Path.todoStep p a c
    (by simp [step,perform,todo,performStmt,first,Pure.pure,Except.pure])
  have scope : t.callers = c.callers := by cases checked.segment <;> assumption
  have middle : Path p a first t :=
    ⟨checked.count,checked.segment.path,checked.safe,checked.immutable,frame,scope⟩
  have todoT : t.todo = .branch condition yes no :: rest := by cases checked.segment <;> assumption
  have leave : Path p a t {t with todo := .stmt (if selected then yes else no) :: rest} :=
    Path.todoStep p a t (by simp [step,perform,todoT,test,Bind.bind,Except.bind,Pure.pure,Except.pure])
  exact enter.trans (middle.trans leave)

#print axioms checked_select_path
end S4Shape.V2.ScanJoint
