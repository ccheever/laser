import S6.SurfaceReplayValues

-- @ref LLP 0002.003#4-sequence-gates-and-cost — compositional loop prefixes keep the previous measure and all permissions.
namespace S6.Surface
open Validator.Showcase.FragmentV1
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

def PureClauses (layouts : List Layout) (p : Program) (c : Context) (inv : List Expr) : Prop :=
  ∀ clause ∈ inv, PureValue layouts p c clause (.bool true)

def LoopReplay (layouts : List Layout) (p : Program) (e : Expr) (inv : List Expr) (rank : Expr)
    (body rest : List Stmt) (previous : Option Int) (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∀ readonly, TemplateWritable readonly → ∀ suffix,
    ∃ afterReadonly, TemplateWritable afterReadonly ∧
      ∀ out final, ResumePath layouts p suffix flow ⟨t,[],afterReadonly⟩ out final →
        LoopTestPath layouts p e inv rank body (rest ++ suffix) previous ⟨c,[],readonly⟩ out final

/-- Completion of a whole function or suffix, where a final tail expression is
not itself a statement prefix to which another source statement may be appended. -/
def TemplateCompletion (layouts : List Layout) (p : Program) (ss : List Stmt)
    (c : Context) (flow : Flow) (t : Context) : Prop :=
  ∀ readonly, TemplateWritable readonly → ∃ afterReadonly, TemplateWritable afterReadonly ∧
    BodyPath layouts p ss ⟨c,[],readonly⟩ flow ⟨t,[],afterReadonly⟩

theorem TemplateReplay.prepend_completion (first : TemplateReplay layouts p pre c .normal middle)
    (last : TemplateCompletion layouts p suffix middle flow final) :
    TemplateCompletion layouts p (pre ++ suffix) c flow final := by
  intro readonly safe
  obtain ⟨middleReadonly,middleSafe,path⟩ := first readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,lastPath⟩ := last middleReadonly middleSafe
  exact ⟨afterReadonly,afterSafe,by simpa only [List.append_nil] using path flow _ lastPath⟩

namespace LoopReplay

theorem stop (test : PureValue layouts p c e (.bool false))
    (tail : TemplateReplay layouts p rest c flow final) :
    LoopReplay layouts p e inv rank body rest previous c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := tail readonly safe suffix
  exact ⟨afterReadonly,afterSafe,fun out last resume => LoopTestPath.stop (test readonly) (path out last resume)⟩

theorem next (test : PureValue layouts p c e (.bool true))
    (measure : PureValue layouts p c rank value) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : TemplateReplay layouts p body c mode middle)
    (back : mode = .normal ∨ mode = .continueLoop)
    (invariants : PureClauses layouts p middle inv)
    (tail : LoopReplay layouts p e inv rank body rest (some current) middle flow final) :
    LoopReplay layouts p e inv rank body rest previous c flow final := by
  intro readonly safe suffix
  obtain ⟨bodyReadonly,bodySafe,bodyPath⟩ := bodyRun.to_path safe
  obtain ⟨afterReadonly,afterSafe,path⟩ := tail bodyReadonly bodySafe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  exact LoopTestPath.next (test readonly) (measure readonly) integer valid bodyPath back
    (fun clause member => invariants clause member bodyReadonly) (path out last resume)

theorem return_ (test : PureValue layouts p c e (.bool true))
    (measure : PureValue layouts p c rank value) (integer : value.asInt = .ok current)
    (valid : (current < 0 || previous.any (fun old => current >= old)) = false)
    (bodyRun : TemplateReplay layouts p body c (.returned result) final) :
    LoopReplay layouts p e inv rank body rest previous c (.returned result) final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,bodyPath⟩ := bodyRun.to_path safe
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  obtain ⟨rfl,rfl⟩ := resume
  exact LoopTestPath.return_ (test readonly) (measure readonly) integer valid bodyPath

end LoopReplay

namespace TemplateReplay

theorem annotatedLoop (invariants : PureClauses layouts p c inv)
    (run : LoopReplay layouts p e inv rank body rest none c flow final) :
    TemplateReplay layouts p (.annotatedLoop e inv rank body :: rest) c flow final := by
  intro readonly safe suffix
  obtain ⟨afterReadonly,afterSafe,path⟩ := run readonly safe suffix
  refine ⟨afterReadonly,afterSafe,?_⟩
  intro out last resume
  exact BodyPath.annotatedLoop (fun clause member => invariants clause member readonly) (path out last resume)

end TemplateReplay
end S6.Surface
