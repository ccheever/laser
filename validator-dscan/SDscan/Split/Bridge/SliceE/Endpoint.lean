import SDscan.Split.Bridge.Slices
import SShape.Split.Control.Proof
import SShape.Split.Memory.Proof
import SShape.Split.Values.Proof

/-! [inferred] Extract the endpoint of the same exhausted identifier replay.
The closed shape rows supply its source endpoint; the shared relation retains
the output ghosts and full vector ABI that scalar exit liveness cannot supply.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve every endpoint field at the actual replay state.
-/
namespace SDscan.Split.Bridge.SliceE
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem shape_endpoint (old : SShape.Run) :
    ReplayEndpoint 0 old.a old.target old.observation (Word.execute old.shaped old.target) := by
  have control := SShape.Split.Control.proof old
  have values := SShape.Split.Values.proof old
  exact ⟨control.2,
    SShape.Endpoint.observation old values.1 (SShape.Split.Memory.proof old),
    SShape.Endpoint.abi old control.1 values.2.2 values.2.1⟩

theorem exit_callee_demand (r : Fin 31) (lower : 18 ≤ r.val) :
    InlineIdent.replayExit.testBit r.val = true := by
  rw [InlineIdent.replayExit,InlineIdent.keyBits_bit,List.contains_iff_mem]
  by_cases reserved : r.val = 18
  · exact List.mem_append_left _ (by simp [reserved])
  · apply List.mem_append_right
    exact List.mem_map.mpr ⟨r.val-19,List.mem_range.mpr (by omega),by omega⟩

theorem entry_register (c : IdentifierContext) (r : Fin 31) :
    c.old.target.entry.machine.x r = c.run.target.entry.machine.x r := by
  rw [c.initial,c.run.entry.canonical]
  rfl

theorem entry_stack (c : IdentifierContext) :
    c.old.target.entry.machine.sp = c.run.target.entry.machine.sp := by
  rw [c.initial,c.run.entry.canonical]
  rfl

theorem entry_vector (c : IdentifierContext) (r : Fin 32) :
    c.old.target.entry.machine.v r = c.run.target.entry.machine.v r := by
  rw [c.initial,c.run.entry.canonical]
  rfl

theorem proof : ESlice := by
  intro c slots _good target related
  have exhausted : IdentifierExit c target := by
    rcases related.boundary with terminal | interior
    · exact terminal.2
    · exact False.elim (interior.1 rfl)
  have source := shape_endpoint c.old
  have registers (r : Fin 31) (needed : InlineIdent.replayExit.testBit r.val = true) :
      (Word.execute c.old.shaped c.old.target).machine.x r = target.machine.x r :=
    InlineIdent.replay_live_register _ _ _ exhausted.live r needed
  refine ⟨related.pc.symm.trans (source.returned.trans (entry_register c 30)),?_,?_⟩
  · have observed := source.observed
    change observeChecked c.old.a (Word.execute c.old.shaped c.old.target).machine.mem
      (Word.execute c.old.shaped c.old.target).initialized
      ((Word.execute c.old.shaped c.old.target).machine.x 0).toNat
      ((Word.execute c.old.shaped c.old.target).machine.x 1).toNat
      ((Word.execute c.old.shaped c.old.target).machine.x 2).toNat = some c.old.observation at observed
    change observeChecked c.old.a target.machine.mem target.initialized
      (target.machine.x 0).toNat (target.machine.x 1).toNat (target.machine.x 2).toNat =
        some c.old.observation
    rw [←registers 0 (by decide),←registers 1 (by decide),←registers 2 (by decide)]
    exact SPromote.Observation.checked c.old.a _ target exhausted.tokens exhausted.refusals
      _ _ _ c.old.observation observed
  · refine ⟨related.stack.symm.trans (source.abi.1.trans (entry_stack c)),
      (registers 30 (exit_callee_demand 30 (by decide))).symm.trans
        (source.abi.2.1.trans (entry_register c 30)),
      (registers 18 (exit_callee_demand 18 (by decide))).symm.trans
        (source.abi.2.2.1.trans (entry_register c 18)),?_,?_⟩
    · intro r lower upper
      exact (registers r (exit_callee_demand r (by omega))).symm.trans
        ((source.abi.2.2.2.1 r lower upper).trans (entry_register c r))
    · intro r lower upper
      exact (related.vectors r lower upper).symm.trans
        ((source.abi.2.2.2.2 r lower upper).trans (entry_vector c r))

end SDscan.Split.Bridge.SliceE
