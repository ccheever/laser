import SInline.Projection

/-!
[inferred] A proof-side projection restores only the extra cloned homes to
their entry contents. Original caller reads, public storage and allocation
counters are untouched. The actual machine keeps the homes, including stale
values; the mask is used only in the old V2 logical relation.
-- @ref LLP 0002.003#118-s4-the-route — exclude shared clone homes from the old scanner's private-cell footprint.
-/
namespace SInline.PrivateProjection
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

 def extra (count : Nat) (f : Frame) : List Nat := (f.bindings.drop count).map (·.cell)
 def state (count : Nat) (f : Frame) (entry actual : State) : State :=
   {actual with cells := fun cell => if cell ∈ extra count f then entry.cells cell else actual.cells cell}
 def config (count : Nat) (entry : State) (actual : Config) : Config :=
   {Projection.config count actual with state := state count actual.frame entry actual.state}

 theorem prefix_separate (count : Nat) (f : Frame) (distinct : CellDistinct f)
    (binding : Binding) (member : binding ∈ f.bindings.take count) : binding.cell ∉ extra count f := by
   intro extraMember
   have all : ((f.bindings.take count).map (·.cell) ++ (f.bindings.drop count).map (·.cell)).Pairwise (· ≠ ·) := by
     simpa only [CellDistinct,←List.map_append,List.take_append_drop] using distinct
   have apart := (List.pairwise_append.mp all).2.2
   exact apart binding.cell (List.mem_map.mpr ⟨binding,member,rfl⟩) binding.cell extraMember rfl

 theorem read (count : Nat) (f : Frame) (entry actual : State) (distinct : CellDistinct f) (name : Name) :
    (Projection.frame count f).read (state count f entry actual) name =
      (Projection.frame count f).read actual name := by
   unfold Frame.read
   cases found : (Projection.frame count f).binding name with
   | error message => rfl
   | ok binding =>
     have member : binding ∈ f.bindings.take count := binding_member found
     have outside := prefix_separate count f distinct binding member
     simp only [Bind.bind,Except.bind,state,if_neg outside]

 theorem live (old current : Function) (actual : Config) (entry : State)
    (function : current.name = old.name) (results : current.results = old.results)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (h : LiveFrame current actual) : LiveFrame old (config old.locals.length entry actual) := by
   have projected := Projection.live old current actual function results prefixEq h
   refine ⟨projected.function,projected.results,projected.shape,projected.distinct,projected.bounds,
     projected.roots,?_,projected.callers⟩
   intro cell future
   change actual.state.nextCell ≤ cell at future
   change (if cell ∈ extra old.locals.length actual.frame then entry.cells cell else actual.state.cells cell) = none
   have outside : cell ∉ extra old.locals.length actual.frame := by
     intro member
     obtain ⟨binding,inDrop,equal⟩ := List.mem_map.mp member
     have before := (h.bounds binding (List.mem_of_mem_drop inDrop)).1
     omega
   rw [if_neg outside]
   exact h.fresh cell future

 theorem named_read (old current : Function) (actual : Config) (entry : State)
    (prefixEq : current.locals.take old.locals.length = old.locals)
    (shape : actual.frame.bindings.map (·.decl) = current.locals)
    (distinct : CellDistinct actual.frame) (name : Name) (member : name ∈ old.locals.map (·.name)) :
    (config old.locals.length entry actual).frame.read (config old.locals.length entry actual).state name =
      actual.frame.read actual.state name :=
   (read _ _ _ _ distinct name).trans (Projection.named_read old current actual prefixEq shape name member)

#print axioms live
#print axioms named_read
end SInline.PrivateProjection
