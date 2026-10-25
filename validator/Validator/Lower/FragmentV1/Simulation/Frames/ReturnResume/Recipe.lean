import Validator.Lower.FragmentV1.Simulation.Frames.EgressSlice
import Validator.Lower.FragmentV1.Simulation.Frames.Support
import Validator.Lower.FragmentV1.Simulation.Frames.Results
import Validator.Lower.FragmentV1.Simulation.Expressions.Context

/-!
[inferred] Recover the complete reload/copy suffix of a successful call
builder. Every destination lookup is checked, and the untruncated arity is
retained separately from the instruction list.
-- @ref LLP 0002.003#34-producers — derive resume recipes from successful construction rather than execution assumptions.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

def resumeHome (ctx : Context) (name : Name) : Home :=
  match contextHome ctx name with
  | .ok home => home
  | .error _ => ⟨name, .bool, 0, false, none⟩

def resultCopyAction (ctx : Context) (callee : FunctionFrame) (pair : Name × Nat) : Build Unit := do
  slot true 0 callee pair.2
  writeHome ctx.frame (← contextHome ctx pair.1) 0

def resultCopyCode (ctx : Context) (callee : FunctionFrame) (pair : Name × Nat) : List Arm64.Instr :=
  copyResult (callee.offset + pair.2) ctx.frame (resumeHome ctx pair.1)

def resumeCode (ctx : Context) (callee : FunctionFrame) (destinations : List Name) : List Arm64.Instr :=
  registerCode ctx.frame true ctx.frame.homes ++
    (destinations.zip callee.results).flatMap (resultCopyCode ctx callee)

theorem resultCopy_lookup (ctx : Context) (callee : FunctionFrame) (pair : Name × Nat)
    (run : BuildRuns (resultCopyAction ctx callee pair)) :
    contextHome ctx pair.1 = .ok (resumeHome ctx pair.1) := by
  unfold resultCopyAction at run
  obtain ⟨_, tail⟩ := buildRuns_tail run
  obtain ⟨home, lookup, _⟩ := buildRuns_lift tail
  simp only [resumeHome, lookup]

theorem resultCopyAction_recipe (ctx : Context) (callee : FunctionFrame) (pair : Name × Nat)
    (lookup : contextHome ctx pair.1 = .ok (resumeHome ctx pair.1))
    (scalar : (resumeHome ctx pair.1).ty ≠ .lane128) :
    ActionCode (resultCopyAction ctx callee pair) (resultCopyCode ctx callee pair) := by
  have same : resultCopyAction ctx callee pair =
      (do Certificate.memoryAt true .x 0 6 (callee.offset + pair.2)
          Certificate.writeHome ctx.frame (resumeHome ctx pair.1) 0) := by
    simp only [resultCopyAction, lookup, Certificate.slot]
    rfl
  rw [same]
  exact copyResult_recipe _ _ _ scalar

theorem resultCopies_recipe (ctx : Context) (callee : FunctionFrame) (pairs : List (Name × Nat))
    (run : BuildRuns (do for pair in pairs do resultCopyAction ctx callee pair))
    (scalar : ∀ name home, contextHome ctx name = .ok home → home.ty ≠ .lane128) :
    ActionCode (do for pair in pairs do resultCopyAction ctx callee pair)
      (pairs.flatMap (resultCopyCode ctx callee)) := by
  apply action_forList
  intro pair member
  have lookup := resultCopy_lookup ctx callee pair
    (forList_member_runs pairs (resultCopyAction ctx callee) run pair member)
  exact resultCopyAction_recipe ctx callee pair lookup (scalar pair.1 _ lookup)

theorem context_home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (ctx : Context)
    (context : ContextAt p image ir ctx) (name : Name) (home : Home)
    (lookup : contextHome ctx name = .ok home) : home.ty ≠ .lane128 :=
  home_scalar p candidate image static ctx.frame context.2.2.2.2.1 home
    (Expressions.contextHome_member p image ir ctx context name home lookup).1

/-- The returned label immediately precedes the exact reload and all copies.
The prefix is syntax emitted before that label, including the linked branch. -/
theorem call_return_recipe (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg)
    (input output : BuildState)
    (run : (Certificate.call ctx path continuation destinations name args).run input = .ok ((), output))
    (scalar : ∀ name home, contextHome ctx name = .ok home → home.ty ≠ .lane128) :
    ∃ calleeFn callee label previous,
      fromIR (ctx.program.function name) = .ok calleeFn ∧
      requireSome (ctx.allocation.frames.find? (·.function == name)) ("missing callee: " ++ name) = .ok callee ∧
      calleeFn.params.length = args.length ∧ destinations.length = callee.results.length ∧
      output.items.reverse = previous ++ .label label :: (resumeCode ctx callee destinations).map Item.instruction ∧
      (⟨ctx.fn.name, name, path, label, continuation⟩ : SymbolicCall) ∈ output.calls ∧
      (∀ pair ∈ destinations.zip callee.results,
        contextHome ctx pair.1 = .ok (resumeHome ctx pair.1)) := by
  unfold Certificate.call at run
  obtain ⟨fn, lookupFn, h1⟩ := run_lift_ok _ _ _ _ run
  obtain ⟨callee, lookupFrame, h2⟩ := run_lift_ok _ _ _ _ h1
  cases arity : (fn.params.length != args.length || destinations.length != callee.results.length) with
  | true => simp only [arity, ite_true] at h2; cases h2
  | false =>
    have lengths := Bool.or_eq_false_iff.mp arity
    have argsLength : fn.params.length = args.length := by simpa using lengths.1
    have dstLength : destinations.length = callee.results.length := by simpa using lengths.2
    simp only [arity, Bool.false_eq_true, ite_false] at h2
    obtain ⟨_, s3, _, h3⟩ := run_bind_ok h2
    obtain ⟨_, s4, _, h4⟩ := run_bind_ok h3
    obtain ⟨_, s5, _, h5⟩ := run_bind_ok h4
    obtain ⟨label, s6, _, h6⟩ := run_bind_ok h5
    obtain ⟨_, s7, marked, h7⟩ := run_bind_ok h6
    obtain ⟨_, s8, recorded, h8⟩ := run_bind_ok h7
    obtain ⟨_, s9, reloaded, copies⟩ := run_bind_ok h8
    have copies' : (do
        for pair in destinations.zip callee.results do resultCopyAction ctx callee pair).run s9 =
        .ok ((), output) := by
      simpa only [resultCopyAction, bind_assoc] using copies
    have copiesRun : BuildRuns (do
        for pair in destinations.zip callee.results do resultCopyAction ctx callee pair) :=
      ⟨s9, (), output, copies'⟩
    have copiesCode := resultCopies_recipe ctx callee _ copiesRun scalar
    have last := copiesCode s9
    have outputEq : output = {s9 with items :=
        ((destinations.zip callee.results).flatMap (resultCopyCode ctx callee)).reverse.map Item.instruction ++ s9.items} :=
      (congrArg Prod.snd (Except.ok.inj (last.symm.trans copies'))).symm
    have reloadEq := registerCode_recipe ctx.frame true s8
    have s9Eq : s9 = {s8 with items := (registerCode ctx.frame true ctx.frame.homes).reverse.map Item.instruction ++ s8.items} :=
      (congrArg Prod.snd (Except.ok.inj (reloadEq.symm.trans reloaded))).symm
    have s8Eq : s8 = {s7 with calls := ⟨ctx.fn.name, name, path, label, continuation⟩ :: s7.calls} :=
      (congrArg Prod.snd (Except.ok.inj recorded)).symm
    have s7Eq : s7 = {s6 with items := .label label :: s6.items} :=
      (congrArg Prod.snd (Except.ok.inj marked)).symm
    refine ⟨fn, callee, label, s6.items.reverse, lookupFn, lookupFrame,
      argsLength, dstLength, ?_, ?_, ?_⟩
    · rw [outputEq, s9Eq, s8Eq, s7Eq]
      simp only [resumeCode, List.reverse_append, List.map_append, ← List.map_reverse,
        List.reverse_reverse, List.reverse_cons, List.nil_append, List.cons_append, List.append_assoc]
    · rw [outputEq, s9Eq, s8Eq]
      exact List.mem_cons_self
    · intro pair member
      exact resultCopy_lookup ctx callee pair
        (forList_member_runs _ (resultCopyAction ctx callee) copiesRun pair member)

#print axioms call_return_recipe
end Validator.Lower.FragmentV1.Simulation.Frames
