import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Build
import S4Homes.Recipe.CallRows.ReturnResume.Context
import S4Homes.Recipe.CallRows.ReturnResume.CopyCode

/-!
[observed] Port of S3's recipe extraction from successful recipeCall construction, using
the configured wide writeHome syntax and shared spill-all recipe.
-- @ref LLP 0002.003#118-s4-the-route — locate actual reload/copy instructions.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Encode (Item)
open Simulation.Frames (registerCode)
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

theorem action_forList (xs : List α) (action : α → FragmentV1Alloc.Build Unit)
    (code : α → List Arm64.Instr) (h : ∀ x ∈ xs, ActionCode (action x) (code x)) :
    ActionCode (do for x in xs do action x) (xs.flatMap code) := by
  induction xs with
  | nil => exact action_pure
  | cons x xs ih =>
    intro s
    simp only [List.forIn_cons, StateT.run_bind, StateT.run_pure, bind_assoc]
    rw [h x (by simp) s]
    simp only [bind, Except.bind]
    have tail := ih (fun y hy => h y (by simp [hy]))
    have hx := tail {s with items := (code x).reverse.map Encode.Item.instruction ++ s.items}
    simpa only [StateT.run_bind, StateT.run_pure, StateT.bind, StateT.pure, StateT.run, pure, Except.pure, bind, Except.bind,
      List.flatMap_cons, List.reverse_append, List.map_append, List.append_assoc] using hx

theorem registerCode_recipe (layout : FunctionFrame) (load : Bool) :
    ActionCode (S4Homes.spill layout load) (registerCode layout load layout.homes) := by
  have aux (homes : List Home) : ActionCode (do
      for h in homes do
        if let some r := h.register then
          FragmentV1Alloc.slot load (FragmentV1Alloc.homeRegister r) layout h.offset)
      (registerCode layout load homes) := by
    induction homes with
    | nil => exact action_pure
    | cons home homes ih =>
      intro s
      simp only [List.forIn_cons, StateT.run_bind, StateT.run_pure]
      cases hr : home.register with
      | none =>
        simpa [hr, pure, Except.pure, bind, Except.bind, StateT.run,
          StateT.bind, StateT.pure, registerCode] using ih s
      | some r =>
        have hs := action_memoryAt load .x r 6 (layout.offset + home.offset) s
        change (FragmentV1Alloc.slot load (FragmentV1Alloc.homeRegister r) layout home.offset).run s = _ at hs
        simp only [bind, pure, StateT.run, StateT.bind, StateT.pure] at hs ⊢
        rw [hs]
        have tail := ih {s with items :=
          ((compactMemoryAt load .x r 6 (layout.offset + home.offset)).reverse.map Encode.Item.instruction) ++ s.items}
        simpa [StateT.run, StateT.bind, StateT.pure, pure, Except.pure, bind, Except.bind,
          registerCode, hr, List.reverse_append, List.map_append, List.append_assoc] using tail
  exact aux layout.homes

def resumeHome (ctx : Context) (name : Name) : Home :=
  match contextHome ctx name with
  | .ok home => home
  | .error _ => ⟨name, .bool, 0, false, none⟩

def resultCopyAction (ctx : Context) (callee : FunctionFrame) (pair : Name × Nat) : Build Unit := do
  slot true 0 callee pair.2
  writeHome ctx.options ctx.frame (← contextHome ctx pair.1) 0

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
    (_scalar : (resumeHome ctx pair.1).ty ≠ .lane128) (options : ctx.options = atomicWide) :
    ActionCode (resultCopyAction ctx callee pair) (resultCopyCode ctx callee pair) := by
  have same : resultCopyAction ctx callee pair =
      (do FragmentV1Alloc.memoryAt true .x 0 6 (callee.offset + pair.2)
          S4Homes.writeHome ctx.options ctx.frame (resumeHome ctx pair.1) 0) := by
    simp only [resultCopyAction, lookup, FragmentV1Alloc.slot]
    rfl
  rw [same, options]
  exact action_sequence _ _ _ _ (action_memoryAt true .x 0 6 _) (R3.writeHome_recipe ctx.frame _)

theorem resultCopies_recipe (ctx : Context) (callee : FunctionFrame) (pairs : List (Name × Nat))
    (run : BuildRuns (do for pair in pairs do resultCopyAction ctx callee pair))
    (scalar : ∀ name home, contextHome ctx name = .ok home → home.ty ≠ .lane128)
    (options : ctx.options = atomicWide) :
    ActionCode (do for pair in pairs do resultCopyAction ctx callee pair)
      (pairs.flatMap (resultCopyCode ctx callee)) := by
  apply action_forList
  intro pair member
  have lookup := resultCopy_lookup ctx callee pair
    (forList_member_runs pairs (resultCopyAction ctx callee) run pair member)
  exact resultCopyAction_recipe ctx callee pair lookup (scalar pair.1 _ lookup) options

theorem context_home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (ctx : Context)
    (context : ContextAt p image ir ctx) (name : Name) (home : Home)
    (lookup : contextHome ctx name = .ok home) : home.ty ≠ .lane128 :=
  home_scalar p candidate image static ctx.frame context.2.2.2.2.2.1 home
    (contextHome_member p image ir ctx context name home lookup).1

/-- The returned label immediately precedes the exact reload and all copies.
The prefix is syntax emitted before that label, including the linked branch. -/
theorem call_return_recipe (ctx : Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg)
    (input output : BuildState)
    (run : (S4Homes.recipeCall ctx path continuation destinations name args).run input = .ok ((), output))
    (scalar : ∀ name home, contextHome ctx name = .ok home → home.ty ≠ .lane128)
    (options : ctx.options = atomicWide) :
    ∃ calleeFn callee label previous,
      fromIR (ctx.program.function name) = .ok calleeFn ∧
      requireSome (ctx.allocation.frames.find? (·.function == name)) ("missing callee: " ++ name) = .ok callee ∧
      calleeFn.params.length = args.length ∧ destinations.length = callee.results.length ∧
      output.items.reverse = previous ++ .label label :: (resumeCode ctx callee destinations).map Item.instruction ∧
      (⟨ctx.fn.name, name, path, label, continuation⟩ : SymbolicCall) ∈ output.calls ∧
      (∀ pair ∈ destinations.zip callee.results,
        contextHome ctx pair.1 = .ok (resumeHome ctx pair.1)) := by
  unfold S4Homes.recipeCall at run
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
    have copiesCode := resultCopies_recipe ctx callee _ copiesRun scalar options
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
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
