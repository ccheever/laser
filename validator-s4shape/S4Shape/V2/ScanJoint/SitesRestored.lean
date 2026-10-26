import S4Shape.V2.ScanJoint.SitesStackSteps

-- @ref LLP 0002.003#118-s4-the-route — restore the real caller stacks after helper refinement, preserving actual segments, safety, memory and scalar effects.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

@[simp] theorem stack_detached (c : Config) : stackSuffix c.callers (detached c) = c := by
  cases c
  rfl

theorem effect_stack {writes : Addr → Prop} (effect : Effect fn c t writes mutable) :
    Effect fn (stackSuffix suffix c) (stackSuffix suffix t) writes mutable := by
  simpa only [Effect,stackSuffix,effect.2.1] using effect

theorem helper_outside (rank : ∀ saved ∈ suffix, 1 < callRank saved.frame.function) :
    Outside helperAllowed suffix := by
  intro signature allowed
  have upper : callRank signature.name ≤ 1 := by
    have named : signature.name ∈ helperNames := by simpa [helperAllowed] using allowed
    simp only [helperNames,List.mem_cons,List.not_mem_nil,or_false] at named
    rcases named with named | named | named | named | named
    all_goals rw [named]
    all_goals decide
  apply List.any_eq_false.mpr
  intro saved member equal
  have same : saved.frame.function = signature.name := by simpa using equal
  have old := rank saved member
  rw [same] at old
  omega

structure RestoredRuns (o : ScanProgress.Origin) (fn vn : Function)
    (baseF baseV : Config) (writes : Addr → Prop) (mutable : List Name) where
  values : List Value
  frozenExit : Config
  variantExit : Config
  frozenCount : Nat
  variantCount : Nat
  frozenRun : Segment lexerS3 fn.body baseF .returned values frozenExit frozenCount
  variantRun : Segment shapeProgram vn.body baseV .returned values variantExit variantCount
  frozenSafe : AccessSafe lexerS3 o.af frozenCount {baseF with todo := .stmt fn.body :: baseF.todo}
  variantSafe : AccessSafe shapeProgram o.av variantCount {baseV with todo := .stmt vn.body :: baseV.todo}
  frozenImmutable : ImmutablePreserved lexerS3 o.af baseF.state.mem frozenExit.state.mem
  variantImmutable : ImmutablePreserved shapeProgram o.av baseV.state.mem variantExit.state.mem
  memory : PublicEqual (Public o.af) frozenExit variantExit
  frozenEffect : Effect fn baseF frozenExit writes mutable
  variantEffect : Effect vn baseV variantExit writes mutable

theorem DetachedCall.restore {writes : EntryInput → Config → Addr → Prop} (call : DetachedCall o fn vn P c d)
    (refines : Callee.FunctionRefines shapeProgram fn vn P writes mutable)
    (bodyF : FlowTasks helperAllowed [.stmt fn.body]) (bodyV : FlowTasks helperAllowed [.stmt vn.body])
    (outsideF : Outside helperAllowed call.frozenBase.callers)
    (outsideV : Outside helperAllowed call.variantBase.callers)
    (footprint : writes o.af call.entry.frozen = actualWrites) :
    Nonempty (RestoredRuns o fn vn call.frozenBase call.variantBase actualWrites mutable) := by
  let i := call.entry
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  have inputF : i.af = o.af := call.inputF
  have inputV : i.av = o.av := call.inputV
  have emptyF : i.frozen.todo = [] := by rw [call.frozen]; exact call.frozenSetup.empty
  have emptyV : i.variant.todo = [] := by rw [call.variant]; exact call.variantSetup.empty
  have insideF : ClosedStack helperAllowed {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨by simpa only [emptyF] using bodyF,?_⟩
    simp [i,call.frozen,detached]
  have insideV : ClosedStack helperAllowed {i.variant with todo := .stmt vn.body :: i.variant.todo} := by
    refine ⟨by simpa only [emptyV] using bodyV,?_⟩
    simp [i,call.variant,detached]
  have startF : stackSuffix call.frozenBase.callers i.frozen = call.frozenBase := by rw [call.frozen]; exact stack_detached _
  have startV : stackSuffix call.variantBase.callers i.variant = call.variantBase := by rw [call.variant]; exact stack_detached _
  have effectF := effect_stack (suffix := call.frozenBase.callers) exit_.2.2.2.1
  have effectV := effect_stack (suffix := call.variantBase.callers) exit_.2.2.2.2
  rw [startF] at effectF
  rw [startV] at effectV
  have fp : writes i.af i.frozen = actualWrites := by rw [call.inputF]; exact footprint
  rw [fp] at effectF effectV
  refine ⟨⟨values,stackSuffix call.frozenBase.callers t,stackSuffix call.variantBase.callers u,n,k,
    ?_,?_,?_,?_,?_,?_,?_,effectF,effectV⟩⟩
  · simpa only [startF] using segment_stack frozen_helper_bodies insideF outsideF runF
  · simpa only [startV] using segment_stack variant_helper_bodies insideV outsideV runV
  · have lifted := safe_stack frozen_helper_bodies insideF outsideF runF.path safeF
    change AccessSafe lexerS3 i.af n {stackSuffix call.frozenBase.callers i.frozen with todo := .stmt fn.body :: i.frozen.todo} at lifted
    simpa only [startF,emptyF,call.frozenSetup.empty,inputF] using lifted
  · have lifted := safe_stack variant_helper_bodies insideV outsideV runV.path safeV
    change AccessSafe shapeProgram i.av k {stackSuffix call.variantBase.callers i.variant with todo := .stmt vn.body :: i.variant.todo} at lifted
    simpa only [startV,emptyV,call.variantSetup.empty,inputV] using lifted
  · simpa only [i,call.frozen,detached,stackSuffix,call.inputF] using immutableF
  · simpa only [i,call.variant,detached,stackSuffix,call.inputV] using immutableV
  · simpa only [i,call.inputF,PublicEqual,stackSuffix] using exit_.1

#print axioms DetachedCall.restore
end S4Shape.V2.ScanJoint.Sites
