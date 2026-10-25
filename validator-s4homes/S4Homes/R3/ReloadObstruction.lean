import S4Homes.R3.Contracts

/-!
[inferred] Local evidence for the suspended-register interface request.
These are not a counterexample to the entire StateRel/compiled theorem: they
isolate the exact missing premise in the shared BindingRel and reload rule.
-- @ref LLP 0002.003#118-s4-the-route — undefined values do not imply initialized spill slots.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1 Recipe

/-- An undefined direct binding puts no constraint on machine memory or its
initialization, even when its home has an allocated register. -/
theorem undefined_bindings (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (frame : Frame) (layout : FunctionFrame) (active : Bool)
    (undefined : ∀ binding ∈ frame.bindings, ir.state.cells binding.cell = none)
    (homes : ∀ binding ∈ frame.bindings, ∃ home ∈ layout.homes,
      home.name = binding.decl.name ∧ home.ty = binding.decl.ty ∧ home.indirect = false) :
    BindingRel image a ir s frame layout active := by
  intro binding member
  obtain ⟨home, hm, name, ty, direct⟩ := homes binding member
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · simp only [direct, Bool.false_eq_true, false_implies]
  · intro value defined
    rw [undefined binding member] at defined
    cases defined

/-- A real wide reload, unlike an undefined BindingRel value clause, requires
all eight source bytes to be initialized. -/
theorem direct_reload_requires_initialized (s : FragmentV1Machine.State)
    (r : Fin 31) (offset : Nat)
    (safe : Word.Safe [.memory true .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 offset))] s) :
    SlotInitialized s (s.machine.x 6 + BitVec.ofNat 64 offset) := by
  have access : FragmentV1Machine.AccessAllowed s
      ⟨true, s.machine.x 6 + BitVec.ofNat 64 offset, 8⟩ := by
    apply safe.1
    simp only [Lower.accesses, Arm64.Size.bytes, Arm64.address, read_reg, List.mem_singleton]
  obtain ⟨_, region, _, _, _, _, initialized⟩ := access
  exact initialized

theorem uninitialized_direct_reload_unsafe (s : FragmentV1Machine.State)
    (r : Fin 31) (offset : Nat) (j : Nat) (bound : j < 8)
    (missing : s.initialized (s.machine.x 6 + BitVec.ofNat 64 offset + BitVec.ofNat 64 j) = false) :
    ¬ Word.Safe [.memory true .x (reg r) (reg 6) (.offset (BitVec.ofNat 64 offset))] s := by
  intro safe
  have initialized := direct_reload_requires_initialized s r offset safe j bound
  rw [missing] at initialized
  cases initialized

#print axioms undefined_bindings
#print axioms direct_reload_requires_initialized
#print axioms uninitialized_direct_reload_unsafe
end Validator.Lower.FragmentV1.S4Homes.R3
