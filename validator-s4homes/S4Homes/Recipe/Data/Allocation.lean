import S4Homes.Recipe.Transport
import S4Homes.Recipe.Functions
import S4Homes.Recipe.Resolution
import Validator.Lower.FragmentV1.Simulation.Statements.Data.Home

/-!
[observed] Syntax port of `S4Homes/R3/Data/Allocation.lean` to the atomic recipe builder.

[observed] S3's allocation and declaration arguments use validation and the
allocation checker. The scalar exclusion is extracted from the configured
compiler, rather than S3's legacy recipe certificate.
-- @ref LLP 0002.003#118-s4-the-route — retain checked home geometry for configured data writes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Validator.Lower.FragmentV1.Recipe Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem no_lanes {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) :
    p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false := by
  have run := h.compiled
  change Encode.compileWith FragmentV1Alloc.check (S4Homes.emitImage atomicWide) p candidate = .ok image at run
  unfold Encode.compileWith at run
  rw [h.valid] at run
  obtain ⟨_, _, run⟩ := (Simulation.Statements.bind_ok _ _ _).mp run
  obtain ⟨emitted, emittedRun, _⟩ := (Simulation.Statements.bind_ok _ _ _).mp run
  unfold S4Homes.emitImage at emittedRun
  obtain ⟨raw, rawRun, _⟩ := (Simulation.Statements.bind_ok _ _ _).mp emittedRun
  cases entry : decide (EntryShape p) <;>
    cases lanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) <;>
    simp only [S4Homes.emitImageRaw, entry, lanes, Bool.not_true, Bool.not_false,
      Bool.false_eq_true, ite_true, ite_false, bind, Except.bind] at rawRun
  all_goals first | rfl | contradiction

theorem function_staticFrame {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) {name : Name} {fn : Function}
    (lookup : p.function name = .ok fn) : ∃ types, staticFrame p fn = .ok types := by
  obtain ⟨symbolic, _, lowered, _⟩ := compiled_symbolic h
  obtain ⟨fresh, output, _, _, loweredFunction, _⟩ := recipeProgram_member lowered lookup
  cases built : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} with
  | error e => simp [S4Homes.recipeFunctionState, built, bind, Except.bind] at loweredFunction
  | ok pair =>
    unfold S4Homes.recipeFunction at built
    obtain ⟨_, _, built⟩ := run_lift_ok _ _ _ _ built
    obtain ⟨types, typed, _⟩ := run_lift_ok _ _ _ _ built
    cases hs : staticFrame p fn with
    | error e => simp [FragmentV1Alloc.fromIR, hs, Except.mapError] at typed
    | ok actual => exact ⟨actual, rfl⟩

theorem function_local_names {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) {name : Name} {fn : Function}
    (lookup : p.function name = .ok fn) : (fn.locals.map (·.name)).Nodup := by
  obtain ⟨types, typed⟩ := function_staticFrame h lookup
  apply Simulation.Frames.nodup_of_distinct
  cases distinctNames : distinct (fn.locals.map (·.name)) with
  | true => rfl
  | false =>
    unfold staticFrame allocateFrame at typed
    simp only [distinctNames, Bool.not_false, ite_true] at typed
    contradiction

theorem frame_binding_names {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : Static atomicWide p candidate image) (ir : Config) (shape : ControlContext.FrameShape p ir.frame) :
    (ir.frame.bindings.map (·.decl.name)).Nodup := by
  obtain ⟨fn, lookup, declarations, _⟩ := shape
  have names := congrArg (List.map Local.name) declarations
  have same : ir.frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
    simpa only [List.map_map, Function.comp_def] using names
  rw [same]
  exact function_local_names h lookup

theorem layout_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (left right : FunctionFrame)
    (hl : left ∈ image.allocation.frames) (hr : right ∈ image.allocation.frames)
    (same : left.function = right.function) : left = right := by
  apply key_injective (·.function) image.allocation.frames _ left right hl hr same
  rw [static.allocation.1]
  exact valid_function_names p static.valid

theorem home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (home : Home) (hm : home ∈ layout.homes) :
    home.ty ≠ .lane128 := by
  have nameMember : layout.function ∈ p.functions.map (·.name) := by
    rw [← static.allocation.1]
    exact List.mem_map.mpr ⟨layout, member, rfl⟩
  obtain ⟨fn, fnMember, name⟩ := List.mem_map.mp nameMember
  have matching := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember name
  obtain ⟨decl, declMember, _, ty⟩ := (matching.2.2.1 home hm).2.1
  have noFn : fn.locals.any (fun decl => decl.ty == .lane128) = false :=
    Bool.eq_false_iff.mpr ((List.any_eq_false.mp (no_lanes static)) fn fnMember)
  have noDecl := (List.any_eq_false.mp noFn) decl declMember
  intro lane
  apply noDecl
  rw [← ty, lane]
  rfl

#print axioms no_lanes
#print axioms home_scalar
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
