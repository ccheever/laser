import SInline.Operational
import S4Shape.Callee.ControlNext

-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — a call-only rewrite preserves enclosing branches and nearest loop markers.
namespace SInline.CodeContext
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

structure Homomorphic (rewrite : Stmt → Stmt) : Prop where
  seq : ∀ a b, rewrite (.seq a b) = .seq (rewrite a) (rewrite b)
  ite : ∀ p c y n, rewrite (.ite p c y n) = .ite (rewrite p) c (rewrite y) (rewrite n)
  loop : ∀ p c a b, rewrite (.while p c a b) = .while (rewrite p) c a (rewrite b)
  leaf : ∀ s, (match s with | .seq .. | .ite .. | .while .. | .call .. => False | _ => True) → rewrite s = s

def task (rewrite : Stmt → Stmt) : Task → Task
  | .stmt s => .stmt (rewrite s)
  | .branch c y n => .branch c (rewrite y) (rewrite n)
  | .loopHead p c a b previous => .loopHead (rewrite p) c a (rewrite b) previous
  | .loopTest p c a b previous => .loopTest (rewrite p) c a (rewrite b) previous
  | .loopNext p c a b rank => .loopNext (rewrite p) c a (rewrite b) rank
  | .loopBreak a => .loopBreak a

theorem inline_homomorphic (functions : List Function) : Homomorphic (_root_.inlineBody functions) where
  seq := by intros; rfl
  ite := by intros; rfl
  loop := by intros; rfl
  leaf := by intro s supported; cases s <;> cases supported <;> rfl

theorem loopExit_map (rewrite : Stmt → Stmt) (mode : Bool) (tasks : List Task) :
    loopExit mode (tasks.map (task rewrite)) =
      (loopExit mode tasks).map (List.map (task rewrite)) := by
  induction tasks with
  | nil => rfl
  | cons head tail ih =>
    cases head <;> try exact ih
    case loopNext prep condition ann body rank => cases mode <;> rfl

section
variable {f g : Frame} {s t : State}
variable (reads : Operational.Reads id f s g t)
variable (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
  (Showcase.FragmentV1.eval g t (.len n)))
include reads lengths

theorem eval_same (e : Expr) : Sound (Showcase.FragmentV1.eval f s e) (Showcase.FragmentV1.eval g t e) :=
  ReadSupport.eval lengths e (fun n _ => reads n)

theorem bool_same (e : Expr) : Sound (evalBool f s e) (evalBool g t e) :=
  (eval_same reads lengths e).bind (fun _ => .refl _)

theorem clauses_same (clauses : List Clause) : Sound (checkClauses f s clauses) (checkClauses g t clauses) := by
  induction clauses with
  | nil => exact .refl _
  | cons clause clauses ih =>
    apply (bool_same reads lengths clause.proposition).bind
    intro flag
    cases flag
    · exact .refl _
    · exact ih

theorem rankSign_same (declarations : Operational.Declarations id f g) (e : Expr) :
    Sound (rankSign f e) (rankSign g e) := by
  cases e <;> try exact .refl _
  case «local» n =>
    intro sign run
    obtain ⟨binding,found,step1⟩ := bind_ok.mp run
    obtain ⟨target,targetFound,ty⟩ := declarations.mapped n binding found
    change g.binding n = .ok target at targetFound
    simpa only [rankSign,targetFound,ty,Bind.bind,Except.bind,id_eq] using step1
  case lit value => cases value <;> exact .refl _
  case lane op args => cases op <;> exact .refl _

theorem ranks_same (declarations : Operational.Declarations id f g) (clauses : List Clause) :
    Sound (S4Shape.Callee.rankValues f s clauses) (S4Shape.Callee.rankValues g t clauses) := by
  induction clauses with
  | nil => exact .refl _
  | cons clause clauses ih =>
    simp only [S4Shape.Callee.rankValues,List.mapM_cons] at ih ⊢
    have one : Sound
        (do let value ← Showcase.FragmentV1.eval f s clause.proposition
            let sign ← rankSign f clause.proposition
            value.asInt sign)
        (do let value ← Showcase.FragmentV1.eval g t clause.proposition
            let sign ← rankSign g clause.proposition
            value.asInt sign) :=
      (eval_same reads lengths clause.proposition).bind (fun value =>
        (rankSign_same reads lengths declarations clause.proposition).bind (fun sign => .refl (value.asInt sign)))
    exact one.bind (fun _ => ih.bind (fun _ => .refl _))

end

open S4Shape.Callee

theorem loopReady (declarations : Operational.Declarations id f g) (reads : Operational.Reads id f s g t)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
      (Showcase.FragmentV1.eval g t (.len n)))
    (ready : LoopReady fn f s ann previous values) : LoopReady fn g t ann previous values := by
  refine ⟨ready.supported,clauses_same reads lengths _ _ ready.iteration,
    clauses_same reads lengths _ _ ready.checks,?_,ready.nonnegative,ready.decreasing⟩
  exact ranks_same reads lengths declarations _ _ ready.ranks

theorem control (rewrite : Stmt → Stmt) (homomorphic : Homomorphic rewrite)
    (reads : Operational.Reads id f s g t)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
      (Showcase.FragmentV1.eval g t (.len n)))
    (declarations : Operational.Declarations id f g)
    (step_ : ControlStep fn f s before after) :
    ControlStep fn g t (before.map (task rewrite)) (after.map (task rewrite)) := by
  cases step_ with
  | skip => simpa only [List.map_cons,task,homomorphic.leaf .skip trivial] using (ControlStep.skip (fn := fn) (f := g) (s := t))
  | seq => simpa only [List.map_cons,task,homomorphic.seq] using (ControlStep.seq (fn := fn) (f := g) (s := t))
  | ite => simpa only [List.map_cons,task,homomorphic.ite] using (ControlStep.ite (fn := fn) (f := g) (s := t))
  | whileLoop => simpa only [List.map_cons,task,homomorphic.loop] using (ControlStep.whileLoop (fn := fn) (f := g) (s := t))
  | guard support test =>
    simpa only [List.map_cons,task,homomorphic.leaf (.guard ..) trivial] using
      (ControlStep.guard support (bool_same reads lengths _ _ test))
  | fact support test =>
    simpa only [List.map_cons,task,homomorphic.leaf (.fact _) trivial] using
      (ControlStep.fact support (bool_same reads lengths _ _ test))
  | invariant support test =>
    simpa only [List.map_cons,task,homomorphic.leaf (.invariant _) trivial] using
      (ControlStep.invariant support (bool_same reads lengths _ _ test))
  | @branch condition flag yes no rest support test =>
    cases flag <;> simp only [List.map_cons,task]
    all_goals exact .branch support (bool_same reads lengths _ _ test)
  | loopBreak support checks =>
    simpa only [List.map_cons,task] using (ControlStep.loopBreak support (clauses_same reads lengths _ _ checks))
  | loopHead support checks =>
    simpa only [List.map_cons,task] using (ControlStep.loopHead support (clauses_same reads lengths _ _ checks))
  | loopFalse support test =>
    simpa only [List.map_cons,task] using (ControlStep.loopFalse support (bool_same reads lengths _ _ test))
  | loopTrue support test ready =>
    simpa only [List.map_cons,task] using (ControlStep.loopTrue support (bool_same reads lengths _ _ test) (loopReady declarations reads lengths ready))
  | loopNext => simpa only [List.map_cons,task] using (ControlStep.loopNext (fn := fn) (f := g) (s := t))
  | @breakLoop rest active exited =>
    have mapped : loopExit false (List.map (task rewrite) rest) = .ok (List.map (task rewrite) after) := by
      rw [loopExit_map,exited]; rfl
    simpa only [List.map_cons,task,homomorphic.leaf .breakLoop trivial] using (ControlStep.breakLoop mapped)
  | @continueLoop rest active exited =>
    have mapped : loopExit true (List.map (task rewrite) rest) = .ok (List.map (task rewrite) after) := by
      rw [loopExit_map,exited]; rfl
    simpa only [List.map_cons,task,homomorphic.leaf .continueLoop trivial] using (ControlStep.continueLoop mapped)

#print axioms control
end SInline.CodeContext
