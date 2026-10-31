import SDscan.Split.Quote.SourceN.Active
import SDscan.Split.Quote.BoundHome

/-! [inferred] The logical-length home and selected real root registers
carry upper bounds by n. Only public writes can threaten this home.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive root scan limits from the canonical entry length.
-/
namespace SDscan.Split.Quote.SourceN
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def EntryKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, entryRegion i = true →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → (state.machine.x 1).toNat ≤ run.a.n
def RegisterKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 → known9 i = true →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → (state.machine.x 9).toNat ≤ run.a.n
structure Context (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  entry : EntryKnown run state
  home : BoundHome run 0x4a00 state
  reg : RegisterKnown run state

def StoreInvariant (run : Run 2) : Prop := ∀ state i, SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → frameStore (Dead.code i) = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames [0x4a00] address bytes

theorem initial_context (run : Run 2) : Context run (sourceInitial run) := by
  refine ⟨?_,BoundHome.initial run 0x4a00 (by decide),?_⟩
  · intro i region pc
    have small : i ≤ 1 := of_decide_eq_true region
    have same : 0 = i := source_pc_injective _ 0 i (by decide) (by omega) ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    have value : (sourceInitial run).machine.x 1 = BitVec.ofNat 64 run.a.n := run.machine.2.2.2.1
    rw [value,BitVec.toNat_ofNat]
    exact Nat.mod_le _ _
  · intro i bound known pc
    have same : 0 = i := source_pc_injective _ 0 i (by decide) bound ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
    subst i
    rw [initial9] at known
    contradiction

theorem entry_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : Context run state) :
    EntryKnown run (Word.exec (Dead.code i) state) := by
  intro j wanted afterPC
  have small : j ≤ 1 := of_decide_eq_true wanted
  have edge := source_edge_of_flow run flow state i j reached bound (by omega) pc afterPC
  have present := source_active run flow state reached i bound pc
  obtain ⟨rfl,rfl⟩ := predecessor1 i j bound present edge wanted
  have kept : (Word.exec (Dead.code 0) state).machine.x 1 = state.machine.x 1 := rfl
  rw [kept]
  exact before.entry 0 (by decide) pc

theorem register_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : Context run state) : RegisterKnown run (Word.exec (Dead.code i) state) := by
  intro j jb wanted afterPC
  have edge := source_edge_of_flow run flow state i j reached bound jb pc afterPC
  have present := source_active run flow state reached i bound pc
  rcases predecessor9 i j bound present edge wanted with loaded | ⟨earlier,preserved⟩
  · rw [loaded] at safe ⊢
    simpa only [BitVec.ofNat_eq_ofNat,show Recipe.reg (9 : Fin 31) = (9 : Reg) from rfl] using
      BoundHome.load run 0x4a00 state (reached.frame run state) 9 before.home safe
  · change ((Arm64.exec (Dead.code i) state.machine).x 9).toNat ≤ _
    rw [preserves9_sound _ preserved state.machine]
    exact before.reg i bound earlier pc

end SDscan.Split.Quote.SourceN
