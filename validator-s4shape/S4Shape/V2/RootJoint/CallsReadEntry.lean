import S4Shape.V2.RootJoint.CallsReadCallers
import S4Shape.V2.Prep.ScalarEntry

-- @ref LLP 0002.003#118-s4-the-route — relate isolated scalar helper activations, then restore their actual caller stacks after execution.
namespace S4Shape.V2.RootJoint.CallsReadTransport
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
open S4Shape.Callee
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

noncomputable def scalar_entries (frozen : CallSetup lexerS3 fn c baseF) (variant : CallSetup shapeProgram fn d baseV)
    (readyF : FrameReady fn baseF) (readyV : FrameReady fn baseV) (noInouts : inoutNames fn = [])
    (distinctV : distinct (d.frame.buffers.map (·.name)) = true)
    (formals : ∀ name ∈ fn.params.flatMap paramNames, baseF.frame.read baseF.state name = baseV.frame.read baseV.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → baseF.frame.buffer spec.name = baseV.frame.buffer spec.name)
    (constants : ∀ pool ∈ lexerS3.constants, baseF.frame.buffer pool.name = baseV.frame.buffer pool.name)
    (memory : PublicEqual (Public a) baseF baseV) :
    EntryPair fn fn (Public a) (withCallers [] baseF) (withCallers [] baseV) := by
  have noFormal : ∀ ns, Param.inout ns ∈ fn.params → ∀ name ∈ ns, False := by
    intro ns member name named
    have present : name ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout ns,member,named⟩
    simp only [noInouts,List.not_mem_nil] at present
  refine {
    frozenReady := ready_callers readyF (by simp)
    variantReady := ready_callers readyV (by simp)
    parameterModes := rfl
    frozenBindings := frozen.bindings
    variantBindings := variant.bindings
    variantBufferDistinct := variant.buffer_distinct distinctV
    variantPrivateFresh := by intro caller member; cases member
    variantCallerBounds := by intro caller member; cases member
    formals := formals
    buffers := buffers
    constants := constants
    cells := {
      owns := fun _ => False
      rename := id
      injective := by intros; contradiction
      callers := by intro caller member; cases member
      inouts := by intro ns member name named; exact (noFormal ns member name named).elim
      bounds := by intros; contradiction
      values := by intros; contradiction
      publicOnly := by intros; contradiction
      frozenSeparation := by intros; contradiction
      variantSeparation := by intros; contradiction }
    aliases := by intro ns member name named; exact (noFormal ns member name named).elim
    memory := memory }

structure ScalarSetup (fn : Function) (dst : Name) (P : EntryInput → Config → Prop) (a : EntryInput) (c d : Config) where
  source : Config
  target : Config
  frozen : CallSetup lexerS3 fn c source
  variant : CallSetup shapeProgram fn d target
  sourceDestination : frozen.destinations = [dst]
  targetDestination : variant.destinations = [dst]
  readySource : FrameReady fn source
  readyTarget : FrameReady fn target
  entry : Invocation shapeProgram fn fn P
  sourceInput : entry.af = a
  targetInput : entry.av = a
  sourceEntry : entry.frozen = withCallers [] source
  targetEntry : entry.variant = withCallers [] target

theorem old_change_program (old : OldActivation lexerS3 frame limit)
    (same : q.function frame.function = lexerS3.function frame.function) : OldActivation q frame limit := by
  obtain ⟨fn,lookup,b,member,owned,bound⟩ := old
  exact ⟨fn,same.trans lookup,b,member,owned,bound⟩

/-- The output contains the actual prepared activations' caller stacks. The
helper refinement is used only on isolated entries, where no dead parent cell
is falsely required to have a target counterpart. -/
theorem read_runs (refines : S4Shape.Callee.FunctionRefines shapeProgram fn fn P (fun _ _ _ => False) [])
    (i : Invocation shapeProgram fn fn P)
    (sourceCallers : i.frozen.callers = []) (targetCallers : i.variant.callers = [])
    (emptyF : i.frozen.todo = []) (emptyV : i.variant.todo = [])
    (noCalls : Showcase.FragmentV1.calls fn.body = [])
    (cert : ordinarySyntaxSupported fn [] = true)
    (scopeChecked : stmtScoped false fn.body = true) (returns : tailReturn fn.body = true)
    (oldF : OldActivation lexerS3 i.frozen.frame i.frozen.state.nextCell)
    (oldV : OldActivation shapeProgram i.variant.frame i.variant.state.nextCell)
    (savedF savedV : List Caller) :
    ∃ values t u n k,
      Segment lexerS3 fn.body (withCallers savedF i.frozen) .returned values t n ∧
      Segment shapeProgram fn.body (withCallers savedV i.variant) .returned values u k ∧
      AccessSafe lexerS3 i.af n {withCallers savedF i.frozen with todo := .stmt fn.body :: i.frozen.todo} ∧
      AccessSafe shapeProgram i.av k {withCallers savedV i.variant with todo := .stmt fn.body :: i.variant.todo} ∧
      ImmutablePreserved lexerS3 i.af i.frozen.state.mem t.state.mem ∧
      ImmutablePreserved shapeProgram i.av i.variant.state.mem u.state.mem ∧
      Effect fn (withCallers savedF i.frozen) t (fun _ => False) [] ∧
      Effect fn (withCallers savedV i.variant) u (fun _ => False) [] ∧ PublicEqual (Public i.af) t u := by
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  have plainF := no_transfer_through (Tracked.initial sourceCallers scopeChecked returns) emptyF noCalls cert oldF
    (Nat.le_refl _) runF.path
  have plainV := no_transfer_through (Tracked.initial targetCallers scopeChecked returns) emptyV noCalls cert oldV
    (Nat.le_refl _) runV.path
  exact ⟨values,withCallers savedF t,withCallers savedV u,n,k,segment_callers runF plainF,segment_callers runV plainV,
    safe_callers runF.path plainF safeF,safe_callers runV.path plainV safeV,immutableF,immutableV,
    effect_callers exit_.2.2.2.1,effect_callers exit_.2.2.2.2,exit_.1⟩

#print axioms scalar_entries
#print axioms read_runs
end S4Shape.V2.RootJoint.CallsReadTransport
