import SInline.ScanNumberSetup

-- @ref LLP 0002.003#118-s4-the-route — assemble the real number call's isolated entries with the canonical public relation and restored-call resources.
namespace SInline.ScanNumberDetached
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee
open S4Shape.V2
open ScanJoint
open ScanJoint.Sites
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false

 theorem call (o : ScanProgress.Origin) (entry : Config) (b : ScanBody.Point o entry)
    (q : ScanDecimalEntry.Point o entry b) (np : ScanDecimalPoint.Point o entry b q) (cp : ScanDecimalCallPoint.Point np) :
    Nonempty (ScanDetached.Call o LaserFragment.fn_938 LaserFragment.fn_938 NumberPre cp.frozen cp.actual) := by
   obtain ⟨baseF,pre,⟨setupF⟩,inputsF⟩ := ScanNumberSetup.frozen_setup o entry b q np cp
   obtain ⟨baseV,readyV,⟨setupV⟩,inputsV,bufferV⟩ := ScanNumberSetup.actual_setup o entry b q np cp
   obtain ⟨frameF,frameV,memory,contract,pools⟩ := ScanCallResources.after_read q.sync cp.frozenEffect cp.actualEffect
   refine ⟨ScanDetached.of_setups o setupF setupV (detached_number_pre pre)
     pre.choose_spec.choose_spec.1.2 readyV rfl rfl frameF frameV memory contract pools ?_ ?_⟩
   · apply common_inputs_formals inputsF inputsV
     intro name member
     change name ∈ ["begin@4894","end@4907"] at member
     rcases List.mem_cons.mp member with rfl | member
     · exact ⟨u64 b.logical.cursor,by simp⟩
     · rcases List.mem_singleton.mp member with rfl
       exact ⟨u64 np.next,by simp⟩
   · intro spec member
     have only : spec = ⟨"b","u8",false⟩ := by simpa [LaserFragment.fn_938] using member
     subst spec
     obtain ⟨_,_,_,source,_⟩ := pre
     rw [source.2,bufferV,o.same.1,o.same.2.2.2.2.1]

 theorem helper_bodies_inline : ClosedBodies inlineProgram helperAllowed := helper_bodies inlineProgram rfl rfl rfl rfl rfl

#print axioms call
end SInline.ScanNumberDetached
