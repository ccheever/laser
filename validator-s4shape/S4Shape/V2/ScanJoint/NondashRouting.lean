import S4Shape.V2.ScanJoint.IdentifierRouting

-- @ref LLP 0002.003#118-s4-the-route — share the closed non-dash vendor prefix across decimal and quoted entry.
namespace S4Shape.V2.ScanJoint.Identifier
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
open ScanProgress (BodyPoint LoadedPoint)
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

theorem nondash_routing (o : ScanProgress.Origin) (b : BodyPoint o) (r : LoadedPoint o b)
    (entry : EntryPoint o b r)
    (dash : b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor) ≠ 45) :
    ∃ p : RoutedPoint o b r, p.vendor = b.cursor := by
  let byte := b.frozen.state.mem (o.af.source+BitVec.ofNat 64 b.cursor)
  have inputF : Inputs entry.frozen (vendorInput byte b.cursor) := by
    intro nv member
    simp only [vendorInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact entry.frozenReads _ (by simp [carry,byte])
    · exact frozen_state_inputs entry.sync _ (by simp)
  have inputV : Inputs entry.variant (vendorInput byte b.cursor) := by
    intro nv member
    simp only [vendorInput,List.mem_cons,List.mem_nil_iff,or_false] at member
    rcases member with rfl | rfl
    · exact entry.variantReads _ (by simp [carry,byte])
    · exact entry.sync.cursorRead _ (by simp)
  obtain ⟨outF,execF,readsF⟩ := vendor_nondash false byte b.cursor dash
  obtain ⟨outV,execV,readsV⟩ := vendor_nondash true byte b.cursor dash
  obtain ⟨t,u,path,sync,agreeF,agreeV,todoT,todoU,keepF,keepV⟩ := control_pair entry.sync
    (fun _ h => List.mem_append_left _ h) (Simple.agrees_of_inputs inputF) (Simple.agrees_of_inputs inputV)
    entry.frozenTodo entry.variantTodo execF execV
  exact routing_after_vendor o b r entry b.cursor
    ⟨t,u,path,sync,carry_preserved entry.frozenReads keepF,carry_preserved entry.variantReads keepV,
      inputs_of_agrees agreeF readsF,inputs_of_agrees agreeV readsV,Nat.le_refl _,sync.cursor_bound,todoT,todoU⟩

#print axioms nondash_routing
end S4Shape.V2.ScanJoint.Identifier
