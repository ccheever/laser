import Validator.Showcase.LexerCore.Rules.Paths

/-!
[inferred] Adapted from C1's in-progress generic rules (read 2026-10-25); local copy for later deduplication.
[inferred] Successful atomic instruction rules. Access rules retain both the
IR address check and the separate region/initialization safety obligation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked operations and annotations.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules

theorem checked_guard (p : Program) (a : EntryInput) (c : Config)
    (h : evalBool c.frame c.state e = .ok true) :
    Checked p a (.guard e site code) c .normal [] c := by
  apply checked_step p a c c
  · simp only [step, perform, performStmt, h]; rfl
  · rfl
  · rfl
  · exact Or.inl rfl
  · exact immutable_refl p a _

theorem checked_fact (p : Program) (a : EntryInput) (c : Config) (fact : Fact)
    (h : evalBool c.frame c.state fact.proposition = .ok true) :
    Checked p a (.fact fact) c .normal [] c := by
  apply checked_step p a c c
  · simp only [step, perform, performStmt, h]; rfl
  · rfl
  · rfl
  · exact Or.inl rfl
  · exact immutable_refl p a _

theorem checked_invariant (p : Program) (a : EntryInput) (c : Config) (clause : Clause)
    (h : evalBool c.frame c.state clause.proposition = .ok true) :
    Checked p a (.invariant clause) c .normal [] c := by
  apply checked_step p a c c
  · simp only [step, perform, performStmt, h]; rfl
  · rfl
  · rfl
  · exact Or.inl rfl
  · exact immutable_refl p a _

theorem checked_load (p : Program) (a : EntryInput) (c : Config)
    (address : accessAddress p c.frame c.state buf idx field false = .ok (b,fld,addr,true))
    (write : c.frame.write c.state dst (fld.ty.read c.state.mem addr) = .ok s)
    (allowed : AccessAllowed p a c.state ⟨b.region,b.role,false,addr,fld.ty.bytes,check.site⟩)
    (unchanged : s.mem = c.state.mem ∧ s.accesses = c.state.accesses) :
    Checked p a (.load dst buf idx field check) c .normal []
      { c with state := recordAccess s b fld addr false check.site } := by
  apply checked_step p a c _
  · simp only [step, perform, performStmt, address, Bind.bind, Except.bind, Bool.not_true,
      Bool.false_eq_true, ↓reduceIte, write]; rfl
  · rfl
  · rfl
  · exact Or.inr ⟨_, by simp [recordAccess, unchanged.2], allowed⟩
  · change ImmutablePreserved p a c.state.mem s.mem
    rw [unchanged.1]; exact immutable_refl p a _

theorem checked_store (p : Program) (a : EntryInput) (c : Config)
    (address : accessAddress p c.frame c.state buf idx field true = .ok (b,fld,addr,true))
    (value : eval c.frame c.state expr = .ok v) (typed : fld.ty.accepts v = true)
    (allowed : AccessAllowed p a c.state ⟨b.region,b.role,true,addr,fld.ty.bytes,check.site⟩)
    (immutable : ImmutablePreserved p a c.state.mem (v.write c.state.mem addr)) :
    Checked p a (.store buf idx field expr check) c .normal []
      { c with state := (recordAccess (({ c.state with mem := v.write c.state.mem addr }).markInitialized addr fld.ty.bytes)
        b fld addr true check.site) } := by
  apply checked_step p a c _
  · simp only [step, perform, performStmt, address, Bind.bind, Except.bind, Bool.not_true,
      Bool.false_eq_true, ↓reduceIte, value, typed]; rfl
  · rfl
  · rfl
  · exact Or.inr ⟨_, rfl, allowed⟩
  · exact immutable

#print axioms checked_load
#print axioms checked_store
end Validator.Showcase.FragmentV1.Hoare.CoreRules
