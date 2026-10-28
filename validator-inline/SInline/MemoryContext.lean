import SInline.CodeContext

-- @ref LLP 0002.003#118-s4-the-route — ordinary caller memory accesses retain addresses and byte values across different private cells.
namespace SInline.MemoryContext
open Validator Showcase.FragmentV1 Hoare Hoare.Symbolic

variable {p q : Program} {f g : Frame} {s t : State}

theorem access (layouts : p.layouts = q.layouts)
    (buffers : ∀ n, Sound (f.buffer n) (g.buffer n))
    (reads : Operational.Reads id f s g t)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
      (Showcase.FragmentV1.eval g t (.len n)))
    (publicState : Operational.PublicState s t) (buffer : Name) (index : Expr) (field : Name) (write : Bool) :
    Sound (accessAddress p f s buffer index field write) (accessAddress q g t buffer index field write) := by
  have layoutEq : ∀ name, p.layout name = q.layout name := by intro name; simp only [Program.layout,layouts]
  unfold accessAddress
  apply (buffers buffer).bind
  intro desc
  rw [layoutEq]
  apply (Sound.refl (q.layout desc.layout)).bind
  intro layout
  cases valid : layout.valid with
  | false => simp only [valid,Bool.not_false,↓reduceIte]; exact .refl _
  | true =>
    simp only [valid,Bool.not_true,Bool.false_eq_true,↓reduceIte]
    apply (Sound.refl ((layout.fields.find? (·.name == field)).toExcept "unknown field")).bind
    intro fld
    apply (CodeContext.eval_same reads lengths index).bind
    intro value
    apply (Sound.refl value.asNat).bind
    intro i
    simp only [initializedRange,publicState.initialized]
    exact .refl _

theorem load (layouts : p.layouts = q.layouts)
    (buffers : ∀ n, Sound (f.buffer n) (g.buffer n))
    (reads : Operational.Reads id f s g t)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
      (Showcase.FragmentV1.eval g t (.len n)))
    (publicState : Operational.PublicState s t) (declarations : Operational.Declarations id f g)
    (distinctSource : CellDistinct f) (distinctTarget : CellDistinct g)
    (sourceAddress : accessAddress p f s buffer index field false = .ok (desc,fld,address,true))
    (sourceWrite : f.write s dst (fld.ty.read s.mem address) = .ok sourceAfter) :
    ∃ targetAfter, accessAddress q g t buffer index field false = .ok (desc,fld,address,true) ∧
      g.write t dst (fld.ty.read t.mem address) = .ok targetAfter ∧
      Operational.Reads id f (recordAccess sourceAfter desc fld address false site)
        g (recordAccess targetAfter desc fld address false site) ∧
      Operational.PublicState (recordAccess sourceAfter desc fld address false site)
        (recordAccess targetAfter desc fld address false site) := by
  obtain ⟨targetAfter,written,reads',public'⟩ := Operational.write id (fun _ _ h => h) f g s t sourceAfter reads
    publicState declarations distinctSource distinctTarget sourceWrite
  refine ⟨targetAfter,access layouts buffers reads lengths publicState _ _ _ _ _ sourceAddress,?_,reads',?_⟩
  · simpa only [←publicState.memory,id_eq] using written
  · exact ⟨public'.memory,public'.initialized⟩

theorem store (layouts : p.layouts = q.layouts)
    (buffers : ∀ n, Sound (f.buffer n) (g.buffer n))
    (reads : Operational.Reads id f s g t)
    (lengths : ∀ n, Sound (Showcase.FragmentV1.eval f s (.len n))
      (Showcase.FragmentV1.eval g t (.len n)))
    (publicState : Operational.PublicState s t)
    (sourceAddress : accessAddress p f s buffer index field true = .ok (desc,fld,address,true))
    (evaluated : Showcase.FragmentV1.eval f s expression = .ok value) :
    accessAddress q g t buffer index field true = .ok (desc,fld,address,true) ∧
      Showcase.FragmentV1.eval g t expression = .ok value ∧
      Operational.Reads id f (storedState s desc fld address value site) g (storedState t desc fld address value site) ∧
      Operational.PublicState (storedState s desc fld address value site) (storedState t desc fld address value site) := by
  exact ⟨access layouts buffers reads lengths publicState _ _ _ _ _ sourceAddress,
    CodeContext.eval_same reads lengths _ _ evaluated,reads,Operational.public_store publicState⟩

#print axioms access
#print axioms load
#print axioms store
end SInline.MemoryContext
