import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.Functions
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.CallRows.HomeRead
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.Complete

/-!
[observed] The S3 recipeCall proof's allocation and source facts do not depend on
the removed zero prefix. Recover their premises from configured compilation.
-- @ref LLP 0002.003#118-s4-the-route — retain checked frame facts for defined-only recipeCall setup.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1
open Simulation.Frames (key_injective lookup_function valid_function_names nodup_of_distinct)
set_option backward.isDefEq.respectTransparency false

def oldContext (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

theorem context_s3 {p : Program} {image : Image} {ir : Config} {ctx : S4Homes.Context}
    (h : CallRows.ContextAt p image ir ctx) : Simulation.ContextAt p image ir (oldContext ctx) := by
  exact h.2

theorem lowerFunction_context {p : Program} {image : Image} {ir : Config} {fn : Function}
    {fresh : Nat} {output : FragmentV1Alloc.BuildState}
    (lookup : p.function ir.frame.function = .ok fn)
    (lowered : recipeFunctionState atomicWide p image.allocation fn fresh = .ok output) :
    ∃ ctx, CallRows.ContextAt p image ir ctx := by
  have fnName := (lookup_function lookup).2
  cases hr : (recipeFunction atomicWide p image.allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, hr, bind, Except.bind] at lowered
  | ok pair =>
    rcases pair with ⟨result, state⟩
    unfold recipeFunction at hr
    obtain ⟨frame, hf, hr⟩ := run_lift_ok _ _ _ _ hr
    obtain ⟨types, ht, _⟩ := run_lift_ok _ _ _ _ hr
    cases hfind : image.allocation.frames.find? (·.function == fn.name) with
    | none => simp [FragmentV1Alloc.requireSome, hfind] at hf
    | some found =>
      have same : found = frame := by
        simpa only [FragmentV1Alloc.requireSome, hfind, Except.ok.injEq] using hf
      subst found
      have frameName : frame.function = fn.name := by simpa using List.find?_some hfind
      have static : staticFrame p fn = .ok types := by
        cases hs : staticFrame p fn with
        | error e => simp only [FragmentV1Alloc.fromIR, hs, Except.mapError, reduceCtorEq] at ht
        | ok actual =>
          have he : actual = types := by
            simpa only [FragmentV1Alloc.fromIR, hs, Except.mapError, Except.ok.injEq] using ht
          rw [he]
      exact ⟨⟨atomicWide, p, image.allocation, fn, frame, types,
        frame.homes.foldl (fun map h => map.insert h.name h) {}⟩,
        rfl, rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some hfind,
        frameName.trans fnName, static, rfl⟩

theorem lookup_context {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : CallRows.Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn) : ∃ ctx, CallRows.ContextAt p image ir ctx := by
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := static_resolution h
  obtain ⟨fresh, output, _, _, hf, _⟩ := recipeProgram_member lowered lookup
  exact lowerFunction_context lookup hf

theorem frame_binding_names {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : CallRows.Static p candidate image) (ir : Config) (shape : ControlContext.FrameShape p ir.frame) :
    (ir.frame.bindings.map (·.decl.name)).Nodup := by
  obtain ⟨fn, lookup, declarations, _⟩ := shape
  obtain ⟨ctx, hc⟩ := lookup_context h ir fn lookup
  have same : ctx.fn = fn := Except.ok.inj (hc.2.2.2.1.symm.trans lookup)
  have names := Simulation.Frames.context_local_names p image ir (oldContext ctx) (context_s3 hc)
  change (ctx.fn.locals.map (·.name)).Nodup at names
  rw [same] at names
  have eq : ir.frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
    simpa only [List.map_map, Function.comp_def] using congrArg (List.map Local.name) declarations
  exact eq ▸ names

theorem layout_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : CallRows.Static p candidate image) (left right : FunctionFrame)
    (hl : left ∈ image.allocation.frames) (hr : right ∈ image.allocation.frames)
    (same : left.function = right.function) : left = right := by
  apply key_injective (·.function) image.allocation.frames _ left right hl hr same
  rw [h.allocation.1]
  exact valid_function_names p h.valid

theorem scalar_locals {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : CallRows.Static p candidate image) :
    p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) = false := by
  have run := h.compiled
  change Encode.compileWith FragmentV1Alloc.check (S4Homes.emitImage atomicWide) p candidate = .ok image at run
  unfold Encode.compileWith at run
  rw [h.valid] at run
  obtain ⟨_, _, run⟩ := (Simulation.Statements.bind_ok _ _ _).mp run
  obtain ⟨emitted, emitRun, _⟩ := (Simulation.Statements.bind_ok _ _ _).mp run
  unfold S4Homes.emitImage at emitRun
  obtain ⟨raw, rawRun, _⟩ := (Simulation.Statements.bind_ok _ _ _).mp emitRun
  unfold S4Homes.emitImageRaw at rawRun
  cases entry : decide (EntryShape p) <;>
    cases lanes : p.functions.any (fun fn => fn.locals.any (fun decl => decl.ty == .lane128)) <;>
    cases prep : p.functions.all (fun fn => Certificate.loopPreparationsSupported fn.body) <;>
    simp only [entry, lanes, prep, Bool.not_true, Bool.not_false, Bool.false_eq_true,
      ite_true, ite_false, bind, Except.bind] at rawRun
  all_goals first | cases rawRun | rfl

theorem home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : CallRows.Static p candidate image) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (home : Home) (hm : home ∈ layout.homes) :
    home.ty ≠ .lane128 := by
  have nameMember : layout.function ∈ p.functions.map (·.name) := by
    rw [← h.allocation.1]
    exact List.mem_map.mpr ⟨layout, member, rfl⟩
  obtain ⟨fn, fnMember, name⟩ := List.mem_map.mp nameMember
  have matching := (h.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember name
  obtain ⟨decl, declMember, _, ty⟩ := (matching.2.2.1 home hm).2.1
  have noFn : fn.locals.any (fun decl => decl.ty == .lane128) = false :=
    Bool.eq_false_iff.mpr ((List.any_eq_false.mp (scalar_locals h)) fn fnMember)
  have noDecl := (List.any_eq_false.mp noFn) decl declMember
  intro lane
  apply noDecl
  rw [← ty, lane]
  rfl

theorem allocated_not_scratch (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : CallRows.Static p candidate image) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (home : Home) (hm : home ∈ layout.homes) (r : Fin 31) (register : home.register = some r) : r ≠ 17 := by
  have bounds := (Simulation.Frames.allocated_register_bounds p image.allocation h.allocation
    layout member home hm r register).1
  intro same
  have val := congrArg Fin.val same
  change r.val = 17 at val
  omega

theorem context_buffer_names (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (ir : Config) (ctx : S4Homes.Context) (hc : CallRows.ContextAt p image ir ctx) :
    (ctx.frame.descriptors.map (·.name) ++ p.constants.map (·.name)).Nodup := by
  have c := context_s3 hc
  have member := Simulation.Expressions.context_function_member p image ir (oldContext ctx) c
  have ha := (h.allocation.2.2.1 ctx.frame hc.2.2.2.2.2.1).2.2.2.2.2.2.2.1 ctx.fn member
    (hc.2.2.2.2.1.trans hc.2.2.2.2.2.2.1.symm)
  have hnames := Simulation.Expressions.validated_buffer_names p ctx.fn ctx.types h.valid member hc.2.2.2.2.2.2.2.1
  rw [Simulation.Expressions.static_buffer_names p ctx.fn ctx.types hc.2.2.2.2.2.2.2.1] at hnames
  rw [ha.2.1]
  exact hnames

theorem contextHome_member (p : Program) (image : Image) (ir : Config) (ctx : S4Homes.Context)
    (context : CallRows.ContextAt p image ir ctx) (name : Name) (home : Home)
    (found : S4Homes.contextHome ctx name = .ok home) : home ∈ ctx.frame.homes ∧ home.name = name :=
  Simulation.Expressions.contextHome_member p image ir (oldContext ctx) (context_s3 context) name home found

#print axioms scalar_locals
#print axioms home_scalar
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
