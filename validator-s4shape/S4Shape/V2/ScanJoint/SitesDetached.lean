import S4Shape.V2.ScanJoint.SitesTargetCalls

-- @ref LLP 0002.003#118-s4-the-route — isolate scalar helper entries from unequal suspended private locals while retaining their actual prepared state and public memory.
namespace S4Shape.V2.ScanJoint.Sites
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 4000000
set_option maxRecDepth 16384

def detached (c : Config) : Config := {c with callers := []}

theorem detached_ready (ready : FrameReady fn c) : FrameReady fn (detached c) := by
  rcases ready with ⟨name,results,shape,distinct,bounds,roots,inputs,privateCells,fresh,_⟩
  exact ⟨name,results,shape,distinct,bounds,roots,inputs,privateCells,fresh,by simp [detached]⟩

/-- Scalar helpers need no borrowed cell map after the suspended continuation
is removed. This does not assert a PreparedPair for the original callers. -/
def detached_scalar_entry
    (readyF : FrameReady fn c) (readyV : FrameReady vn d)
    (modes : vn.params = fn.params) (noInouts : inoutNames fn = [])
    (bindingsF : ∀ b ∈ c.frame.bindings, c.frame.binding b.decl.name = .ok b)
    (bindingsV : ∀ b ∈ d.frame.bindings, d.frame.binding b.decl.name = .ok b)
    (namesV : distinct (d.frame.buffers.map (·.name)) = true)
    (formals : ∀ name ∈ fn.params.flatMap paramNames,
      c.frame.read c.state name = d.frame.read d.state name)
    (buffers : ∀ spec, Param.buffer spec ∈ fn.params → c.frame.buffer spec.name = d.frame.buffer spec.name)
    (constants : ∀ pool ∈ lexerS3.constants, c.frame.buffer pool.name = d.frame.buffer pool.name)
    (memory : PublicEqual visible c d) : EntryPair fn vn visible (detached c) (detached d) := by
  have absent : ∀ ns, Param.inout ns ∈ fn.params → ∀ name ∈ ns, False := by
    intro ns formal name member
    have listed : name ∈ inoutNames fn := List.mem_flatMap.mpr ⟨.inout ns,formal,member⟩
    simpa only [noInouts,List.not_mem_nil] using listed
  exact {
    frozenReady := detached_ready readyF
    variantReady := detached_ready readyV
    parameterModes := modes
    frozenBindings := bindingsF
    variantBindings := bindingsV
    variantBufferDistinct := namesV
    variantPrivateFresh := by simp [detached]
    variantCallerBounds := by simp [detached]
    formals := formals
    buffers := buffers
    constants := constants
    cells := {
      owns := fun _ => False
      rename := id
      injective := by simp
      callers := by simp [detached]
      inouts := by intro ns formal name member; exact False.elim (absent ns formal name member)
      bounds := by simp
      values := by simp
      publicOnly := by simp
      frozenSeparation := by simp
      variantSeparation := by simp }
    aliases := by intro ns formal x member; exact False.elim (absent ns formal x member)
    memory := memory }

theorem detached_number_pre (pre : NumberPre a c) : NumberPre a (detached c) := by
  obtain ⟨begin,finish,entry,source,pool,slice,inputs⟩ := pre
  exact ⟨begin,finish,⟨rfl,detached_ready entry.2⟩,source,pool,slice,inputs⟩

theorem detached_template_pre (pre : TemplatePre a c) : TemplatePre a (detached c) := by
  obtain ⟨start,limit,committed,scratch,slots,entry,source,tokens,lower,upper,padding,tail,room,prefix_,inputs⟩ := pre
  exact ⟨start,limit,committed,scratch,slots,⟨rfl,detached_ready entry.2⟩,source,tokens,lower,upper,padding,tail,room,prefix_,inputs⟩

#print axioms detached_scalar_entry
#print axioms detached_number_pre
#print axioms detached_template_pre
end S4Shape.V2.ScanJoint.Sites
