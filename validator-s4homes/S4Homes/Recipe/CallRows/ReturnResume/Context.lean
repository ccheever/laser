import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.Functions
import S4Homes.Recipe.Resolution
import S4Homes.R4.CompilerFacts
import Validator.Lower.FragmentV1.Simulation.Expressions.Context

/-!
[observed] Context metadata transports definitionally to S3; configured
function success supplies the context and excludes lane-valued local homes.
-- @ref LLP 0002.003#118-s4-the-route — reuse allocation facts without a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 FragmentV1Alloc
set_option backward.isDefEq.respectTransparency false

def legacyContext (ctx : S4Homes.Context) : Certificate.Context :=
  ⟨ctx.program, ctx.allocation, ctx.fn, ctx.frame, ctx.types, ctx.locations⟩

theorem context_s3 {p : Program} {image : Image} {ir : Config} {ctx : S4Homes.Context}
    (context : CallRows.ContextAt p image ir ctx) : Simulation.ContextAt p image ir (legacyContext ctx) :=
  context.2

theorem contextHome_member (p : Program) (image : Image) (ir : Config)
    (ctx : S4Homes.Context) (context : CallRows.ContextAt p image ir ctx) (name : Name) (home : Home)
    (lookup : contextHome ctx name = .ok home) : home ∈ ctx.frame.homes ∧ home.name = name :=
  Simulation.Expressions.contextHome_member p image ir (legacyContext ctx) (context_s3 context) name home lookup

theorem lowerFunction_context {p : Program} {image : Image} {ir : Config} {fn : Function}
    {fresh : Nat} {output : BuildState}
    (lookup : p.function ir.frame.function = .ok fn)
    (lowered : S4Homes.recipeFunctionState atomicWide p image.allocation fn fresh = .ok output) :
    ∃ ctx, ContextAt p image ir ctx := by
  have fnName := (Simulation.Frames.lookup_function lookup).2
  cases hr : (S4Homes.recipeFunction atomicWide p image.allocation fn).run {fresh} with
  | error e => simp [recipeFunctionState, hr, bind, Except.bind] at lowered
  | ok pair =>
    rcases pair with ⟨result, state⟩
    unfold S4Homes.recipeFunction at hr
    obtain ⟨frame, hf, hr⟩ := R3.run_lift_ok _ _ _ _ hr
    obtain ⟨types, ht, _⟩ := R3.run_lift_ok _ _ _ _ hr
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
      refine ⟨⟨atomicWide, p, image.allocation, fn, frame, types,
        frame.homes.foldl (fun map h => map.insert h.name h) {}⟩,
        rfl, rfl, rfl, lookup, fnName, List.mem_of_find?_eq_some hfind,
        frameName.trans fnName, static, rfl⟩


theorem lookup_context {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : CallRows.Static p candidate image) (ir : Config) (fn : Function)
    (lookup : p.function ir.frame.function = .ok fn) : ∃ ctx, CallRows.ContextAt p image ir ctx := by
  obtain ⟨symbolic, _, _, _, lowered, _⟩ := Validator.Lower.FragmentV1.S4Homes.Recipe.static_resolution h
  obtain ⟨fresh, output, _, _, hf, _⟩ := Validator.Lower.FragmentV1.S4Homes.Recipe.recipeProgram_member lowered lookup
  exact lowerFunction_context lookup hf

theorem context_local_names (p : Program) (image : Image) (ir : Config)
    (ctx : S4Homes.Context) (context : CallRows.ContextAt p image ir ctx) :
    (ctx.fn.locals.map (·.name)).Nodup :=
  Simulation.Expressions.context_local_names p image ir (legacyContext ctx) (context_s3 context)

theorem frame_binding_names {p : Program} {candidate : AllocationCandidate} {image : Image}
    (h : CallRows.Static p candidate image) (ir : Config) (shape : ControlContext.FrameShape p ir.frame) :
    (ir.frame.bindings.map (·.decl.name)).Nodup := by
  obtain ⟨fn, lookup, declarations, _⟩ := shape
  obtain ⟨ctx, hc⟩ := lookup_context h ir fn lookup
  have same : ctx.fn = fn := Except.ok.inj (hc.2.2.2.1.symm.trans lookup)
  have fnNames := context_local_names p image ir ctx hc
  rw [same] at fnNames
  have names := congrArg (List.map Local.name) declarations
  have eq : ir.frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
    simpa only [List.map_map, Function.comp_def] using names
  exact eq ▸ fnNames

theorem home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (home : Home) (hm : home ∈ layout.homes) :
    home.ty ≠ .lane128 := by
  have nameMember : layout.function ∈ p.functions.map (·.name) := by
    rw [← static.allocation.1]
    exact List.mem_map.mpr ⟨layout, member, rfl⟩
  obtain ⟨fn, fnMember, name⟩ := List.mem_map.mp nameMember
  have matching := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember name
  obtain ⟨decl, declMember, _, ty⟩ := (matching.2.2.1 home hm).2.1
  have excluded := (Validator.Lower.FragmentV1.S4Homes.Recipe.CompilerFacts.compiled_shape p candidate image static.compiled).2
  have noFn : fn.locals.any (fun decl => decl.ty == .lane128) = false :=
    Bool.eq_false_iff.mpr ((List.any_eq_false.mp excluded) fn fnMember)
  have noDecl := (List.any_eq_false.mp noFn) decl declMember
  intro lane
  have same : (decl.ty == Ty.lane128) = true := by rw [← ty, lane]; rfl
  exact noDecl same

#print axioms home_scalar
#print axioms lookup_context
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
