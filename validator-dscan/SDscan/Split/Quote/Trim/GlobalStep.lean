import SDscan.Split.Quote.Trim.GlobalData

/-! [inferred] Every actual trim entry has bounded arguments. The checked
body transitions preserve the real end bound through all its iterations.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — establish the actual trimmed-end invariant from source reachability.
-/
namespace SDscan.Split.Quote.Trim
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem start_step (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (ib : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : Context run state) : StartKnown run (Word.exec (Dead.code i) state) := by
  intro j region afterPC
  have jb : j < 4359 := by dsimp [startRegion] at region; omega
  have edge := source_edge_of_flow run flow state i j reached ib jb pc afterPC
  rcases (entry_edges i j ib edge).1 region with ⟨rfl,rfl⟩ | ⟨earlier,preserved⟩
  · rw [code1064] at safe ⊢
    simpa only [BitVec.ofNat_eq_ofNat,show Recipe.reg (9 : Fin 31) = (9 : Reg) from rfl] using
      BoundHome.load run 0x50 state (reached.frame run state) 9 (start_home run flow nStores stores state reached) safe
  · change ((Arm64.exec (Dead.code i) state.machine).x 9).toNat ≤ _
    rw [preserves9_sound _ preserved state.machine]
    exact before.start i earlier pc

theorem body_step (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (ib : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : Context run state) : BodyKnown run (Word.exec (Dead.code i) state) := by
  intro j region afterPC
  have jb : j < 4359 := by dsimp [bodyRegion] at region; omega
  have edge := source_edge_of_flow run flow state i j reached ib jb pc afterPC
  rcases (entry_edges i j ib edge).2 region with ⟨rfl,rfl⟩ | ⟨earlier,inside⟩
  · have bounded : ((Word.exec (Dead.code 1065) state).machine.x 11).toNat ≤ run.a.n := by
      rw [code1065] at safe ⊢
      simpa only [BitVec.ofNat_eq_ofNat,show Recipe.reg (11 : Fin 31) = (11 : Reg) from rfl] using
        BoundHome.load run 0x58 state (reached.frame run state) 11 (end_home run flow nStores stores state reached) safe
    simpa [Facts,lower,alias3] using bounded
  · have lo : 1066 ≤ i := earlier.1
    have beforeFacts := before.body i earlier pc
    have startBound := before.start i (by dsimp [startRegion,bodyRegion] at *; omega) pc
    have maxInput : run.a.n ≤ 16777214 := run.contract.1
    have small : (state.machine.x 9).toNat+3 < 2^64 := by omega
    have preserved := body_preserves9 i lo inside
    have same9 : (Word.exec (Dead.code i) state).machine.x 9 = state.machine.x 9 := by
      exact preserves9_sound _ preserved state.machine
    have direct := (region_flow i lo inside).1
    have control := index_flow i state.machine run.a.imageBase pc direct (origin_point i ib).1
    have bounds := (region_flow i lo inside).2 (nextIndex i state.machine) control.1
    have same : nextIndex i state.machine = j := source_pc_injective _ _ _ (by omega) jb (control.2.symm.trans afterPC)
    have after := step i lo inside (state.machine.x 9).toNat run.a.n small state.machine beforeFacts
    rw [same] at after
    rw [same9]
    exact after

theorem source_context (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (reached : SourceReachable run state) :
    Context run state := by
  apply source_reachable_induction run (Context run) ?_ ?_ state reached
  · constructor
    · intro i region pc
      have same : 0 = i := source_pc_injective _ 0 i (by decide) (by dsimp [startRegion] at region; omega) ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
      dsimp [startRegion] at region
      omega
    · intro i region pc
      have same : 0 = i := source_pc_injective _ 0 i (by decide) (by dsimp [bodyRegion] at region; omega) ((SDscan.Split.Quote.initial_context run).sourcePC.symm.trans pc)
      dsimp [bodyRegion] at region
      omega
  · intro state i reached bound pc safe before
    exact ⟨start_step run flow nStores stores state i reached bound pc safe before,
      body_step run flow nStores stores state i reached bound pc safe before⟩

theorem result_payload (run : Run 2) (flow : SourceFlowInvariant run) (nStores : SourceN.StoreInvariant run)
    (stores : HomeStoreInvariant run numericHomes) (state : FragmentV1Machine.State) (reached : SourceReachable run state)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*1248)) : (state.machine.x 11).toNat ≤ run.a.n :=
  ((source_context run flow nStores stores state reached).body 1248 (by constructor <;> decide) pc).2.1

#print axioms result_payload
end SDscan.Split.Quote.Trim
