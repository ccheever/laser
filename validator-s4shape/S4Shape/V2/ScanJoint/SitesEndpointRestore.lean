import S4Shape.V2.ScanJoint.SitesEndpointEntries

-- @ref LLP 0002.003#118-s4-the-route — transport actual endpoint runs through their closed call graph while keeping the suspended scan cells separate.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

theorem DetachedCall.restore_closed {writes : EntryInput → Config → Addr → Prop} (call : DetachedCall o fn vn P c d)
    (refines : Callee.FunctionRefines shapeProgram fn vn P writes mutable)
    (closedF : ClosedBodies lexerS3 allowed) (closedV : ClosedBodies shapeProgram allowed)
    (bodyF : FlowTasks allowed [.stmt fn.body]) (bodyV : FlowTasks allowed [.stmt vn.body])
    (outsideF : Outside allowed call.frozenBase.callers)
    (outsideV : Outside allowed call.variantBase.callers)
    (footprint : writes o.af call.entry.frozen = actualWrites) :
    Nonempty (RestoredRuns o fn vn call.frozenBase call.variantBase actualWrites mutable) := by
  let i := call.entry
  obtain ⟨values,t,u,n,k,runF,runV,safeF,safeV,immutableF,immutableV,exit_⟩ :=
    refines i.af i.av i.frozen i.variant i.pre i.entries i.same i.contract i.pools
  have inputF : i.af = o.af := call.inputF
  have inputV : i.av = o.av := call.inputV
  have emptyF : i.frozen.todo = [] := by rw [call.frozen]; exact call.frozenSetup.empty
  have emptyV : i.variant.todo = [] := by rw [call.variant]; exact call.variantSetup.empty
  have insideF : ClosedStack allowed {i.frozen with todo := .stmt fn.body :: i.frozen.todo} := by
    refine ⟨by simpa only [emptyF] using bodyF,?_⟩
    simp [i,call.frozen,detached]
  have insideV : ClosedStack allowed {i.variant with todo := .stmt vn.body :: i.variant.todo} := by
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
  · simpa only [startF] using segment_stack closedF insideF outsideF runF
  · simpa only [startV] using segment_stack closedV insideV outsideV runV
  · have lifted := safe_stack closedF insideF outsideF runF.path safeF
    change AccessSafe lexerS3 i.af n {stackSuffix call.frozenBase.callers i.frozen with todo := .stmt fn.body :: i.frozen.todo} at lifted
    simpa only [startF,emptyF,call.frozenSetup.empty,inputF] using lifted
  · have lifted := safe_stack closedV insideV outsideV runV.path safeV
    change AccessSafe shapeProgram i.av k {stackSuffix call.variantBase.callers i.variant with todo := .stmt vn.body :: i.variant.todo} at lifted
    simpa only [startV,emptyV,call.variantSetup.empty,inputV] using lifted
  · simpa only [i,call.frozen,detached,stackSuffix,call.inputF] using immutableF
  · simpa only [i,call.variant,detached,stackSuffix,call.inputV] using immutableV
  · simpa only [i,call.inputF,PublicEqual,stackSuffix] using exit_.1

def endpointAllowed (signature : CallSignature) : Bool :=
  ["vendor_end","ident_end","at"].contains signature.name

theorem endpoint_bodies (p : Program)
    (vendor : p.function "vendor_end" = .ok LaserFragment.fn_949)
    (ident : p.function "ident_end" = .ok identFn)
    (atLookup : p.function "at" = .ok LaserFragment.fn_944)
    (identBody : FlowTasks endpointAllowed [.stmt identFn.body]) : ClosedBodies p endpointAllowed := by
  intro signature allowed fn lookup
  have named : signature.name = "vendor_end" ∨ signature.name = "ident_end" ∨ signature.name = "at" := by
    simpa [endpointAllowed,List.contains_iff_mem,List.mem_cons,List.mem_nil_iff] using allowed
  rcases named with named | named | named
  all_goals rw [named] at lookup
  · rw [vendor] at lookup; cases lookup; unfold FlowTasks; decide +kernel
  · rw [ident] at lookup; cases lookup; exact identBody
  · rw [atLookup] at lookup; cases lookup; unfold FlowTasks; decide +kernel

theorem frozen_endpoint_bodies : ClosedBodies lexerS3 endpointAllowed :=
  endpoint_bodies lexerS3 rfl rfl rfl (by unfold FlowTasks; decide +kernel)

theorem endpoint_outside (setup : CallSetup p fn caller base)
    (live : LiveFrame callerFn caller) (rank : 2 < callRank callerFn.name) :
    Outside endpointAllowed base.callers := by
  intro signature allowed
  have upper : callRank signature.name ≤ 2 := by
    have named : signature.name = "vendor_end" ∨ signature.name = "ident_end" ∨ signature.name = "at" := by
      simpa [endpointAllowed,List.contains_iff_mem,List.mem_cons,List.mem_nil_iff] using allowed
    rcases named with named | named | named
    all_goals rw [named]; decide
  apply List.any_eq_false.mpr
  intro saved member equal
  have lower : 2 < callRank saved.frame.function := by
    rw [setup.callers] at member
    rcases List.mem_cons.mp member with rfl | member
    · simpa only [live.function] using rank
    · exact Nat.lt_trans rank (live.callers saved member)
  have same : saved.frame.function = signature.name := by simpa using equal
  rw [same] at lower
  omega

#print axioms DetachedCall.restore_closed
#print axioms frozen_endpoint_bodies
end S4Shape.V2.ScanJoint.Sites
