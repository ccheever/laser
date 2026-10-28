import SInline.Projection
import SInline.CodeContext

-- @ref LLP 0002.003#118-s4-the-route — transport already proved executions through unused private caller homes without repeating their loop inductions.
namespace SInline.HomeExtension
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

structure Homes (source target : Frame) (holes : List Nat) : Prop where
  binding : ∀ name b, source.binding name = .ok b → target.binding name = .ok b
  separate : ∀ b ∈ source.bindings, b.cell ∉ holes
  buffers : target.buffers = source.buffers

 def state (holes : List Nat) (saved original : State) : State :=
  {original with cells := fun i => if i ∈ holes then saved.cells i else original.cells i}

 def config (target : Frame) (holes : List Nat) (saved : State) (c : Config) : Config :=
  {c with state := state holes saved c.state, frame := target}

 theorem setCell (apart : cell ∉ holes) :
    state holes saved (s.setCell cell value) = (state holes saved s).setCell cell value := by
  change {s with cells := fun i => if i ∈ holes then saved.cells i else if i = cell then some value else s.cells i} =
    {s with cells := fun i => if i = cell then some value else if i ∈ holes then saved.cells i else s.cells i}
  congr 1
  funext i
  by_cases same : i = cell
  · subst i; simp [state,State.setCell,apart]
  · simp [state,State.setCell,same]

 theorem Homes.reads (h : Homes f g holes) (s saved : State) :
    Operational.Reads id f s g (state holes saved s) := by
  intro name value read
  obtain ⟨b,found,stored⟩ := bind_ok.mp read
  change f.binding name = .ok b at found
  have apart := h.separate b (binding_member found)
  simpa only [Frame.read,id_eq,h.binding name b found,Bind.bind,Except.bind,state,if_neg apart] using stored

 theorem Homes.declarations (h : Homes f g holes) : Operational.Declarations id f g :=
  ⟨fun name b found => ⟨b,h.binding name b found,rfl⟩⟩

 theorem Homes.lengths (h : Homes f g holes) (s saved : State) (name : Name) :
    Sound (Showcase.FragmentV1.eval f s (.len name)) (Showcase.FragmentV1.eval g (state holes saved s) (.len name)) := by
  simp only [Showcase.FragmentV1.eval,Frame.buffer,h.buffers]
  exact .refl _

 theorem Homes.eval (h : Homes f g holes) (s saved : State) (e : Expr) :
    Sound (Showcase.FragmentV1.eval f s e) (Showcase.FragmentV1.eval g (state holes saved s) e) :=
  CodeContext.eval_same (h.reads s saved) (h.lengths s saved) e

 theorem Homes.write (h : Homes f g holes) (written : f.write s name value = .ok t) :
    g.write (state holes saved s) name value = .ok (state holes saved t) := by
  obtain ⟨b,found,done⟩ := bind_ok.mp written
  change f.binding name = .ok b at found
  by_cases typed : b.decl.ty.accepts value = true
  · simp only [typed,ite_true,Pure.pure,Except.pure,Except.ok.injEq] at done
    subst t
    simp only [Frame.write,h.binding name b found,Bind.bind,Except.bind,typed,ite_true]
    rw [setCell (h.separate b (binding_member found))]
    rfl
  · simp [typed] at done

 theorem Homes.address (h : Homes f g holes) (layouts : q.layouts = p.layouts) (writing : Bool) :
    Sound (accessAddress p f s buf index field writing)
      (accessAddress q g (state holes saved s) buf index field writing) := by
  unfold accessAddress
  simp only [Frame.buffer,h.buffers,Program.layout,layouts]
  apply Sound.bind (Sound.refl _)
  intro b
  apply Sound.bind (Sound.refl _)
  intro layout
  split
  · exact .refl _
  · apply Sound.bind (Sound.refl _)
    intro fld
    apply Sound.bind (h.eval s saved index)
    intro value
    apply Sound.bind (Sound.refl _)
    intro i
    exact .refl _

 theorem Homes.laneAddress (h : Homes f g holes) (layouts : q.layouts = p.layouts) (writing : Bool) :
    Sound (laneAddress p f s buf index writing)
      (laneAddress q g (state holes saved s) buf index writing) := by
  unfold Showcase.FragmentV1.laneAddress
  simp only [Frame.buffer,h.buffers,Program.layout,layouts]
  apply Sound.bind (Sound.refl _)
  intro b
  apply Sound.bind (Sound.refl _)
  intro layout
  split
  · exact .refl _
  · apply Sound.bind (h.eval s saved index)
    intro value
    apply Sound.bind (Sound.refl _)
    intro i
    exact .refl _

#print axioms Homes.address
end SInline.HomeExtension
