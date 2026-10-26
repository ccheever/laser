import S4Shape.Callee.Assembly
import S4Shape.V2.ScanValueEntry
import S4Shape.V2.ScanValueSupport

-- @ref LLP 0002.003#118-s4-the-route — initialize unchanged-body replay from the existing EntryPair, including every unassigned private local.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare

def ReadEqual (f : Frame) (s : State) (g : Frame) (t : State) : Prop :=
  ∀ name, f.read s name = g.read t name

theorem entry_reads_equal (entries : EntryPair fn fn visible c d) :
    ReadEqual c.frame c.state d.frame d.state := by
  intro name
  by_cases formal : name ∈ fn.params.flatMap paramNames
  · exact entries.formals name formal
  · have declarations : c.frame.bindings.map (·.decl) = d.frame.bindings.map (·.decl) :=
      entries.frozenReady.2.2.1.trans entries.variantReady.2.2.1.symm
    have same := congrArg (fun ds : List Local => ds.find? (·.name == name)) declarations
    simp only [List.find?_map,Function.comp_def] at same
    cases hc : c.frame.bindings.find? (·.decl.name == name) with
    | none =>
      cases hd : d.frame.bindings.find? (·.decl.name == name) with
      | none => simp only [Frame.read,Frame.binding,hc,hd,Option.toExcept,Bind.bind,Except.bind]
      | some e => simp only [hc,hd,Option.map_none,Option.map_some] at same; contradiction
    | some b =>
      cases hd : d.frame.bindings.find? (·.decl.name == name) with
      | none => simp only [hc,hd,Option.map_none,Option.map_some] at same; contradiction
      | some e =>
        have namedF : b.decl.name = name := by simpa using List.find?_some hc
        have namedV : e.decl.name = name := by simpa using List.find?_some hd
        have emptyF := entries.frozenReady.2.2.2.2.2.2.2.1 b
          (List.mem_of_find?_eq_some hc) (by simpa only [namedF] using formal)
        have emptyV := entries.variantReady.2.2.2.2.2.2.2.1 e
          (List.mem_of_find?_eq_some hd) (by simpa only [namedV] using formal)
        simp only [Frame.read,Frame.binding,hc,hd,Option.toExcept,Bind.bind,Except.bind,emptyF,emptyV]

theorem effect_refl (ready : FrameReady fn c) (writes : Addr → Prop) (mutable : List Name) :
    Effect fn c c writes mutable := by
  refine ⟨rfl,rfl,Nat.le_refl _,ready.2.2.2.2.2.2.2.2.1,?_,?_,?_,?_,[] ,?_,?_⟩
  · intro addr outside
    exact ⟨rfl,rfl⟩
  · intro addr initialized
    exact initialized
  · intros
    rfl
  · intros
    rfl
  · rfl
  · simp

theorem paired_assignment_reads (reads : ReadEqual f s g t)
    (distinctF : CellDistinct f) (distinctV : CellDistinct g)
    (source : f.binding name = .ok b) (target : g.binding name = .ok e) (value : Value) :
    ReadEqual f (s.setCell b.cell value) g (t.setCell e.cell value) := by
  intro query
  by_cases same : query = name
  · subst query
    rw [read_setCell_same source,read_setCell_same target]
  · rw [read_setCell_other distinctF source same,read_setCell_other distinctV target same]
    exact reads query

/-- Length agreement is restricted to declared buffer formals and constants.
Extra supplied descriptors are deliberately not required to agree. -/
theorem entry_declared_lengths (entries : EntryPair fn fn visible c d) :
    ∀ name, V2.ScanValues.DeclaredBuffer fn name →
      eval c.frame c.state (.len name) = eval d.frame d.state (.len name) := by
  intro name declared
  have buffers := V2.ScanValues.entry_buffer_equal entries declared
  simp only [eval,buffers]

#print axioms entry_reads_equal
#print axioms effect_refl
#print axioms paired_assignment_reads
end S4Shape.Callee
