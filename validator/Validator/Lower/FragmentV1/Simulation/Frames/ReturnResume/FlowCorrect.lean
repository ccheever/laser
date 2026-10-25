import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.FlowCall

/-!
[inferred] Structural induction for the purely administrative control after
a returned call. The induction hypotheses are builder facts, not statement
execution summaries.
-- @ref LLP 0002.003#34-producers — prove normal return routes through structured syntax.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def FlowCorrect {p : Program} {image : Image} (spec : SyntaxImage p image) (ctx : Context) (stmt : Stmt) : Prop :=
  ∀ path tail exits source destinations name args location,
    source ∈ ControlContext.statement path tail stmt →
    source.source = .statement (.call destinations name args location) →
    ∀ slice : FlowSlice spec (Certificate.statement ctx path exits (tail.headD .endFunction) stmt),
    (∀ node ∈ ControlContext.statement path tail stmt, node ∈ ControlContext.function ctx.fn) →
    FlowTarget p image ctx.fn tail slice.finish → ResumeRoute p image ctx source destinations name

theorem flow_seq {p : Program} {image : Image} {spec : SyntaxImage p image} {ctx : Context}
    (first second : Stmt) (firstIH : FlowCorrect spec ctx first) (secondIH : FlowCorrect spec ctx second) :
    FlowCorrect spec ctx (.seq first second) := by
  intro path tail exits source destinations name args location member call slice cover target
  have expanded : Certificate.statement ctx path exits (tail.headD .endFunction) (.seq first second) =
      headed ctx path (.statement (.seq first second)) exits (fun _ finish => do
        Certificate.statement ctx (path++[0]) exits (.statement second) first
        Certificate.statement ctx (path++[1]) exits (tail.headD .endFunction) second
        mark finish) := by rw [Certificate.statement.eq_def]; rfl
  obtain ⟨start, finish, body, bodyStart, bodyEnd, _, _⟩ :=
    (slice.castAction expanded).header ctx path (.statement (.seq first second)) exits _ (by
      intro _ _
      exact tail_bind _ _ (tail_statement _ _ _ _ _) (fun _ =>
        tail_bind _ _ (tail_statement _ _ _ _ _) (fun _ => tail_emit _)))
  obtain ⟨firstSlice, rest, firstStart, firstNext, restEnd⟩ := body.split (fun _ =>
    tail_bind _ _ (tail_statement _ _ _ _ _) (fun _ => tail_emit _))
  obtain ⟨secondSlice, marked, secondStart, secondNext, markEnd⟩ := rest.split (fun _ => tail_emit _)
  have markFacts := marked.mark finish
  have bodyEnd : body.finish = slice.finish := bodyEnd
  have adjacent : firstSlice.finish = secondSlice.start := firstNext.trans secondStart.symm
  have secondEnd : secondSlice.finish = slice.finish := by omega
  have firstCover : ∀ node ∈ ControlContext.statement (path++[0]) (.statement second :: tail) first,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append]
    exact Or.inr (Or.inl member)
  have secondCover : ∀ node ∈ ControlContext.statement (path++[1]) tail second,
      node ∈ ControlContext.function ctx.fn := by
    intro node member
    apply cover node
    simp only [ControlContext.statement, List.mem_cons, List.mem_append]
    exact Or.inr (Or.inr member)
  simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
  rcases member with rfl | left | right
  · cases call
  · apply firstIH _ _ exits source destinations name args location left call firstSlice firstCover
    rw [adjacent]
    exact FlowTarget.statement_start ctx (path++[1]) tail exits (tail.headD .endFunction) second
      (secondCover _ (statement_root_member second _ _)) secondSlice
  · exact secondIH _ _ exits source destinations name args location right call secondSlice secondCover
      (by simpa only [secondEnd] using target)

theorem flow_call (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (spec : SyntaxImage p image) (ir : Config) (ctx : Context)
    (context : ContextAt p image ir ctx) (destinations : List Name) (name : Name) (args : List CallArg) (location : Site) :
    FlowCorrect spec ctx (.call destinations name args location) := by
  intro path tail exits source actualDest actualName actualArgs actualLocation member call slice _ target
  have same : source = ⟨path, .statement (.call destinations name args location), tail⟩ := by
    simpa only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] using member
  rw [same] at call ⊢
  cases call
  exact call_slice_resume_route p candidate image static spec ir ctx context path tail exits destinations name args location slice target

#print axioms flow_seq
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
