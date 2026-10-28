import SInline.PrivateProjection

-- @ref LLP 0002.003#118-s4-the-route — successful old-prefix observations transfer to the real enlarged frame without a whole-state equality.
namespace SInline.ProjectionObservations
open Validator Showcase.FragmentV1 Hoare

 theorem binding (count : Nat) (f : Frame) (name : Name) (b : Binding)
    (found : (Projection.frame count f).binding name = .ok b) : f.binding name = .ok b := by
   have member : name ∈ (f.bindings.take count).map (fun x => x.decl.name) :=
     List.mem_map.mpr ⟨b,binding_member found,binding_name found⟩
   rw [Projection.binding count f name member] at found
   exact found

 theorem declarations (count : Nat) (f : Frame) :
    Operational.Declarations id (Projection.frame count f) f :=
   ⟨fun name b found => ⟨b,binding count f name b found,rfl⟩⟩

 theorem reads (count : Nat) (f : Frame) (entry actual : State) (distinct : CellDistinct f) :
    Operational.Reads id (Projection.frame count f) (PrivateProjection.state count f entry actual) f actual := by
   intro name value read
   rw [PrivateProjection.read count f entry actual distinct name] at read
   obtain ⟨b,found,rest⟩ := Hoare.Symbolic.bind_ok.mp read
   have found' := binding count f name b found
   simpa only [Frame.read,found',Bind.bind,Except.bind,id_eq] using rest

 theorem plain_reads (count : Nat) (f : Frame) (actual : State) :
    Operational.Reads id (Projection.frame count f) actual f actual := by
   intro name value read
   obtain ⟨b,found,rest⟩ := Hoare.Symbolic.bind_ok.mp read
   have found' := binding count f name b found
   simpa only [Frame.read,found',Bind.bind,Except.bind,id_eq] using rest

#print axioms reads
#print axioms declarations
end SInline.ProjectionObservations
