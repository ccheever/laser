import Validator.Lower.FragmentV1.Simulation.Statements.Split
import Validator.Lower.FragmentV1.Simulation.Statements.SourceSubtrees

/-!
[inferred] A jump reaches its nearest enclosing loop body through sequences
and conditional arms. Escaping while preparations are excluded by the frozen
certificate, rather than treated as if they had an active inner marker.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — identify nearest source loop exits and retain their entire tails.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements.Jumps
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

inductive OutsideAt : List Nat → Stmt → Stmt → Prop where
  | root (jump : JumpStatement stmt) : OutsideAt [] stmt stmt
  | seqFirst (h : OutsideAt route jump first) (second : Stmt) :
      OutsideAt ([0]++route) jump (.seq first second)
  | seqSecond (first : Stmt) (h : OutsideAt route jump second) :
      OutsideAt ([1]++route) jump (.seq first second)
  | itePrep (h : OutsideAt route jump prep) (condition : Expr) (yes no : Stmt) :
      OutsideAt ([0]++route) jump (.ite prep condition yes no)
  | iteYes (prep : Stmt) (condition : Expr) (h : OutsideAt route jump yes) (no : Stmt) :
      OutsideAt ([2]++route) jump (.ite prep condition yes no)
  | iteNo (prep : Stmt) (condition : Expr) (yes : Stmt) (h : OutsideAt route jump no) :
      OutsideAt ([3]++route) jump (.ite prep condition yes no)

theorem OutsideAt.escapes {route : List Nat} {jump whole : Stmt}
    (h : OutsideAt route jump whole) : escapesLoop whole = true := by
  induction h with
  | root jump => cases jump <;> rfl
  | seqFirst h second ih | seqSecond first h ih => simp [escapesLoop, ih]
  | itePrep h condition yes no ih | iteYes prep condition h no ih | iteNo prep condition yes h ih =>
    simp [escapesLoop, ih]

/-- Either the jump escapes this subtree, or its nearest loop is inside it. -/
theorem jump_origin {route : List Nat} {jump whole : Stmt}
    (atPath : StmtAt route jump whole) (selected : JumpStatement jump)
    (supported : loopPreparationsSupported whole = true) :
    OutsideAt route jump whole ∨
      ∃ outer inner prep condition ann body,
        StmtAt outer (.while prep condition ann body) whole ∧
        OutsideAt inner jump body ∧ route = outer++[3]++inner := by
  induction atPath with
  | root stmt => exact Or.inl (.root selected)
  | seqFirst atPath second ih =>
    have hs := (Bool.and_eq_true_iff.mp supported).1
    rcases ih selected hs with outside | ⟨outer, inner, prep, condition, ann, body, parent, inside, path⟩
    · exact Or.inl (.seqFirst outside second)
    · exact Or.inr ⟨[0]++outer, inner, prep, condition, ann, body,
        .seqFirst parent second, inside, by simp only [path, List.append_assoc]⟩
  | seqSecond first atPath ih =>
    have hs := (Bool.and_eq_true_iff.mp supported).2
    rcases ih selected hs with outside | ⟨outer, inner, prep, condition, ann, body, parent, inside, path⟩
    · exact Or.inl (.seqSecond first outside)
    · exact Or.inr ⟨[1]++outer, inner, prep, condition, ann, body,
        .seqSecond first parent, inside, by simp only [path, List.append_assoc]⟩
  | itePrep atPath condition yes no ih =>
    have hs := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp supported).1).1
    rcases ih selected hs with outside | ⟨outer, inner, prep, cond, ann, body, parent, inside, path⟩
    · exact Or.inl (.itePrep outside condition yes no)
    · exact Or.inr ⟨[0]++outer, inner, prep, cond, ann, body,
        .itePrep parent condition yes no, inside, by simp only [path, List.append_assoc]⟩
  | iteYes prep condition atPath no ih =>
    have hs := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp supported).1).2
    rcases ih selected hs with outside | ⟨outer, inner, prep', cond, ann, body, parent, inside, path⟩
    · exact Or.inl (.iteYes prep condition outside no)
    · exact Or.inr ⟨[2]++outer, inner, prep', cond, ann, body,
        .iteYes prep condition parent no, inside, by simp only [path, List.append_assoc]⟩
  | iteNo prep condition yes atPath ih =>
    have hs := (Bool.and_eq_true_iff.mp supported).2
    rcases ih selected hs with outside | ⟨outer, inner, prep', cond, ann, body, parent, inside, path⟩
    · exact Or.inl (.iteNo prep condition yes outside)
    · exact Or.inr ⟨[3]++outer, inner, prep', cond, ann, body,
        .iteNo prep condition yes parent, inside, by simp only [path, List.append_assoc]⟩
  | loopPrep atPath condition ann body ih =>
    have hs := (Bool.and_eq_true_iff.mp (Bool.and_eq_true_iff.mp supported).1)
    rcases ih selected hs.2 with outside | ⟨outer, inner, prep', cond, ann', body', parent, inside, path⟩
    · have he := outside.escapes
      simp [he] at hs
    · exact Or.inr ⟨[1]++outer, inner, prep', cond, ann', body',
        .loopPrep parent condition ann body, inside, by simp only [path, List.append_assoc]⟩
  | loopBody prep condition ann atPath ih =>
    have hs := (Bool.and_eq_true_iff.mp supported).2
    rcases ih selected hs with outside | ⟨outer, inner, prep', cond, ann', body', parent, inside, path⟩
    · exact Or.inr ⟨[], _, prep, condition, ann, _, .root _, outside, rfl⟩
    · exact Or.inr ⟨[3]++outer, inner, prep', cond, ann', body',
        .loopBody prep condition ann parent, inside, by simp only [path, List.append_assoc]⟩

def Plain : ControlPoint → Prop
  | .statement _ | .branch .. => True
  | _ => False

theorem OutsideAt.source {route : List Nat} {jump whole : Stmt}
    (h : OutsideAt route jump whole) (path : List Nat) (tail : List ControlPoint) :
    ∃ skipped, (∀ point ∈ skipped, Plain point) ∧
      (⟨path++route, .statement jump, skipped++tail⟩ : ControlContext.Node) ∈
        ControlContext.statement path tail whole := by
  induction h generalizing path tail with
  | root jump => exact ⟨[], by simp, by simpa using source_root_mem path tail _⟩
  | seqFirst h second ih =>
    obtain ⟨skipped, plain, member⟩ := ih (path++[0]) (.statement second::tail)
    refine ⟨skipped++[.statement second], ?_, ?_⟩
    · intro point hp
      rcases List.mem_append.mp hp with hp | hp
      · exact plain point hp
      · simpa only [List.mem_singleton.mp hp] using (show Plain (.statement second) from trivial)
    · simp only [ControlContext.statement, List.mem_cons, List.mem_append]
      exact Or.inr (Or.inl (by simpa only [List.append_assoc, List.singleton_append] using member))
  | seqSecond first h ih =>
    obtain ⟨skipped, plain, member⟩ := ih (path++[1]) tail
    refine ⟨skipped, plain, ?_⟩
    simp only [ControlContext.statement, List.mem_cons, List.mem_append]
    exact Or.inr (Or.inr (by simpa only [List.append_assoc] using member))
  | itePrep h condition yes no ih =>
    obtain ⟨skipped, plain, member⟩ := ih (path++[0]) (.branch condition yes no::tail)
    refine ⟨skipped++[.branch condition yes no], ?_, ?_⟩
    · intro point hp
      rcases List.mem_append.mp hp with hp | hp
      · exact plain point hp
      · simpa only [List.mem_singleton.mp hp] using (show Plain (.branch condition yes no) from trivial)
    · simp only [List.append_assoc, List.singleton_append] at member ⊢
      simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  | iteYes prep condition h no ih =>
    obtain ⟨skipped, plain, member⟩ := ih (path++[2]) tail
    refine ⟨skipped, plain, ?_⟩
    simp only [List.append_assoc] at member ⊢
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, true_or, or_true]
  | iteNo prep condition yes h ih =>
    obtain ⟨skipped, plain, member⟩ := ih (path++[3]) tail
    refine ⟨skipped, plain, ?_⟩
    simp only [List.append_assoc] at member ⊢
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, member, or_true]

/-- Ordinary pending tasks can be skipped without losing the marker's rank. -/
theorem loopExit_prefix (continue_ : Bool) (skipped tail : List ControlPoint)
    (plain : ∀ point ∈ skipped, Plain point) (tasks : List Task)
    (points : tasks.map ControlContext.point = skipped++tail) :
    ∃ rest, rest.map ControlContext.point = tail ∧ loopExit continue_ tasks = loopExit continue_ rest := by
  induction skipped generalizing tasks with
  | nil => exact ⟨tasks, points, rfl⟩
  | cons point skipped ih =>
    cases tasks with
    | nil => cases points
    | cons task tasks =>
      have eqs := List.cons.inj points
      obtain ⟨rest, hr, he⟩ := ih (fun p hp => plain p (List.mem_cons_of_mem _ hp)) tasks eqs.2
      have headPlain : Plain (ControlContext.point task) := eqs.1 ▸ plain point List.mem_cons_self
      refine ⟨rest, hr, ?_⟩
      cases task <;> simp only [ControlContext.point, Plain] at headPlain <;>
        first | contradiction | exact he

theorem loop_parent (fn : Function) (source : ControlContext.Node) (jump : Stmt)
    (selected : JumpStatement jump) (supported : loopPreparationsSupported fn.body = true)
    (member : source ∈ ControlContext.function fn) (point : source.source = .statement jump)
    (continue_ : Bool) (rest destination : List Task)
    (tail : rest.map ControlContext.point = source.tail)
    (exited : loopExit continue_ rest = .ok destination) :
    ∃ parent ∈ ControlContext.function fn, ∃ prep condition ann body inner skipped,
      parent.source = .statement (.while prep condition ann body) ∧
      OutsideAt inner jump body ∧ source.path = parent.path++[3]++inner ∧
      (∀ point ∈ skipped, Plain point) ∧
      source.tail = skipped ++ .loopNext prep condition ann body :: parent.tail := by
  have atPath := function_at_node member point
  rcases jump_origin atPath selected supported with outside |
      ⟨outer, inner, prep, condition, ann, body, parentAt, inside, path⟩
  · obtain ⟨skipped, plain, hm⟩ := outside.source [] []
    have same : (⟨source.path, .statement jump, skipped⟩ : ControlContext.Node) = source := by
      refine source_node_unique fn ?_ member ?_
      · apply List.mem_append_left
        simpa only [List.nil_append, List.append_nil] using hm
      · simp only [sourceKey, point]
    have tailEq : skipped = source.tail := congrArg ControlContext.Node.tail same
    obtain ⟨remaining, empty, exitEq⟩ := loopExit_prefix continue_ skipped [] plain rest
      (by simpa only [List.append_nil, tailEq] using tail)
    have remainingEq : remaining = [] := List.map_eq_nil_iff.mp empty
    rw [exitEq, remainingEq] at exited
    cases exited
  · obtain ⟨parentTail, includes⟩ := parentAt.subtree [] []
    let parent : ControlContext.Node := ⟨outer, .statement (.while prep condition ann body), parentTail⟩
    have parentMember : parent ∈ ControlContext.function fn := by
      apply List.mem_append_left
      apply includes
      exact source_root_mem _ _ _
    obtain ⟨skipped, plain, hm⟩ := inside.source (outer++[3]) (.loopNext prep condition ann body::parentTail)
    have jumpMember : (⟨source.path, .statement jump,
        skipped ++ .loopNext prep condition ann body::parentTail⟩ : ControlContext.Node) ∈ ControlContext.function fn := by
      apply List.mem_append_left
      apply includes
      have hm' : (⟨source.path, .statement jump,
          skipped ++ .loopNext prep condition ann body::parentTail⟩ : ControlContext.Node) ∈
          ControlContext.statement (outer++[3]) (.loopNext prep condition ann body::parentTail) body := by
        simpa only [path, List.append_assoc] using hm
      simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.nil_append,
        hm', true_or, or_true]
    have same : (⟨source.path, .statement jump,
        skipped ++ .loopNext prep condition ann body::parentTail⟩ : ControlContext.Node) = source := by
      apply source_node_unique fn jumpMember member
      simp only [sourceKey, point]
    exact ⟨parent, parentMember, prep, condition, ann, body, inner, skipped,
      rfl, inside, path, plain, (congrArg ControlContext.Node.tail same).symm⟩

theorem loopExit_destination (continue_ : Bool) (skipped tail : List ControlPoint)
    (plain : ∀ point ∈ skipped, Plain point) (prep body : Stmt) (condition : Expr) (ann : LoopAnn)
    (tasks destination : List Task)
    (points : tasks.map ControlContext.point = skipped ++ .loopNext prep condition ann body::tail)
    (exited : loopExit continue_ tasks = .ok destination) :
    ∃ rank rest, rest.map ControlContext.point = tail ∧
      destination = if continue_ then .loopHead prep condition ann body (some rank)::rest
        else .loopBreak ann::rest := by
  obtain ⟨remaining, matchMarker, exitEq⟩ := loopExit_prefix continue_ skipped _ plain tasks points
  rw [exitEq] at exited
  cases remaining with
  | nil => cases matchMarker
  | cons task rest =>
    have eqs := List.cons.inj matchMarker
    cases task with
    | loopNext prep' condition' ann' body' rank =>
      rcases ControlPoint.loopNext.inj eqs.1 with ⟨rfl, rfl, rfl, rfl⟩
      exact ⟨rank, rest, eqs.2, (Except.ok.inj exited).symm⟩
    | stmt _ | branch _ _ _ | loopHead _ _ _ _ _ | loopTest _ _ _ _ _ | loopBreak _ =>
      cases eqs.1

#print axioms jump_origin
#print axioms OutsideAt.source
#print axioms loopExit_prefix
#print axioms loop_parent
#print axioms loopExit_destination
end Validator.Lower.FragmentV1.Simulation.Statements.Jumps
