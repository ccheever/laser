import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[inferred] Successful scalar memory transitions expose the exact evaluated
address, value and logged access. The safety premise authorizes that same
access, including initialized loads; it is not an unchecked recipe precondition.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive word-memory obligations from the actual source transition.
-/
namespace Validator.Lower.FragmentV1.Simulation.Statements
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

private theorem perform_ok {p : Program} {ir next : Config}
    (h : step p ir = .next next) : perform p ir = .ok (.next next) := by
  unfold step at h
  cases hp : perform p ir <;> simp_all

theorem load_source (p : Program) (ir next : Config) (rest : List Task)
    (destination buffer : Name) (index : Expr) (field : Name) (check : Check)
    (h : step p {ir with todo := .stmt (.load destination buffer index field check) :: rest} = .next next) :
    ∃ b fld addr state,
      accessAddress p ir.frame ir.state buffer index field false = .ok (b, fld, addr, true) ∧
      ir.frame.write ir.state destination (fld.ty.read ir.state.mem addr) = .ok state ∧
      next = {ir with state := recordAccess state b fld addr false check.site, todo := rest} := by
  have hp := perform_ok h
  simp only [perform, performStmt] at hp
  obtain ⟨tuple, ha, hp⟩ := (bind_ok _ _ _).mp hp
  rcases tuple with ⟨b, fld, addr, ok⟩
  cases ok with
  | false => cases hp
  | true =>
    obtain ⟨state, hs, hp⟩ := (bind_ok _ _ _).mp hp
    exact ⟨b, fld, addr, state, ha, hs, (Transition.next.inj (Except.ok.inj hp)).symm⟩

theorem store_source (p : Program) (ir next : Config) (rest : List Task)
    (buffer : Name) (index : Expr) (field : Name) (expr : Expr) (check : Check)
    (h : step p {ir with todo := .stmt (.store buffer index field expr check) :: rest} = .next next) :
    ∃ b fld addr value,
      accessAddress p ir.frame ir.state buffer index field true = .ok (b, fld, addr, true) ∧
      Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value ∧ fld.ty.accepts value = true ∧
      next = {ir with
        state := recordAccess
          (({ir.state with mem := value.write ir.state.mem addr}).markInitialized addr fld.ty.bytes)
          b fld addr true check.site
        todo := rest} := by
  have hp := perform_ok h
  simp only [perform, performStmt] at hp
  obtain ⟨tuple, ha, hp⟩ := (bind_ok _ _ _).mp hp
  rcases tuple with ⟨b, fld, addr, ok⟩
  cases ok with
  | false => cases hp
  | true =>
    obtain ⟨value, hv, hp⟩ := (bind_ok _ _ _).mp hp
    by_cases ht : fld.ty.accepts value = true
    · simp only [ht, Bool.not_true, Bool.false_eq_true, ite_false] at hp
      exact ⟨b, fld, addr, value, ha, hv, ht, (Transition.next.inj (Except.ok.inj hp)).symm⟩
    · have hf : fld.ty.accepts value = false := Bool.eq_false_iff.mpr ht
      simp [hf] at hp

theorem load_allowed (p : Program) (a : EntryInput) (ir next : Config) (rest : List Task)
    (destination buffer : Name) (index : Expr) (field : Name) (check : Check)
    (h : step p {ir with todo := .stmt (.load destination buffer index field check) :: rest} = .next next)
    (safe : SafeTransition p a ir.state next.state) :
    ∃ b fld addr state,
      accessAddress p ir.frame ir.state buffer index field false = .ok (b, fld, addr, true) ∧
      ir.frame.write ir.state destination (fld.ty.read ir.state.mem addr) = .ok state ∧
      next = {ir with state := recordAccess state b fld addr false check.site, todo := rest} ∧
      AccessAllowed p a ir.state ⟨b.region, b.role, false, addr, fld.ty.bytes, check.site⟩ := by
  obtain ⟨b, fld, addr, state, ha, hw, hn⟩ := load_source p ir next rest destination buffer index field check h
  refine ⟨b, fld, addr, state, ha, hw, hn, ?_⟩
  apply safe_logged_access (he := ?_) safe
  obtain ⟨binding, _, _, rfl⟩ := write_effect hw
  rw [hn]
  rfl

theorem store_allowed (p : Program) (a : EntryInput) (ir next : Config) (rest : List Task)
    (buffer : Name) (index : Expr) (field : Name) (expr : Expr) (check : Check)
    (h : step p {ir with todo := .stmt (.store buffer index field expr check) :: rest} = .next next)
    (safe : SafeTransition p a ir.state next.state) :
    ∃ b fld addr value,
      accessAddress p ir.frame ir.state buffer index field true = .ok (b, fld, addr, true) ∧
      Showcase.FragmentV1.eval ir.frame ir.state expr = .ok value ∧ fld.ty.accepts value = true ∧
      next = {ir with
        state := recordAccess
          (({ir.state with mem := value.write ir.state.mem addr}).markInitialized addr fld.ty.bytes)
          b fld addr true check.site
        todo := rest} ∧
      AccessAllowed p a ir.state ⟨b.region, b.role, true, addr, fld.ty.bytes, check.site⟩ := by
  obtain ⟨b, fld, addr, value, ha, hv, ht, hn⟩ := store_source p ir next rest buffer index field expr check h
  refine ⟨b, fld, addr, value, ha, hv, ht, hn, ?_⟩
  apply safe_logged_access (he := ?_) safe
  rw [hn]
  rfl

#print axioms load_allowed
#print axioms store_allowed
end Validator.Lower.FragmentV1.Simulation.Statements
