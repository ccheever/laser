import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Window

/-!
[observed] The callee prologue saves the incoming BL link and loads only
value-parameter registers with full-slot loads. Its window starts
at the resolved function label, independently of any callee-body simulation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — locate the real saved-link and parameter initialization prefix.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Frames (lookup_function valid_function_names key_injective)
set_option backward.isDefEq.respectTransparency false

def parameterHome (fn : Function) (h : Home) : Bool :=
  fn.params.any fun param => match param with
    | .value name => name == h.name
    | .inout names => names.contains h.name
    | .buffer _ => false

def prologue (fn : Function) (frame : FunctionFrame) : Build Unit := do
  slot false 30 frame frame.savedLink
  for param in fn.params do
    if let .value name := param then
      let h ← home frame name
      if let some reg := h.register then
        memoryAt true .x (homeRegister reg) 6 (frame.offset + h.offset)

def bodyAndEgress (ctx : Context) : Build Unit := do
  let fn := ctx.fn
  let frame := ctx.frame
  let exits := Exits.mk (returnLabel fn.name) (returnLabel fn.name) (returnLabel fn.name)
  recipeStatement ctx [] exits .endFunction fn.body
  mark (returnLabel fn.name)
  addNode ctx [] .endFunction (returnLabel fn.name) (returnLabel fn.name) exits
  slot true 30 frame frame.savedLink
  ins (.branchReg 30 true)

theorem tail_prologue (fn : Function) (frame : FunctionFrame) : Tail (prologue fn frame) := by
  unfold prologue
  repeat' first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_slot _ _ _ _
    | exact tail_constant _ _
    | exact tail_memoryAt _ _ _ _ _
    | refine tail_forIn _ _ _ (fun value acc => ?_)
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)
    | split

theorem tail_bodyAndEgress (ctx : Context) : Tail (bodyAndEgress ctx) := by
  unfold bodyAndEgress
  repeat' first
    | exact tail_emit _
    | exact tail_slot _ _ _ _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_statement _ _ _ _ _
    | refine tail_bind _ _ ?_ (fun value => ?_) <;> (try dsimp only)

theorem lowerFunction_nested (p : Program) (allocation : AllocationCandidate) (fn : Function)
    (frame : FunctionFrame) (types : Frame)
    (selected : allocation.frames.find? (·.function == fn.name) = some frame)
    (typed : staticFrame p fn = .ok types) (nonentry : fn.name ≠ p.entry.function) :
    recipeFunction atomicWide p allocation fn =
      (do mark (functionLabel fn.name)
          prologue fn frame
          bodyAndEgress ⟨atomicWide, p, allocation, fn, frame, types,
            frame.homes.foldl (fun map h => map.insert h.name h) {}⟩) := by
  have notRoot : (fn.name == p.entry.function) = false := by simpa using nonentry
  unfold recipeFunction prologue bodyAndEgress
  simp only [selected, requireSome, typed, fromIR, Except.mapError, notRoot,
    atomicWide, Bool.not_true, Bool.false_eq_true, ite_false, bind_assoc, pure_bind]
  rfl

theorem window_zero_fresh (whole : BuildState) (start finish : Nat)
    (window : Window whole freshLabel start finish) : finish = start := by
  obtain ⟨fresh, value, output, before, after, run, items, hs, hf, _, _⟩ := window
  have outputEq : output = {fresh := fresh+1} := by cases run; rfl
  simpa only [outputEq, List.reverse_nil, itemBytes, Nat.add_zero] using hf

theorem window_pure (whole : BuildState) (value : α) (start finish : Nat)
    (window : Window whole (pure value) start finish) : finish = start := by
  obtain ⟨fresh, result, output, before, after, run, items, hs, hf, _, _⟩ := window
  have outputEq : output = {fresh} := by cases run; rfl
  simpa only [outputEq, List.reverse_nil, itemBytes, Nat.add_zero] using hf

theorem window_mark (whole : BuildState) (label : Label) (start finish : Nat)
    (window : Window whole (mark label) start finish) :
    finish = start ∧ ∃ before after,
      whole.items = before ++ .label label :: after ∧ start = itemBytes before := by
  obtain ⟨fresh, value, output, before, after, run, items, hs, hf, _, _⟩ := window
  have outputEq : output = {fresh, items := [.label label]} := by cases run; rfl
  refine ⟨?_, before, after, ?_, hs⟩
  · simpa only [outputEq, List.reverse_cons, List.reverse_nil, List.nil_append, itemBytes,
      Nat.add_zero] using hf
  · simpa only [outputEq, List.reverse_cons, List.reverse_nil, List.nil_append,
      List.singleton_append, List.append_assoc] using items

theorem static_prologue_window (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (nonentry : fn.name ≠ p.entry.function) :
    ∃ whole labels bytes all ctx start finish,
      recipeProgram atomicWide p image.allocation = .ok whole ∧
      gatherLabels whole.items 0 {} = .ok (labels, bytes) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all whole.items 0 = .ok image.intentions ∧
      BuiltContext p image.allocation fn ctx ∧
      labelOffset labels (functionLabel fn.name) = .ok start ∧
      Window whole (prologue fn ctx.frame) start finish ∧
      ∃ bodyFinish, Window whole (bodyAndEgress ctx) finish bodyFinish := by
  obtain ⟨whole, labels, bytes, all, lowered, gathered, pools, resolved, _⟩ :=
    static_resolution p candidate image static
  have lowered : recipeProgram atomicWide p image.allocation = .ok whole := by
    simpa only [static.allocationIdentity] using lowered
  obtain ⟨fresh, output, before, after, functionRun, items, nodes, calls⟩ := recipeProgram_member lowered lookup
  obtain ⟨ctx, built, _⟩ := function_origins p image.allocation fn fresh output functionRun
  have run : (recipeFunction atomicWide p image.allocation fn).run {fresh} = .ok ((), output) := by
    cases actual : (recipeFunction atomicWide p image.allocation fn).run {fresh} with
    | error message => simp [recipeFunctionState, actual, bind, Except.bind] at functionRun
    | ok pair =>
      rcases pair with ⟨unitValue, state⟩
      cases unitValue
      have same : state = output := by
        simpa only [recipeFunctionState, actual, bind, Except.bind, pure, Except.pure,
          Except.ok.injEq] using functionRun
      exact congrArg Except.ok (congrArg (fun state => ((), state)) same)
  have ctxEq : ctx = ⟨atomicWide, p, image.allocation, fn, ctx.frame, ctx.types,
      ctx.frame.homes.foldl (fun map h => map.insert h.name h) {}⟩ := by
    cases ctx
    simp only [Context.mk.injEq]
    exact ⟨built.options, built.program, built.allocationEq, built.function, trivial, trivial, built.locations⟩
  rw [lowerFunction_nested p image.allocation fn ctx.frame ctx.types built.selected built.types nonentry,
    ← ctxEq] at run
  let start := itemBytes before
  let finish := start + itemBytes output.items.reverse
  have window : Window whole (do mark (functionLabel fn.name); prologue fn ctx.frame; bodyAndEgress ctx)
      start finish := ⟨fresh, (), output, before, after, run, items, rfl, rfl, nodes, calls⟩
  obtain ⟨_, afterMark, markWindow, rest⟩ := window_bind whole (mark (functionLabel fn.name))
    (fun _ => do prologue fn ctx.frame; bodyAndEgress ctx) (tail_emit _)
    (fun _ => tail_bind _ _ (tail_prologue _ _) (fun _ => tail_bodyAndEgress _)) start finish window
  obtain ⟨sameStart, prefixItems, suffixItems, marked, startAt⟩ := window_mark whole _ start afterMark markWindow
  subst afterMark
  obtain ⟨_, middle, prefixWindow, bodyWindow⟩ := window_bind whole (prologue fn ctx.frame)
    (fun _ => bodyAndEgress ctx) (tail_prologue _ _) (fun _ => tail_bodyAndEgress _)
    start finish rest
  have label := gatherLabels_mark prefixItems suffixItems (functionLabel fn.name) labels bytes (marked ▸ gathered)
  refine ⟨whole, labels, bytes, all, ctx, start, middle, lowered, gathered, pools, resolved,
    built, ?_, prefixWindow, finish, bodyWindow⟩
  simp only [labelOffset, requireSome, Std.TreeMap.Raw.get?_eq_getElem?, label, ← startAt]

#print axioms lowerFunction_nested
#print axioms static_prologue_window
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
