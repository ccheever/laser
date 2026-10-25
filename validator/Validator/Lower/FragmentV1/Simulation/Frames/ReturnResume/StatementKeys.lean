import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.CallKeys

/-!
[inferred] The call-manifest keys are exactly the structural call leaves.
-- @ref LLP 0002.003#34-producers — the full suspended path identifies a single emitted call site.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate Metadata
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] CallTrace Metadata.NoCalls Certificate.expression

def statementKeys (caller : Name) (path : List Nat) : Stmt → List (Name × List Nat)
  | .seq first second => statementKeys caller (path++[0]) first ++ statementKeys caller (path++[1]) second
  | .ite prep _ yes no => statementKeys caller (path++[0]) prep ++
      statementKeys caller (path++[2]) yes ++ statementKeys caller (path++[3]) no
  | .while prep _ _ body => statementKeys caller (path++[1]) prep ++ statementKeys caller (path++[3]) body
  | .call .. => [(caller, path)]
  | _ => []

theorem trace_statement (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) :
    CallTrace (Certificate.statement ctx path exits continuation stmt)
      (statementKeys ctx.fn.name path stmt).reverse := by
  induction stmt generalizing path exits continuation
  case seq first second firstIH secondIH =>
    rw [Certificate.statement.eq_def]
    simp only [statementKeys, List.reverse_append]
    repeat' first
      | (apply trace_bind (firstIH _ _ _); intro _;
          exact trace_skip_right (secondIH _ _ _) (fun _ => calls_emit _))
      | (apply trace_skip_left calls_freshLabel; intro _)
      | (apply trace_skip_left (calls_emit _); intro _)
      | (apply trace_skip_left (calls_addNode _ _ _ _ _ _); intro _)
  case ite prep condition yes no prepIH yesIH noIH =>
    rw [Certificate.statement.eq_def]
    simp only [statementKeys, List.reverse_append]
    repeat' first
      | (rw [← List.append_assoc]; apply trace_bind (prepIH _ _ _); intro _)
      | (apply trace_bind (yesIH _ _ _); intro _)
      | (apply trace_skip_right (noIH _ _ _); intro _;
          exact calls_bind _ _ (calls_emit _) (fun _ => calls_emit _))
      | (apply trace_skip_left calls_freshLabel; intro _)
      | (apply trace_skip_left (calls_emit _); intro _)
      | (apply trace_skip_left (calls_addNode _ _ _ _ _ _); intro _)
      | (apply trace_skip_left (calls_expression _ _ _); intro _)
  case «while» prep condition annotation body prepIH bodyIH =>
    rw [Certificate.statement.eq_def]
    simp only [statementKeys, List.reverse_append]
    repeat' first
      | (apply trace_bind (prepIH _ _ _); intro _)
      | (apply trace_skip_right (bodyIH _ _ _); intro _;
          repeat' first
            | exact calls_emit _
            | exact calls_addNode _ _ _ _ _ _
            | refine calls_bind _ _ ?_ (fun _ => ?_))
      | (apply trace_skip_left calls_freshLabel; intro _)
      | (apply trace_skip_left (calls_emit _); intro _)
      | (apply trace_skip_left (calls_addNode _ _ _ _ _ _); intro _)
      | (apply trace_skip_left (calls_expression _ _ _); intro _)
  case call destinations name args location =>
    rw [Certificate.statement.eq_def]
    simp only [statementKeys, List.reverse_cons, List.reverse_nil, List.nil_append]
    repeat' first
      | (apply trace_skip_right (trace_call _ _ _ _ _ _); intro _; exact calls_emit _)
      | (apply trace_skip_left calls_freshLabel; intro _)
      | (apply trace_skip_left (calls_emit _); intro _)
      | (apply trace_skip_left (calls_addNode _ _ _ _ _ _); intro _)
  all_goals
    apply trace_noCalls
    rw [Certificate.statement.eq_def]
    repeat' first
      | exact calls_pure _
      | exact calls_emit _
      | exact calls_lift _
      | exact calls_error _
      | exact calls_expression _ _ _
      | exact calls_slot _ _ _ _
      | exact calls_writeHome _ _ _
      | exact calls_fieldAddress _ _ _ _
      | exact calls_memoryAt _ _ _ _ _
      | exact calls_freshLabel
      | exact calls_addNode _ _ _ _ _ _
      | refine calls_forIn _ _ _ (fun value acc => ?_)
      | refine calls_bind _ _ ?_ (fun value => ?_)
      | apply calls_if
      | (dsimp only; split)

#print axioms trace_statement
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
