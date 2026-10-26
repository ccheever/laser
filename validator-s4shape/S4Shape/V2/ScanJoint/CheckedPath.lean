import S4Shape.V2.ScanJoint.Relation

-- @ref LLP 0002.003#118-s4-the-route — lift an actual checked finite body and its loop break into the shared path relation.
namespace S4Shape.V2.ScanJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open ScanProgress (Path)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem checked_path (todo : c.todo = .stmt code :: rest)
    (checked : Checked p a code {c with todo := rest} exit values t) (frame : t.frame = c.frame) :
    Path p a c t := by
  have steps := checked.segment.path
  have safe := checked.safe
  change Steps p _ {c with todo := .stmt code :: rest} t at steps
  change AccessSafe p a _ {c with todo := .stmt code :: rest} at safe
  rw [Split.restore_todo todo] at steps safe
  exact ⟨checked.count,steps,safe,checked.immutable,frame,by cases checked.segment <;> assumption⟩

theorem break_path (pending : t.todo = .stmt .breakLoop :: remaining)
    (nearest : loopExit false remaining = .ok (.loopBreak ann :: tail))
    (checks : checkClauses t.frame t.state ann.invariants = .ok none) :
    Path p a t {t with todo := tail} := by
  have step_ : step p t = .next {t with todo := .loopBreak ann :: tail} := by
    have h := step_breakLoop p {t with todo := []} nearest
    simpa only [←pending] using h
  have leave := step_loopBreak (ann := ann) p {t with todo := tail} checks
  exact (Path.todoStep p a t step_).trans (Path.todoStep p a _ leave)

#print axioms checked_path
#print axioms break_path
end S4Shape.V2.ScanJoint
