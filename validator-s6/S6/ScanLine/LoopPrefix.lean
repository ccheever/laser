import S6.ScanLine.Prefix

/-!
[inferred] Actual-scope loop prefixes retain the caller's suffix on normal and
break exits; returns bypass it. The constructors replay the exact annotations.
-- @ref LLP 0002.003.001#8-the-s6-pilot — one continuation rule for all scan loops.
-/
namespace S6.ScanLine
open Validator.Showcase.FragmentV1 S6.Surface

def LoopPrefix (layouts : List Layout) (p : Surface.Program) (condition : Surface.Expr)
    (inv : List Surface.Expr) (rank : Surface.Expr) (body : List Surface.Stmt)
    (previous : Option Int) (s : Scope) (flow : Surface.Flow) (t : Scope) : Prop :=
  ∀ suffix out final, ResumePath layouts p suffix flow t out final →
    LoopTestPath layouts p condition inv rank body suffix previous s out final

namespace LoopPrefix

theorem stop (test : ExprPath layouts p e s (.bool false) s) :
    LoopPrefix layouts p e inv rank body previous s .normal s := by
  intro suffix out final rest
  exact LoopTestPath.stop test rest

theorem next (test : ExprPath layouts p e s (.bool true) s)
    (measure : ExprPath layouts p rank s value s) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : BodyPath layouts p body s mode middle)
    (back : mode = .normal ∨ mode = .continueLoop)
    (invariants : ClausesHold layouts p inv middle)
    (tail : LoopPrefix layouts p e inv rank body (some current) middle flow final) :
    LoopPrefix layouts p e inv rank body previous s flow final := by
  intro suffix out last rest
  exact LoopTestPath.next test measure integer valid bodyRun back invariants (tail suffix out last rest)

theorem break_ (test : ExprPath layouts p e s (.bool true) s)
    (measure : ExprPath layouts p rank s value s) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : BodyPath layouts p body s .breakLoop middle)
    (invariants : ClausesHold layouts p inv middle) :
    LoopPrefix layouts p e inv rank body previous s .normal middle := by
  intro suffix out final rest
  exact LoopTestPath.break_ test measure integer valid bodyRun invariants rest

theorem return_ (test : ExprPath layouts p e s (.bool true) s)
    (measure : ExprPath layouts p rank s value s) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : BodyPath layouts p body s (.returned result) final) :
    LoopPrefix layouts p e inv rank body previous s (.returned result) final := by
  intro suffix out last rest
  obtain ⟨rfl,rfl⟩ := rest
  exact LoopTestPath.return_ test measure integer valid bodyRun

end LoopPrefix

theorem Prefix.annotatedLoop (invariants : ClausesHold layouts p inv s)
    (run : LoopPrefix layouts p condition inv rank body none s flow final) :
    Prefix layouts p [.annotatedLoop condition inv rank body] s flow final := by
  intro suffix out last rest
  exact BodyPath.annotatedLoop invariants (run suffix out last rest)

end S6.ScanLine
