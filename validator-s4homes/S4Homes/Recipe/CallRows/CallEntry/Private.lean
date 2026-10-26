import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Static

/-!
[observed] Port of S3's private-actual exclusion is syntax-only. Its builder inversion
is instantiated with S4's executable builder; the zero loop is absent.
-- @ref LLP 0002.003#118-s4-the-route — retain the private-buffer boundary through configured calls.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames (NoPrivateArg NoPrivateArgs PrivateCalls structural_private)
set_option backward.isDefEq.respectTransparency false

def BuildRuns (action : Build α) : Prop := ∃ input value output, action.run input = .ok (value, output)

theorem buildRuns_bind {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : BuildRuns action ∧ ∃ value, BuildRuns (next value) := by
  obtain ⟨input, result, output, h⟩ := h
  rw [StateT.run_bind] at h
  cases first : action.run input with
  | error message => simp [first, bind, Except.bind] at h
  | ok pair =>
    rcases pair with ⟨value, state⟩
    have last : (next value).run state = .ok (result, output) := by
      simpa [first, bind, Except.bind] using h
    exact ⟨⟨input, value, state, first⟩, value, state, result, output, last⟩

theorem buildRuns_head {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : BuildRuns action := (buildRuns_bind h).1

theorem buildRuns_tail {action : Build α} {next : α → Build β}
    (h : BuildRuns (action >>= next)) : ∃ value, BuildRuns (next value) := (buildRuns_bind h).2

theorem buildRuns_lift {action : LowerM α} {next : α → Build β}
    (h : BuildRuns (monadLift action >>= next)) : ∃ value, action = .ok value ∧ BuildRuns (next value) := by
  cases action with
  | error message => obtain ⟨_, _, _, h⟩ := h; cases h
  | ok value => exact ⟨value, rfl, h⟩

theorem not_buildRuns_error (error : CompileError) : ¬ BuildRuns (throw error : Build α) := by
  rintro ⟨_, _, _, h⟩
  cases h

theorem foldlM_member_runs (xs : List α) (f : β → α → Build β) (initial : β)
    (h : BuildRuns (xs.foldlM f initial)) (x : α) (member : x ∈ xs) :
    ∃ acc, BuildRuns (f acc x) := by
  induction xs generalizing initial with
  | nil => cases member
  | cons first xs ih =>
    have split := buildRuns_bind h
    rcases List.mem_cons.mp member with rfl | tail
    · exact ⟨initial, split.1⟩
    · obtain ⟨middle, rest⟩ := split.2
      exact ih middle rest tail

theorem forList_member_runs (xs : List α) (action : α → Build Unit)
    (h : BuildRuns (do for x in xs do action x)) (x : α) (member : x ∈ xs) : BuildRuns (action x) := by
  have loop : BuildRuns (xs.foldlM (fun (_ : Unit) x => action x) ()) := by
    simpa using h
  obtain ⟨acc, executed⟩ := foldlM_member_runs xs (fun (_ : Unit) x => action x) () loop x member
  exact executed

theorem bufferPart_not_private (ctx : Context) (name : Name) (length : Bool) (dst : Arm64.Reg)
    (h : BuildRuns (bufferPart ctx name length dst)) : name ≠ ctx.program.entry.frameArea := by
  intro same
  have failed : bufferPart ctx name length dst = throw (.unsupported "executable access to private frame arena") := by
    simp only [bufferPart, same, beq_self_eq_true, ite_true]
    funext input
    rfl
  rw [failed] at h
  exact not_buildRuns_error _ h

theorem prepareArgument_not_private (ctx : Context) (callee : FunctionFrame) (param : Param)
    (arg : CallArg) (h : BuildRuns (recipePrepareArgument ctx callee param arg)) : NoPrivateArg ctx.program arg := by
  cases param <;> cases arg <;> try trivial
  all_goals try exact False.elim (not_buildRuns_error _ h)
  case buffer.buffer spec actual =>
    unfold recipePrepareArgument at h
    obtain ⟨target, _, tail⟩ := buildRuns_lift h
    exact bufferPart_not_private ctx actual false 0 (buildRuns_head tail)

theorem call_not_private (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (h : BuildRuns (recipeCall ctx path continuation destinations callee args)) :
    NoPrivateArgs ctx.program args := by
  unfold recipeCall at h
  obtain ⟨fn, _, tail⟩ := buildRuns_lift h
  obtain ⟨frame, _, tail⟩ := buildRuns_lift tail
  cases arity : (fn.params.length != args.length || destinations.length != frame.results.length) with
  | true =>
    have tail : BuildRuns (throw (.invalidProgram "call arity") : Build Unit) := by
      exact buildRuns_head (by simpa only [arity, ite_true] using tail)
    exact False.elim (not_buildRuns_error _ tail)
  | false =>
    have lengths : args.length ≤ fn.params.length := by
      have eq := (Bool.or_eq_false_iff.mp arity).1
      have eq : fn.params.length = args.length := by simpa using eq
      omega
    simp only [arity, Bool.false_eq_true, ite_false] at tail
    obtain ⟨_, tail⟩ := buildRuns_tail tail
    have loop := buildRuns_head tail
    intro arg member
    have inZip : arg ∈ (fn.params.zip args).map Prod.snd := by
      rw [List.map_snd_zip lengths]
      exact member
    obtain ⟨pair, pairMember, pairEq⟩ := List.mem_map.mp inZip
    rcases pair with ⟨param, actual⟩
    subst arg
    have prepared : BuildRuns (recipePrepareArgument ctx frame param actual) :=
      forList_member_runs (fn.params.zip args) (fun pair => recipePrepareArgument ctx frame pair.1 pair.2)
        (by simpa using loop) (param, actual) pairMember
    exact prepareArgument_not_private ctx frame param actual prepared
theorem statement_privateCalls (ctx : Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt)
    (run : BuildRuns (recipeStatement ctx path exits continuation stmt)) : PrivateCalls ctx.program stmt := by
  induction stmt generalizing path exits continuation
  case seq first second firstIH secondIH =>
    rw [recipeStatement.eq_def] at run
    obtain ⟨start, h1⟩ := buildRuns_tail run
    obtain ⟨finish, h2⟩ := buildRuns_tail h1
    obtain ⟨_, h3⟩ := buildRuns_tail h2
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    have firstRun := buildRuns_head h4
    obtain ⟨_, h5⟩ := buildRuns_tail h4
    exact ⟨firstIH _ _ _ firstRun, secondIH _ _ _ (buildRuns_head h5)⟩
  case ite prep condition yes no prepIH yesIH noIH =>
    rw [recipeStatement.eq_def] at run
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
    rw [recipeStatement.eq_def] at run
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
    rw [recipeStatement.eq_def] at run
    obtain ⟨start, h1⟩ := buildRuns_tail run
    obtain ⟨finish, h2⟩ := buildRuns_tail h1
    obtain ⟨_, h3⟩ := buildRuns_tail h2
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    exact call_not_private ctx path continuation destinations callee args (buildRuns_head h4)
  all_goals trivial
theorem lowerFunction_privateCalls (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (fresh : Nat) (output : BuildState)
    (h : recipeFunctionState atomicWide p allocation fn fresh = .ok output) : PrivateCalls p fn.body := by
  have run : BuildRuns (recipeFunction atomicWide p allocation fn) := by
    cases hr : (recipeFunction atomicWide p allocation fn).run {fresh} with
    | error message => simp [recipeFunctionState, hr, bind, Except.bind] at h
    | ok pair => exact ⟨{fresh}, pair.1, pair.2, hr⟩
  unfold recipeFunction at run
  obtain ⟨frame, _, h1⟩ := buildRuns_lift run
  obtain ⟨types, _, h2⟩ := buildRuns_lift h1
  obtain ⟨_, h3⟩ := buildRuns_tail h2
  cases entry : (fn.name == p.entry.function) <;>
    simp only [entry, atomicWide, literalWide, nozeroWide, Bool.not_true, Bool.false_eq_true, ite_true, ite_false] at h3
  all_goals
    obtain ⟨_, h4⟩ := buildRuns_tail h3
    obtain ⟨_, h5⟩ := buildRuns_tail h4
    exact statement_privateCalls _ [] _ .endFunction fn.body (buildRuns_head h5)

theorem current_call_not_private (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (destinations : List Name) (callee : Name)
    (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations callee args site) :: tail) : NoPrivateArgs p args := by
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := static_resolution static
  obtain ⟨fn, lookup, source, member, _, _, _, _, _, matched, _⟩ := related.completeControl
  have head := source.head_matches ir.todo matched
  rw [todo] at head
  have recipeCall : source.source = .statement (.call destinations callee args site) := by
    cases hs : source.source <;> simp [hs, ControlPoint.matches] at head
    exact congrArg ControlPoint.statement head
  obtain ⟨fresh, output, _, _, function, _⟩ := recipeProgram_member lowered lookup
  have supported := lowerFunction_privateCalls p image.allocation fn fresh output function
  rcases List.mem_append.mp member with body | finish
  · exact structural_private p fn.body supported [] [] source body destinations callee args site recipeCall
  · have same : source = ⟨[], .endFunction, []⟩ := List.mem_singleton.mp finish
    rw [same] at recipeCall
    cases recipeCall

#print axioms current_call_not_private
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
