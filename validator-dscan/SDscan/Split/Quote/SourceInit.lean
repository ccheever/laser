import SDscan.Split.Quote.SourceInitChecks
import SDscan.Split.Quote.ReadyTheorem

/-! [inferred] Link-home initialization entails source-descriptor
initialization. The caller setup establishes the descriptor first, and
ordinary stores cannot initialize the saved LR home.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — activate source descriptor payload invariants at all quote entries.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SourceInitKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ j,
  sourceInitRegion j = true → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j) →
    state.initialized (run.a.frames+0x47c8) = true

theorem source_init_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : SourceInitKnown run state) :
    SourceInitKnown run (Word.exec (Dead.code i) state) := by
  intro j inside afterPC
  have region := of_decide_eq_true inside
  have jb : j < 4359 := by omega
  rcases flow state i reached bound pc with returned | ⟨next,edge,nextPC⟩
  · have outside := source_point_outside run state (reached.entry run state) j (by simpa [sourceImage] using jb)
    have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
    rw [input] at outside
    exact False.elim (outside (afterPC.symm.trans returned))
  · have checked := dead_point_checked i bound
    simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    have nextBound := (of_decide_eq_true (List.all_eq_true.mp checked.2 next edge)).1
    have equal : next = j := source_pc_injective _ next j nextBound jb (nextPC.symm.trans afterPC)
    subst next
    rcases source_init_predecessor i j bound edge inside with earlier | stored
    · exact initialized_step _ state _ (before i earlier pc)
    · subst i
      have initialized := (SPromote.Ghost.spill_initializes state (0 : Fin 31) (6 : Fin 31) 0x47c8) 0 (by decide)
      rw [reached.frame run state] at initialized
      rw [source_store_701]
      simpa only [show Recipe.reg (0 : Fin 31) = (0 : Reg) from rfl,
        show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl,BitVec.add_zero,BitVec.ofNat_eq_ofNat] using initialized

theorem source_init_known (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : SourceInitKnown run state := by
  apply source_reachable_induction run (SourceInitKnown run) ?_ ?_ state reached
  · intro j inside pc
    have region := of_decide_eq_true inside
    have same : 0 = j := source_pc_injective _ 0 j (by decide) (by omega) ((initial_context run).sourcePC.symm.trans pc)
    omega
  · intro state i reached bound pc _safe before
    exact source_init_step run flow state i reached bound pc before

theorem quote_saved_ghost (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (different : i ≠ 3200) :
    (Word.exec (Dead.code i) state).initialized (run.a.frames+0x49f0) = state.initialized (run.a.frames+0x49f0) := by
  have frame : ∀ byte, byte < 8 →
      (Word.exec (Dead.code i) state).machine.mem (run.a.frames+0x49f0+BitVec.ofNat 64 byte) = state.machine.mem (run.a.frames+0x49f0+BitVec.ofNat 64 byte) ∧
      (Word.exec (Dead.code i) state).initialized (run.a.frames+0x49f0+BitVec.ofNat 64 byte) = state.initialized (run.a.frames+0x49f0+BitVec.ofNat 64 byte) := by
    rcases link_actions i bound with ⟨off,actual,_member⟩ | saved | ⟨_kept,noSlot⟩
    · intro byte small
      exact SPromote.MemoryFrame.no_stores (fun _ => True) (Dead.code i) state (by rw [actual]; rfl) _ trivial
    · obtain ⟨load,off,actual,alignment,extent,_member⟩ := saved
      cases load with
      | true =>
        intro byte small
        exact SPromote.MemoryFrame.no_stores (fun _ => True) (Dead.code i) state (by rw [actual]; rfl) _ trivial
      | false =>
        let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
        have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
        have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
        have distinct : (0x49f0 : Nat) ≠ 8*slot.val := by
          intro equal
          have same : off = (0x49f0 : Addr) := by apply BitVec.eq_of_toNat_eq; change off.toNat = 0x49f0; omega
          have atHome : linkSlot (Dead.code i) = some (false,0x49f0) := by rw [actual,same]; rfl
          exact different (quote_saved_unique i bound atHome)
        intro byte small
        rw [actual,←encoded]
        exact STune.Split.Control.link_store_other run.a.frames state slot (reached.frame run state)
          run.entry.frameNoWrap 0x49f0 quote_saved_member distinct byte small
    · have outside := stores state i reached bound pc (by intro off; rw [noSlot]; simp)
      intro byte small
      exact STune.Split.Control.link_slot_frame _ state (Dead.code i) outside 0x49f0 quote_saved_member byte small
  simpa only [BitVec.add_zero] using (frame 0 (by decide)).2

def SourceInitIfSaved (run : Run 2) (state : FragmentV1Machine.State) : Prop :=
  state.initialized (run.a.frames+0x49f0) = true → state.initialized (run.a.frames+0x47c8) = true

theorem source_init_if_saved (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : SourceInitIfSaved run state := by
  have flow := source_flow_of_returns run (source_returns_of_stores run stores)
  apply source_reachable_induction run (SourceInitIfSaved run) ?_ ?_ state reached
  · intro initialized
    have absent : (sourceInitial run).initialized (run.a.frames+0x49f0) = false := by
      apply SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract
      have nowrap := run.entry.frameNoWrap
      change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
      have address : (run.a.frames+(0x49f0 : Addr)).toNat = run.a.frames.toNat+0x49f0 := Lower.add_toNat run.a.frames 0x49f0 (by omega)
      change run.a.frames.toNat ≤ (run.a.frames+0x49f0).toNat ∧ (run.a.frames+0x49f0).toNat < run.a.frames.toNat+25904
      rw [address]
      omega
    rw [absent] at initialized
    contradiction
  · intro state i reached bound pc _safe before initialized
    by_cases stored : i = 3200
    · subst i
      exact initialized_step _ state _ (source_init_known run flow state reached 3200 (by decide +kernel) pc)
    · have first := quote_saved_ghost run stores state i reached bound pc stored
      exact initialized_step _ state _ (before (first.symm.trans initialized))

theorem source_quote_initialized (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3669)) :
    state.initialized (run.a.frames+0x47c8) = true :=
  source_init_if_saved run stores state reached ((source_ready run stores state reached).known 3669 (by decide) pc ready_quote)

#print axioms source_quote_initialized
end SDscan.Split.Quote
