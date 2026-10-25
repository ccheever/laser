import Validator.Showcase.LexerCore.Rules.Structured

/-!
[inferred] Adapted from C1's in-progress rules (read 2026-10-25), for later deduplication.
[inferred] Read-only memory effects compose with arbitrary local updates.
The trace records real reads, while local footprints keep caller cells and
protected parameters intact. This module makes no lexer-specific assumptions.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized reads and effect footprints.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

def ReadEffect (readonly : List Name) (f : Frame) (s t : State) : Prop :=
  LocalEffect f readonly s { t with accesses := s.accesses } ∧
  ∃ delta, t.accesses = delta ++ s.accesses ∧ ∀ e ∈ delta, e.write = false

theorem ReadEffect.localUpdate (h : LocalEffect f readonly s t) : ReadEffect readonly f s t := by
  exact ⟨⟨h.1,h.2.1,h.2.2.1,rfl,h.2.2.2.2⟩, [], by simpa using h.2.2.2.1, by simp⟩

theorem ReadEffect.trans (h : ReadEffect readonly f s t) (k : ReadEffect readonly f t u) :
    ReadEffect readonly f s u := by
  rcases h with ⟨h,ds,hds,hreads⟩
  rcases k with ⟨k,dt,hdt,kreads⟩
  refine ⟨⟨k.1.trans h.1, k.2.1.trans h.2.1, k.2.2.1.trans h.2.2.1, rfl,
    fun cell hc => (k.2.2.2.2.1 cell hc).trans (h.2.2.2.2.1 cell hc),
    fun name hn => (k.2.2.2.2.2 name hn).trans (h.2.2.2.2.2 name hn)⟩,
    dt++ds, by simp [hdt,hds,List.append_assoc], ?_⟩
  intro e he
  rcases List.mem_append.mp he with he | he
  · exact kreads e he
  · exact hreads e he

def readEffectSystem (readonly : List Name) : Symbolic.EffectSystem readonly (ReadEffect readonly) :=
  ⟨ReadEffect.localUpdate, ReadEffect.trans⟩

theorem ReadEffect.record (h : LocalEffect f readonly s t) (noWrite : write = false) :
    ReadEffect readonly f s (recordAccess t b fld addr write site) := by
  refine ⟨⟨h.1,h.2.1,h.2.2.1,rfl,h.2.2.2.2⟩, [⟨b.region,b.role,write,addr,fld.ty.bytes,site⟩], ?_, ?_⟩
  · simp [recordAccess,h.2.2.2.1]
  · simpa using noWrite

theorem agrees_record (h : Symbolic.Agrees f s env) :
    Symbolic.Agrees f (recordAccess s b fld addr write site) env := h

/-- Destination allocation and scalar evaluation are separated from the memory
premise, so a caller can discharge the latter from its own region invariant. -/
theorem symbolic_load (p : Program) (a : EntryInput) (c : Config)
    (shape : c.frame.bindings.map (·.decl) = locals) (distinct : CellDistinct c.frame)
    (agree : Symbolic.Agrees c.frame c.state env)
    (declared : locals.find? (·.name == dst) = some decl)
    (typed : decl.ty.accepts v = true) (unprotected : dst ∉ readonly)
    (address : accessAddress p c.frame c.state buf idx field false = .ok (b,fld,addr,true))
    (value : fld.ty.read c.state.mem addr = v)
    (allowed : AccessAllowed p a c.state ⟨b.region,b.role,false,addr,fld.ty.bytes,check.site⟩) :
    ∃ t, Checked p a (.load dst buf idx field check) c .normal [] t ∧
      t.frame = c.frame ∧ ReadEffect readonly c.frame c.state t.state ∧
      Symbolic.Agrees t.frame t.state ((dst,v)::env) := by
  obtain ⟨binding,hb,hdecl⟩ := binding_of_decl shape declared
  have hw : c.frame.write c.state dst (fld.ty.read c.state.mem addr) =
      .ok (c.state.setCell binding.cell v) := by
    simp [value,Frame.write,hb,hdecl,typed,Bind.bind,Except.bind,Pure.pure,Except.pure]
  exact ⟨_, checked_load p a c address hw allowed ⟨rfl,rfl⟩, rfl,
    ReadEffect.record (localEffect_setCell distinct hb unprotected) rfl,
    agrees_record (Symbolic.agrees_cons agree distinct hb)⟩

#print axioms symbolic_load
end Validator.Showcase.FragmentV1.Hoare.CoreRules
