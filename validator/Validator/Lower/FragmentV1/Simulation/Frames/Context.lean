import Validator.Lower.FragmentV1.Simulation.Frames.Resolution
import Validator.Lower.FragmentV1.Simulation.Frames.CallGraph

/-!
[observed] Adapted from the concurrent statement lane’s
`Simulation/Statements/Context.lean` (read 2026-10-25 UTC).
[inferred] The certificate traverses every declared function. Consequently an
arbitrary related body frame has the actual lowering context, not a guessed
home map, and its function's recipe is a substream of the certified image.
-- @ref LLP 0002.003#34-producers — recover expression contexts and function substreams from the certificate.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

-- [observed] Name-uniqueness proof from LexerCore/Rules/Names.lean;
-- kept local because this worktree's frozen cache does not include that module.
private theorem eraseDups_sublist (xs : List Name) : xs.eraseDups.Sublist xs := by
  cases xs with
  | nil => exact .refl _
  | cons x xs =>
    rw [List.eraseDups_cons]
    exact .cons_cons x ((eraseDups_sublist (xs.filter (fun y => !(y == x)))).trans
      List.filter_sublist)
termination_by xs.length
 decreasing_by
  have := List.length_filter_le (fun y => !(y == x)) xs
  simp only [List.length_cons]
  omega

private theorem nodup_eraseDups (xs : List Name) : xs.eraseDups.Nodup := by
  cases xs with
  | nil => exact .nil
  | cons x xs =>
    rw [List.eraseDups_cons, List.nodup_cons]
    constructor
    · intro h
      have hm := List.mem_filter.mp (List.mem_eraseDups.mp h)
      simpa using hm.2
    · exact nodup_eraseDups _
termination_by xs.length
 decreasing_by
  have := List.length_filter_le (fun y => !(y == x)) xs
  simp only [List.length_cons]
  omega

theorem nodup_of_distinct (h : distinct xs = true) : xs.Nodup := by
  have len : xs.eraseDups.length = xs.length := by simpa only [distinct, beq_iff_eq] using h
  have eq : xs.eraseDups = xs := (eraseDups_sublist xs).eq_of_length len
  rw [← eq]
  exact nodup_eraseDups xs


theorem lookup_function {p : Program} {name : Name} {fn : Function}
    (h : p.function name = .ok fn) : fn ∈ p.functions ∧ fn.name = name := by
  cases hf : p.functions.find? (·.name == name) with
  | none => simp [Program.function, hf, Option.toExcept] at h
  | some found =>
    have he : found = fn := by simpa only [Program.function, hf, Option.toExcept, Except.ok.injEq] using h
    subst found
    exact ⟨List.mem_of_find?_eq_some hf, by simpa using List.find?_some hf⟩

theorem lowerFunctions_member {p : Program} {allocation : AllocationCandidate}
    {functions : List Function} {fresh : Nat} {whole : BuildState} {fn : Function}
    (h : lowerFunctions p allocation functions fresh = .ok whole) (hm : fn ∈ functions) :
    ∃ initial output before after,
      lowerFunctionState p allocation fn initial = .ok output ∧
      whole.items = before ++ output.items.reverse ++ after ∧
      (∀ node ∈ output.nodes, node ∈ whole.nodes) ∧
      (∀ call ∈ output.calls, call ∈ whole.calls) := by
  induction functions generalizing fresh whole with
  | nil => simp at hm
  | cons first functions ih =>
    cases hh : lowerFunctionState p allocation first fresh with
    | error e => simp [lowerFunctions, hh, bind, Except.bind] at h
    | ok head =>
      cases ht : lowerFunctions p allocation functions head.fresh with
      | error e => simp [lowerFunctions, hh, ht, bind, Except.bind] at h
      | ok tail =>
        have he : appendFunction head tail = whole := by
          simpa only [lowerFunctions, hh, ht, bind, Except.bind, pure, Except.pure,
            Except.ok.injEq] using h
        subst whole
        rcases List.mem_cons.mp hm with hfirst | hrest
        · subst fn
          refine ⟨fresh, head, [], tail.items, hh, by simp [appendFunction], ?_, ?_⟩
          · intro node hn; simp [appendFunction, hn]
          · intro call hc; simp [appendFunction, hc]
        · obtain ⟨initial, output, before, after, hf, hi, hn, hc⟩ := ih ht hrest
          refine ⟨initial, output, head.items.reverse++before, after, hf, ?_, ?_, ?_⟩
          · simp only [appendFunction, hi, List.append_assoc]
          · intro node hm; simp [appendFunction, hn node hm]
          · intro call hm; simp [appendFunction, hc call hm]

theorem lowerProgram_member {p : Program} {allocation : AllocationCandidate} {whole : BuildState}
    {name : Name} {fn : Function} (h : lowerProgram p allocation = .ok whole)
    (lookup : p.function name = .ok fn) :
    ∃ initial output before after,
      lowerFunctionState p allocation fn initial = .ok output ∧
      whole.items = before ++ output.items.reverse ++ after ∧
      (∀ node ∈ output.nodes, node ∈ whole.nodes) ∧
      (∀ call ∈ output.calls, call ∈ whole.calls) := by
  cases rootLookup : p.function p.entry.function with
  | error e => simp [lowerProgram, fromIR, rootLookup, Except.mapError, bind, Except.bind] at h
  | ok root =>
    have lowered : lowerFunctions p allocation
        (root::p.functions.filter (fun f => f.name != p.entry.function)) 0 = .ok whole := by
      simpa only [lowerProgram, fromIR, rootLookup, Except.mapError,
        bind, Except.bind] using h
    apply lowerFunctions_member lowered
    have hf := lookup_function lookup
    by_cases he : fn.name = p.entry.function
    · have same : fn = root := by
        have hn : name = p.entry.function := hf.2.symm.trans he
        rw [hn, rootLookup] at lookup
        exact (Except.ok.inj lookup).symm
      simp [same]
    · simp [hf.1, he]

private theorem lift_bind_ok {α β : Type} (action : LowerM α) (next : α → Build β)
    (input : BuildState) (result : β × BuildState)
    (h : (monadLift action >>= next).run input = .ok result) :
    ∃ value, action = .ok value ∧ (next value).run input = .ok result := by
  cases action with
  | error e => cases h
  | ok value => exact ⟨value, rfl, h⟩

theorem lowerFunction_context {p : Program} {image : Image} {ir : Config} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (lookup : p.function ir.frame.function = .ok fn)
    (lowered : lowerFunctionState p image.allocation fn fresh = .ok output) :
    ∃ ctx, ContextAt p image ir ctx := by
  have fnName := (lookup_function lookup).2
  cases hr : (lowerFunction p image.allocation fn).run {fresh} with
  | error e => simp [lowerFunctionState, hr, bind, Except.bind] at lowered
  | ok pair =>
    rcases pair with ⟨result, state⟩
    unfold lowerFunction at hr
    obtain ⟨frame, hf, hr⟩ := lift_bind_ok _ _ _ _ hr
    obtain ⟨types, ht, _⟩ := lift_bind_ok _ _ _ _ hr
    cases hfind : image.allocation.frames.find? (·.function == fn.name) with
    | none => simp [requireSome, hfind] at hf
    | some found =>
      have same : found = frame := by simpa only [requireSome, hfind, Except.ok.injEq] using hf
      subst found
      have frameName : frame.function = fn.name := by simpa using List.find?_some hfind
      have static : staticFrame p fn = .ok types := by
        cases hs : staticFrame p fn with
        | error e => simp only [fromIR, hs, Except.mapError, reduceCtorEq] at ht
        | ok actual =>
          have he : actual = types := by
            simpa only [fromIR, hs, Except.mapError, Except.ok.injEq] using ht
          rw [he]
      refine ⟨⟨p, image.allocation, fn, frame, types,
        frame.homes.foldl (fun map h => map.insert h.name h) {}⟩,
        rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some hfind,
        frameName.trans fnName, static, rfl⟩

theorem related_context {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) {a : EntryInput} {ir : Config} {s : FragmentV1Machine.State}
    (related : StateRel p image a ir s) : ∃ ctx, ContextAt p image ir ctx := by
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := static_resolution p candidate image h
  have hs : lowerProgram p image.allocation = .ok symbolic := by
    rw [h.allocationIdentity]
    exact lowered
  obtain ⟨fn, lookup, _⟩ := related.frameShape.1
  obtain ⟨fresh, output, _, _, hf, _⟩ := lowerProgram_member hs lookup
  exact lowerFunction_context lookup hf

theorem lookup_context {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn) : ∃ ctx, ContextAt p image ir ctx := by
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := static_resolution p candidate image h
  have hs : lowerProgram p image.allocation = .ok symbolic := by
    rw [h.allocationIdentity]
    exact lowered
  obtain ⟨fresh, output, _, _, hf, _⟩ := lowerProgram_member hs lookup
  exact lowerFunction_context lookup hf

theorem context_local_names (p : Program) (image : Image) (ir : Config)
    (ctx : Certificate.Context) (hc : ContextAt p image ir ctx) :
    (ctx.fn.locals.map (·.name)).Nodup := by
  apply nodup_of_distinct
  have hs := hc.2.2.2.2.2.2.1
  cases hd : distinct (ctx.fn.locals.map (·.name)) with
  | true => rfl
  | false =>
    unfold staticFrame allocateFrame at hs
    simp only [hd, Bool.not_false, ite_true] at hs
    contradiction

theorem frame_binding_names {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static p candidate image) (ir : Config) (shape : ControlContext.FrameShape p ir.frame) :
    (ir.frame.bindings.map (·.decl.name)).Nodup := by
  obtain ⟨fn, lookup, declarations, _⟩ := shape
  obtain ⟨ctx, hc⟩ := lookup_context h ir fn lookup
  have same : ctx.fn = fn := Except.ok.inj (hc.2.2.1.symm.trans lookup)
  have fnNames := context_local_names p image ir ctx hc
  rw [same] at fnNames
  have names := congrArg (List.map Local.name) declarations
  have eq : ir.frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
    simpa only [List.map_map, Function.comp_def] using names
  exact eq ▸ fnNames

#print axioms related_context
#print axioms lowerProgram_member
end Validator.Lower.FragmentV1.Simulation.Frames
