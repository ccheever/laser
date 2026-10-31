import SDscan.Split.Quote.SourceHomeWords
import SDscan.Split.Quote.ReadyTheorem
import SDscan.Split.Quote.Descriptor

/-! [inferred] Derive canonical source descriptors from their real root
store and caller copy. The source future activates the quote descriptor's
initialized-word invariant before a nonexhausted scan.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the quote source pointer from actual canonical prefixes.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def KnownSourceZero (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ j, (j = 0 ∨ j = 701) →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j) → state.machine.x 0 = run.a.source

structure SourceHomeState (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  homes : TypedSourceHomes run state
  zero : KnownSourceZero run state

theorem initial_source_home_state (run : Run 2) : SourceHomeState run (sourceInitial run) := by
  refine ⟨initial_source_homes run,?_⟩
  intro j wanted pc
  have bound : j < 4359 := by rcases wanted with rfl | rfl <;> decide
  have equal : 0 = j := source_pc_injective _ 0 j (by decide) bound ((initial_context run).sourcePC.symm.trans pc)
  subst j
  exact run.machine.2.2.1

theorem source_zero_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (safe : Word.Safe [Dead.code i] state) (before : SourceHomeState run state) :
    KnownSourceZero run (Word.exec (Dead.code i) state) := by
  intro j wanted afterPC
  have jb : j < 4359 := by rcases wanted with rfl | rfl <;> decide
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
    obtain ⟨atCopy,atLoad⟩ := source_home_predecessor i j bound edge wanted
    subst j; subst i
    rw [source_load_700] at safe ⊢
    have permission := safe.1 ⟨true,state.machine.x 6+0x4ca0,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
    obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
    have first : state.initialized (state.machine.x 6+0x4ca0) = true := by
      simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
    have frame := reached.frame run state
    rw [frame] at first
    have known := before.homes 0x4ca0 (by simp [sourceHomes]) first
    have loaded := SShape.Split.Control.load_register state.machine .x (0 : Fin 31) (6 : Fin 31) (.offset 0x4ca0)
      trivial (by decide) (0 : Fin 31)
    change (Arm64.exec (.memory true .x 0 6 (.offset 0x4ca0)) state.machine).x 0 = _
    simpa [Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,known,BitVec.setWidth_eq,
      show Recipe.reg (0 : Fin 31) = (0 : Reg) from rfl,show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded

theorem source_homes_step (run : Run 2) (stores : ProtectedStoreInvariant run) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : SourceHomeState run state) :
    TypedSourceHomes run (Word.exec (Dead.code i) state) := by
  by_cases root : i = 0
  · subst i
    rw [source_store_0]
    exact source_homes_store run state before.homes (reached.frame run state) (before.zero 0 (Or.inl rfl) pc) 0x4ca0 (by simp [sourceHomes])
  · by_cases copy : i = 701
    · subst i
      rw [source_store_701]
      exact source_homes_store run state before.homes (reached.frame run state) (before.zero 701 (Or.inr rfl) pc) 0x47c8 (by simp [sourceHomes])
    · have outside := source_home_outside run stores state i reached bound pc root copy
      intro home member
      apply (before.homes home member).after_frame run state _ home
      intro byte small
      exact home_slot_frame run.a.frames home state (Dead.code i)
        (fun address bytes stored => scope_mono _ sourceHomes [home] _ _ (outside address bytes stored)
          (by
            intro offset mem
            have same : offset = home := by simpa using mem
            simpa only [same] using member)) byte small

theorem source_home_state (run : Run 2) (stores : ProtectedStoreInvariant run) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : SourceHomeState run state := by
  have flow := source_flow_of_returns run (source_returns_of_stores run (protected_link_stores run stores))
  apply source_reachable_induction run (SourceHomeState run) (initial_source_home_state run) ?_ state reached
  intro state i reached bound pc safe before
  exact ⟨source_homes_step run stores state i reached bound pc before,source_zero_step run flow state i reached bound pc safe before⟩

theorem source_quote_pointer (run : Run 2) (stores : ProtectedStoreInvariant run) (state : FragmentV1Machine.State)
    (future : Future run state) (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (inside : state.machine.x 11 < state.machine.x 9) : sourcePointer state.machine = run.a.source := by
  have permission := source_descriptor run state future pc inside
  obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
  have first : state.initialized (state.machine.x 6+0x47c8) = true := by
    simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
  rw [future.frame run state] at first
  have known := (source_home_state run stores state future.history).homes 0x47c8 (by simp [sourceHomes]) first
  unfold sourcePointer
  rw [future.frame run state]
  exact known

#print axioms source_quote_pointer
end SDscan.Split.Quote
