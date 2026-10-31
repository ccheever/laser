import SDscan.Split.Quote.SourceN.State

/-! [inferred] All actual length-home stores use the entry length or a
previously bounded x9; other private stores frame the initialized word.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the root bound through actual reloads and calls.
-/
namespace SDscan.Split.Quote.SourceN
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem home_step (run : Run 2) (flow : SourceFlowInvariant run) (stores : StoreInvariant run)
    (state : FragmentV1Machine.State) (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : Context run state) :
    BoundHome run 0x4a00 (Word.exec (Dead.code i) state) := by
  by_cases direct : frameStore (Dead.code i) = true
  · obtain ⟨size,rt,off,actual⟩ := frame_store_form (Dead.code i) direct
    have present := source_active run flow state reached i bound pc
    obtain ⟨rfl,alignment,extent,payload⟩ := direct_form i bound present size rt off actual
    by_cases atHome : off = 0x4a00
    · rcases payload atHome with ⟨rfl,rfl⟩ | ⟨rfl,known⟩
      · rw [actual,atHome]
        simpa only [BitVec.ofNat_eq_ofNat,show Recipe.reg (1 : Fin 31) = (1 : Reg) from rfl] using
          BoundHome.store run 0x4a00 state (reached.frame run state) 1 (before.entry 1 (by decide) pc)
      · rw [actual,atHome]
        simpa only [BitVec.ofNat_eq_ofNat,show Recipe.reg (9 : Fin 31) = (9 : Reg) from rfl] using
          BoundHome.store run 0x4a00 state (reached.frame run state) 9 (before.reg i bound known pc)
    · apply BoundHome.after_frame run 0x4a00 state _ before.home
      have outside := other_private_scope run 0x4a00 (by decide) (by decide) off alignment extent atHome
      intro byte small
      apply home_slot_frame run.a.frames 0x4a00 state (Dead.code i) ?_ byte small
      intro address bytes stored
      rw [actual] at stored
      have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
        simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
      obtain ⟨rfl,rfl⟩ := pair
      rw [reached.frame run state]
      exact outside
  · apply BoundHome.after_frame run 0x4a00 state _ before.home
    intro byte small
    exact home_slot_frame run.a.frames 0x4a00 state (Dead.code i)
      (stores state i reached bound pc (Bool.eq_false_of_ne_true direct)) byte small

theorem source_context (run : Run 2) (flow : SourceFlowInvariant run) (stores : StoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state) : Context run state := by
  apply source_reachable_induction run (Context run) (initial_context run) ?_ state reached
  intro state i reached bound pc safe before
  exact ⟨entry_step run flow state i reached bound pc before,
    home_step run flow stores state i reached bound pc before,
    register_step run flow state i reached bound pc safe before⟩

theorem root_length_bound (run : Run 2) (flow : SourceFlowInvariant run) (stores : StoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state) (i : Nat) (bound : i < 4359)
    (known : known9 i = true) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) :
    (state.machine.x 9).toNat ≤ run.a.n := (source_context run flow stores state reached).reg i bound known pc

#print axioms root_length_bound
end SDscan.Split.Quote.SourceN
