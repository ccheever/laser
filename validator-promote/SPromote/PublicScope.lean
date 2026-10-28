import SPromote.SourceFootprint

/-!
[inferred] Public access scope excludes direct frame operations and borrowed
loads/stores through x16. The pointer checker discharges the latter separately.
-- @ref LLP 0002.003#118-s4-the-route — isolate source public-access provenance from borrowed-pointer execution.
-/
namespace SPromote.PublicScope
open Validator Showcase.FragmentV1 Lower.FragmentV1

def Primitive (frame code : Addr) (instruction : Arm64.Instr) (source : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory _ _ _ base _ =>
    if base.toNat = 6 ∨ base.toNat = 16 then True else
      ∀ event ∈ Lower.accesses instruction source.machine,
        ∀ byte, byte < event.bytes → Boundary.DataByte frame code (event.addr+BitVec.ofNat 64 byte)
  | _ => True

def Path (frame code : Addr) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,source => Primitive frame code instruction source ∧ Path frame code rest (Word.exec instruction source)

def Scoped (frame code : Addr) (fuel : Nat) (source : FragmentV1Machine.State) : Prop :=
  ∀ k, k < fuel → ∀ state, FragmentV1Machine.run k source = some state →
    ∀ instruction, Arm64.decode (state.machine.mem.readLE state.machine.pc 4) = some instruction →
      Primitive frame code instruction state

theorem tail (frame code : Addr) (fuel : Nat) (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (decoded : Arm64.decode (source.machine.mem.readLE source.machine.pc 4) = some instruction)
    (scope : Scoped frame code (fuel+1) source) : Scoped frame code fuel (Word.exec instruction source) := by
  intro k bound state executed next nextDecoded
  have combined : FragmentV1Machine.run (k+1) source = some state := by
    change (FragmentV1Machine.step source).bind (FragmentV1Machine.run k) = some state
    rw [Word.step_eq source instruction decoded]
    exact executed
  exact scope (k+1) (by omega) state combined next nextDecoded

theorem path (frame code : Addr) (instructions : List Arm64.Instr) (source : FragmentV1Machine.State)
    (decoded : Word.Decodes instructions source) (scope : Scoped frame code instructions.length source) : Path frame code instructions source := by
  induction instructions generalizing source with
  | nil => trivial
  | cons instruction rest ih =>
    exact ⟨scope 0 (by simp) source rfl instruction decoded.1,
      ih (Word.exec instruction source) decoded.2 (tail frame code rest.length source instruction decoded.1 scope)⟩

#print axioms path
end SPromote.PublicScope
