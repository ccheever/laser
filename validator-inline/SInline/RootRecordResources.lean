import SInline.RootRead
import S4Shape.V2.RootMemory.CopyReplay

-- @ref LLP 0002.003#118-s4-the-route — recover actual full-frame record lookup and lengths from the unchanged public descriptors.
namespace SInline.RootRecordResources
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open S4Shape S4Shape.V2.RootMemory S4Shape.V2.RootJoint RootSplit RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem lookup (buffers : RootBuffers a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    LookupSound inlineProgram a d.frame (Recovery.lookup a) := by
  have descriptors : ∀ area, d.frame.buffer (areaBuffer a area).name = .ok (areaBuffer a area) := by
    intro area
    have original := (area_facts buffers area).descriptor
    cases area <;> exact (pair.buffers _ (by simp [areaBuffer])).symm.trans original
  have original := RecordMemoryLockstep.source_lookup_at_variant_frame buffers descriptors
  exact ⟨⟨original.stores.address,original.stores.allowed,original.stores.immutable⟩,original.readAddress,original.readAllowed⟩

 theorem lengths (buffers : RootBuffers a c)
    (pair : Stages.StatePair a stage c (Projection.config S4Shape.V2.shapeRoot.locals.length d)) :
    ∀ name, Sound (Recovery.lengths name) (Showcase.FragmentV1.eval d.frame d.state (.len name)) :=
by
   intro name
   simpa only [Projection.config,Projection.frame,Showcase.FragmentV1.eval,Frame.buffer] using
     CopyReplay.variant_lengths (d := Projection.config S4Shape.V2.shapeRoot.locals.length d) buffers pair name

#print axioms lookup
#print axioms lengths
end SInline.RootRecordResources
