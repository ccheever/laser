import S4Shape.Callee.ControlSupport
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

-- @ref LLP 0002.003#118-s4-the-route — infer structured-control certificates from actual successful frozen transitions.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.Symbolic (bind_ok)
open Lower.FragmentV1.Simulation.Statements (branch_source loop_head_source loop_break_source loop_test_source)

theorem perform_of_next (next : step p c = .next t) : perform p c = .ok (.next t) := by
  cases actual : perform p c with
  | error message => simp only [step,actual] at next; cases next
  | ok transition =>
    exact congrArg Except.ok (show transition = .next t by simpa only [step,actual] using next)

theorem loopReady_of_next_true (support : AnnotationSupported fn ann)
    (todo : c.todo = .loopTest prep condition ann body previous :: rest)
    (tested : evalBool c.frame c.state condition = .ok true) (next : step p c = .next t) :
    ∃ values, LoopReady fn c.frame c.state ann previous values := by
  have actual := perform_of_next next
  simp only [perform,todo,tested,Bind.bind,Except.bind,Bool.not_true,Bool.false_eq_true,ite_false] at actual
  obtain ⟨iteration,iterationEq,actual⟩ := bind_ok.mp actual
  cases iteration with
  | some site => cases actual
  | none =>
    obtain ⟨checks,checksEq,actual⟩ := bind_ok.mp actual
    cases checks with
    | some site => cases actual
    | none =>
      obtain ⟨values,ranks,actual⟩ := bind_ok.mp actual
      cases nonnegative : ((⟨ann.rank,ann.site⟩ :: ann.extraRanks).zip values).find?
          (fun (_,rank) => rank < 0) with
      | some pair => simp only [nonnegative] at actual; cases pair; cases actual
      | none =>
        simp only [nonnegative] at actual
        refine ⟨values,support,iterationEq,checksEq,ranks,nonnegative,?_⟩
        intro old previousEq
        subst previous
        simp only [Bind.bind,Except.bind,Pure.pure,Except.pure] at actual
        have arity : old.length = values.length := by
          by_cases same : old.length = values.length
          · exact same
          · have bad : (old.length != values.length) = true := by simpa using same
            simp only [bad,ite_true] at actual
            cases actual
        refine ⟨arity,?_⟩
        have good : (old.length != values.length) = false := by simp [arity]
        simp only [good,Bool.false_eq_true,ite_false] at actual
        cases decrease : ((⟨ann.rank,ann.site⟩ :: ann.extraRanks).zip (values.zip old)).find?
            (fun (_,rank,prev) => rank.toNat ≥ prev) with
        | none => rfl
        | some pair => simp only [decrease] at actual; cases pair; cases actual

def IsControl : Task → Prop
  | .stmt (.assign ..) | .stmt (.checkAccess ..) | .stmt (.load ..) | .stmt (.store ..)
  | .stmt (.loadLane ..) | .stmt (.storeLane ..) | .stmt (.call ..) | .stmt (.ret ..) => False
  | _ => True

def ControlSyntax (fn : Function) : Task → Prop
  | .stmt (.guard expr ..) => ExprSupported fn expr
  | .stmt (.fact fact) => ExprSupported fn fact.proposition
  | .stmt (.invariant clause) => ExprSupported fn clause.proposition
  | .branch condition _ _ => ExprSupported fn condition
  | .loopHead _ _ ann _ _ | .loopBreak ann => ClausesSupported fn ann.invariants
  | .loopTest _ condition ann _ _ => ExprSupported fn condition ∧ AnnotationSupported fn ann
  | _ => True

def ExitsWithin (task : Task) (rest : List Task) : Prop :=
  match task with
  | .stmt .breakLoop => ∃ after_, loopExit false rest = .ok after_
  | .stmt .continueLoop => ∃ after_, loopExit true rest = .ok after_
  | _ => True

theorem control_of_next (kind : IsControl task) (headSupport : ControlSyntax fn task)
    (exits : ExitsWithin task rest) (todo : c.todo = task :: (rest ++ tail))
    (next : step p c = .next t) :
    ∃ after_, ControlStep fn c.frame c.state (task :: rest) after_ := by
  have actual := perform_of_next next
  cases task with
  | stmt stmt =>
    cases stmt <;> simp only [IsControl,ControlSyntax,ExitsWithin] at kind headSupport exits
    all_goals try contradiction
    case skip => exact ⟨_,.skip⟩
    case seq a b => exact ⟨_,.seq⟩
    case ite prep condition yes no => exact ⟨_,.ite⟩
    case «while» prep condition ann body => exact ⟨_,.whileLoop⟩
    case guard expr site code | fact clause | invariant clause =>
      all_goals simp only [perform,performStmt,todo] at actual
      all_goals obtain ⟨flag,tested,actual⟩ := bind_ok.mp actual
      all_goals cases flag
      all_goals try {cases actual}
      all_goals first
        | exact ⟨_,.guard headSupport tested⟩
        | exact ⟨_,.fact headSupport tested⟩
        | exact ⟨_,.invariant headSupport tested⟩
    case breakLoop => obtain ⟨after_,exited⟩ := exits; exact ⟨after_,.breakLoop exited⟩
    case continueLoop => obtain ⟨after_,exited⟩ := exits; exact ⟨after_,.continueLoop exited⟩
  | branch condition yes no =>
    have restored : {c with todo := .branch condition yes no :: (rest ++ tail)} = c := by rw [← todo]
    obtain ⟨flag,tested,shape⟩ := branch_source p c t _ condition yes no (restored.symm ▸ next)
    exact ⟨_,.branch headSupport tested⟩
  | loopHead prep condition ann body previous =>
    have restored : {c with todo := .loopHead prep condition ann body previous :: (rest ++ tail)} = c := by rw [← todo]
    obtain ⟨checks,shape⟩ := loop_head_source p c t _ prep body condition ann previous (restored.symm ▸ next)
    exact ⟨_,.loopHead headSupport checks⟩
  | loopBreak ann =>
    have restored : {c with todo := .loopBreak ann :: (rest ++ tail)} = c := by rw [← todo]
    obtain ⟨checks,shape⟩ := loop_break_source p c t _ ann (restored.symm ▸ next)
    exact ⟨_,.loopBreak headSupport checks⟩
  | loopNext prep condition ann body rank => exact ⟨_,.loopNext⟩
  | loopTest prep condition ann body previous =>
    have restored : {c with todo := .loopTest prep condition ann body previous :: (rest ++ tail)} = c := by rw [← todo]
    rcases loop_test_source p c t _ prep body condition ann previous (restored.symm ▸ next) with
      ⟨tested,shape⟩ | ⟨tested,shape⟩
    · exact ⟨_,.loopFalse headSupport.1 tested⟩
    · obtain ⟨values,ready⟩ := loopReady_of_next_true headSupport.2 todo tested next
      exact ⟨_,.loopTrue headSupport.1 tested ready⟩

variable {q : Program} {fn : Function} {P : EntryInput → Config → Prop}
variable {writes : EntryInput → Config → Addr → Prop} {mutable : List Name}
variable {i : Invocation q fn fn P}

theorem sync_control_of_next (pair : Sync writes mutable i c d)
    (kind : IsControl task) (headSupport : ControlSyntax fn task) (exits : ExitsWithin task rest)
    (todoF : c.todo = task :: (rest ++ i.frozen.todo))
    (todoV : d.todo = task :: (rest ++ i.variant.todo))
    (support : TasksSupported fn (task :: rest)) (next : step lexerS3 c = .next t)
    (remains : t.todo ≠ i.frozen.todo) :
    ∃ u, Nonempty (Prefix q i.av d u) ∧ Sync writes mutable i t u := by
  obtain ⟨after_,control⟩ := control_of_next kind headSupport exits todoF next
  have first := control.actual todoF (p := lexerS3)
  have shape : t = {c with todo := after_ ++ i.frozen.todo} := Transition.next.inj (next.symm.trans first)
  have nonempty : after_ ≠ [] := by
    intro empty
    apply remains
    rw [shape,empty,List.nil_append]
  obtain ⟨actual,u,stepped,prefix_,related⟩ := sync_control pair control todoF todoV nonempty (control.supported support)
  have same : actual = t := Transition.next.inj (stepped.symm.trans next)
  exact ⟨u,prefix_,same ▸ related⟩

#print axioms control_of_next
#print axioms sync_control_of_next
end S4Shape.Callee
