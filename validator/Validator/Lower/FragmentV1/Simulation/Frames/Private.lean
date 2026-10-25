import Validator.Lower.FragmentV1.Simulation.Frames.Support
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[inferred] The independently checked recipe rejects forwarding the private
arena. Propagate that syntactic fact through structural lowering so a frame
push cannot disguise a .frames buffer under a formal parameter name.
-- @ref LLP 0002.003#34-producers — private-buffer exclusion follows from the syntactic certificate.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

def PrivateCalls (p : Program) : Stmt → Prop
  | .seq first second => PrivateCalls p first ∧ PrivateCalls p second
  | .ite prep _ yes no => PrivateCalls p prep ∧ PrivateCalls p yes ∧ PrivateCalls p no
  | .while prep _ _ body => PrivateCalls p prep ∧ PrivateCalls p body
  | .call _ _ args _ => NoPrivateArgs p args
  | _ => True

theorem statement_privateCalls (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt)
    (run : BuildRuns (statement ctx path exits continuation stmt)) : PrivateCalls ctx.program stmt := by
  induction stmt generalizing path exits continuation
  case seq first second firstIH secondIH =>
    rw [statement.eq_def] at run
    obtain ⟨start, h1⟩ := buildRuns_tail run
    obtain ⟨finish, h2⟩ := buildRuns_tail h1
    obtain ⟨_, h3⟩ := buildRuns_tail h2
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    have firstRun := buildRuns_head h4
    obtain ⟨_, h5⟩ := buildRuns_tail h4
    exact ⟨firstIH _ _ _ firstRun, secondIH _ _ _ (buildRuns_head h5)⟩
  case ite prep condition yes no prepIH yesIH noIH =>
    rw [statement.eq_def] at run
    obtain ⟨start, h1⟩ := buildRuns_tail run
    obtain ⟨finish, h2⟩ := buildRuns_tail h1
    obtain ⟨_, h3⟩ := buildRuns_tail h2
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    obtain ⟨branch, h5⟩ := buildRuns_tail h4
    obtain ⟨otherwise, h6⟩ := buildRuns_tail h5
    obtain ⟨join, h7⟩ := buildRuns_tail h6
    have prepRun := buildRuns_head h7
    obtain ⟨_, h8⟩ := buildRuns_tail h7
    obtain ⟨_, h9⟩ := buildRuns_tail h8
    obtain ⟨_, h10⟩ := buildRuns_tail h9
    obtain ⟨_, h11⟩ := buildRuns_tail h10
    obtain ⟨_, h12⟩ := buildRuns_tail h11
    have yesRun := buildRuns_head h12
    obtain ⟨_, h13⟩ := buildRuns_tail h12
    obtain ⟨_, h14⟩ := buildRuns_tail h13
    obtain ⟨_, h15⟩ := buildRuns_tail h14
    exact ⟨prepIH _ _ _ prepRun, yesIH _ _ _ yesRun, noIH _ _ _ (buildRuns_head h15)⟩
  case «while» prep condition annotation body prepIH bodyIH =>
    rw [statement.eq_def] at run
    obtain ⟨start, h1⟩ := buildRuns_tail run
    obtain ⟨finish, h2⟩ := buildRuns_tail h1
    obtain ⟨_, h3⟩ := buildRuns_tail h2
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    obtain ⟨head, h5⟩ := buildRuns_tail h4
    obtain ⟨test, h6⟩ := buildRuns_tail h5
    obtain ⟨next, h7⟩ := buildRuns_tail h6
    obtain ⟨break_, h8⟩ := buildRuns_tail h7
    obtain ⟨bodyLabel, h9⟩ := buildRuns_tail h8
    obtain ⟨_, h10⟩ := buildRuns_tail h9
    obtain ⟨_, h11⟩ := buildRuns_tail h10
    have prepRun := buildRuns_head h11
    obtain ⟨_, h12⟩ := buildRuns_tail h11
    obtain ⟨_, h13⟩ := buildRuns_tail h12
    obtain ⟨_, h14⟩ := buildRuns_tail h13
    obtain ⟨_, h15⟩ := buildRuns_tail h14
    obtain ⟨_, h16⟩ := buildRuns_tail h15
    obtain ⟨_, h17⟩ := buildRuns_tail h16
    exact ⟨prepIH _ _ _ prepRun, bodyIH _ _ _ (buildRuns_head h17)⟩
  case call destinations callee args site =>
    rw [statement.eq_def] at run
    obtain ⟨start, h1⟩ := buildRuns_tail run
    obtain ⟨finish, h2⟩ := buildRuns_tail h1
    obtain ⟨_, h3⟩ := buildRuns_tail h2
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    exact call_not_private ctx path continuation destinations callee args (buildRuns_head h4)
  all_goals trivial

theorem lowerFunction_privateCalls (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState)
    (h : lowerFunctionState p allocation fn fresh = .ok output) : PrivateCalls p fn.body := by
  have run : BuildRuns (lowerFunction p allocation fn) := by
    cases hr : (lowerFunction p allocation fn).run {fresh} with
    | error message => simp [lowerFunctionState, hr, bind, Except.bind] at h
    | ok pair => exact ⟨{fresh}, pair.1, pair.2, hr⟩
  unfold lowerFunction at run
  obtain ⟨frame, _, h1⟩ := buildRuns_lift run
  obtain ⟨types, _, h2⟩ := buildRuns_lift h1
  obtain ⟨_, h3⟩ := buildRuns_tail h2
  cases entry : (fn.name == p.entry.function) <;> simp only [entry, ↓reduceIte] at h3
  all_goals
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    obtain ⟨_, h5⟩ := buildRuns_tail h4
    obtain ⟨_, h6⟩ := buildRuns_tail h5
    obtain ⟨_, h7⟩ := buildRuns_tail h6
    exact statement_privateCalls _ [] _ .endFunction fn.body (buildRuns_head h7)

theorem structural_private (p : Program) (statement : Stmt) (supported : PrivateCalls p statement)
    (path : List Nat) (tail : List ControlPoint) (node : ControlContext.Node)
    (member : node ∈ ControlContext.statement path tail statement)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site)
    (call : node.source = .statement (.call destinations callee args site)) : NoPrivateArgs p args := by
  induction statement generalizing path tail with
  | seq first second firstIH secondIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append] at member
    rcases member with rfl | hfirst | hsecond
    · cases call
    · exact firstIH supported.1 _ _ hfirst
    · exact secondIH supported.2 _ _ hsecond
  | ite prep condition yes no prepIH yesIH noIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false] at member
    rcases member with rfl | ((hprep | rfl) | hyes) | hno
    · cases call
    · exact prepIH supported.1 _ _ hprep
    · cases call
    · exact yesIH supported.2.1 _ _ hyes
    · exact noIH supported.2.2 _ _ hno
  | «while» prep condition annotation body prepIH bodyIH =>
    simp only [ControlContext.statement, List.mem_cons, List.mem_append, List.not_mem_nil, or_false] at member
    rcases member with rfl | (((rfl | hprep) | rfl) | hbody) | (rfl | rfl)
    · cases call
    · cases call
    · exact prepIH supported.1 _ _ hprep
    · cases call
    · exact bodyIH supported.2 _ _ hbody
    · cases call
    · cases call
  | call dst name actuals location =>
    have same : node = ⟨path, .statement (.call dst name actuals location), tail⟩ := by
      simpa only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] using member
    rw [same] at call
    cases call
    exact supported
  | skip | assign | guard | fact | invariant | checkAccess | loadLane | storeLane |
      load | store | ret | breakLoop | continueLoop =>
    all_goals
      simp only [ControlContext.statement, List.mem_cons, List.not_mem_nil, or_false] at member
      subst node
      cases call

theorem current_call_not_private (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (destinations : List Name) (callee : Name)
    (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations callee args site) :: tail) : NoPrivateArgs p args := by
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := static_resolution p candidate image static
  obtain ⟨fn, lookup, source, member, _, _, _, _, _, matched, _⟩ := related.completeControl
  have head := source.head_matches ir.todo matched
  rw [todo] at head
  have call : source.source = .statement (.call destinations callee args site) := by
    cases hs : source.source <;> simp [hs, ControlPoint.matches] at head
    exact congrArg ControlPoint.statement head
  obtain ⟨fresh, output, _, _, function, _⟩ := lowerProgram_member lowered lookup
  have supported := lowerFunction_privateCalls p candidate fn fresh output function
  rcases List.mem_append.mp member with body | finish
  · exact structural_private p fn.body supported [] [] source body destinations callee args site call
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same] at call
    cases call

#print axioms statement_privateCalls
#print axioms current_call_not_private

end Validator.Lower.FragmentV1.Simulation.Frames
