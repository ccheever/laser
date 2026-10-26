import S4Shape.Callee.SourceContinuation
import S4Shape.Callee.PrepScope

-- @ref LLP 0002.003#118-s4-the-route — invert source task heads without assuming any target execution.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option maxHeartbeats 2000000

theorem controlSyntax_of_origin (cert : ordinarySyntaxSupported fn mutable = true)
    (origin : TaskOrigin fn task) : ControlSyntax fn task := by
  have buffers : ∀ name ∈ taskBuffers task, V2.ScanValues.DeclaredBuffer fn name :=
    fun name member => syntax_buffers_sound cert (origin.1 name member)
  cases task with
  | stmt stmt =>
    cases stmt <;> simp only [ControlSyntax]
    all_goals try trivial
    all_goals simpa only [taskBuffers,syntaxBuffers,ExprSupported] using buffers
  | branch condition yes no =>
    intro name member
    exact buffers name (by simp only [taskBuffers,List.mem_append]; exact Or.inl (Or.inl member))
  | loopHead prep condition ann body previous | loopBreak ann =>
    all_goals simp only [ControlSyntax,ClausesSupported,ExprSupported]
    all_goals intro clause member name used
    all_goals apply buffers name
    all_goals simp only [taskBuffers,annotationBuffers,clauseBuffers,List.mem_append,List.mem_flatMap]
    all_goals grind
  | loopTest prep condition ann body previous =>
    simp only [ControlSyntax,AnnotationSupported,ClausesSupported,ExprSupported]
    simp only [taskBuffers,annotationBuffers,clauseBuffers,List.mem_append,List.mem_flatMap] at buffers
    constructor
    · intro name member
      exact buffers name (by grind)
    · repeat' constructor
      all_goals intro clause member name used
      all_goals apply buffers name
      all_goals try simp only [List.mem_cons] at member
      all_goals grind
  | _ => trivial

theorem sourceActive_exits (active : SourceActive fn (task :: rest)) : ExitsWithin task rest := by
  cases task with
  | stmt stmt =>
    cases stmt <;> simp only [ExitsWithin]
    all_goals try trivial
    all_goals exact hasLoop_exit active.scope.1 _
  | _ => trivial

def IsAtom : Task → Prop
  | .stmt (.assign ..) | .stmt (.checkAccess ..) | .stmt (.load ..) | .stmt (.store ..)
  | .stmt (.loadLane ..) | .stmt (.storeLane ..) => True
  | _ => False

theorem atom_next_todo (atom : IsAtom task) (todo : c.todo = task :: rest)
    (next : step p c = .next t) : t.todo = rest := by
  have actual := perform_of_next next
  cases task with
  | stmt stmt =>
    cases stmt <;> simp only [IsAtom] at atom
    all_goals try contradiction
    all_goals simp only [perform,performStmt,todo,Frame.write,Bind.bind,Except.bind,
      Pure.pure,Except.pure] at actual
    all_goals repeat' (first | split at actual | simp only [Bind.bind,Except.bind,
      Pure.pure,Except.pure,Bool.not_true,Bool.not_false,Bool.false_eq_true,
      Bool.true_eq,ite_false,ite_true] at actual)
    all_goals try contradiction
    all_goals cases actual <;> rfl
  | _ => cases atom

#print axioms controlSyntax_of_origin
#print axioms atom_next_todo
end S4Shape.Callee
