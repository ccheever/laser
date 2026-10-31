import SDscan.Split.Quote.ReadyCaps
import SDscan.Split.Quote.LinkMonitor

/-! [inferred] A call-aware initialization invariant advances through every
actual predecessor instruction. A return uses its own pointer capability.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove initialization at a nested-function quote entry.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ReadyKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → readyAt i = true → state.initialized (run.a.frames+0x49f0) = true

structure ReadyInvariant (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  known : ReadyKnown run state
  links : ReadyLinks run state

theorem initial_ready (run : Run 2) : ReadyInvariant run (sourceInitial run) := by
  refine ⟨?_,initial_ready_links run⟩
  intro i bound pc needed
  have equal : 0 = i := source_pc_injective _ 0 i (by decide) bound ((initial_context run).sourcePC.symm.trans pc)
  subst i
  rw [ready_entry] at needed
  contradiction

theorem ready_links_step (run : Run 2) (stores : LinkStoreInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (safe : Word.Safe [Dead.code i] state) (before : ReadyInvariant run state) :
    ReadyLinks run (Word.exec (Dead.code i) state) := by
  rcases link_actions i bound with ⟨off,actual,member⟩ | saved | ⟨kept,noSlot⟩
  · rw [actual]
    have value : (Word.exec (.branch true off) state).machine.x 30 = state.machine.pc+4 := rfl
    have origin : ReturnCap run (Word.exec (.branch true off) state).initialized ((Word.exec (.branch true off) state).machine.x 30) := by
      apply Or.inr
      refine ⟨i+1,member,?_,?_⟩
      · rw [value,pc]
        simp [Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]
      · intro needed
        exact initialized_step _ state _ (before.known i bound pc (ready_call i bound off actual needed))
    exact before.links.after_outside run state _ origin (by intro address bytes impossible; simp [Arm64.Conformance.stores] at impossible)
  · obtain ⟨load,off,actual,alignment,extent,member⟩ := saved
    rw [actual] at safe ⊢
    cases load with
    | false => exact before.links.saved_store run state (reached.frame run state) off alignment extent
    | true =>
      have origin := before.links.saved_load run state (reached.frame run state) off member safe
      exact before.links.after_outside run state _ (origin.mono run _ _ _ (initialized_step _ state))
        (by intro address bytes impossible; simp [Arm64.Conformance.stores] at impossible)
  · have outside := stores state i reached bound pc (by intro off; rw [noSlot]; simp)
    have origin : ReturnCap run state.initialized ((Word.exec (Dead.code i) state).machine.x 30) := by
      change ReturnCap run state.initialized ((Arm64.exec (Dead.code i) state.machine).x 30)
      rw [preserves30_sound _ kept state.machine]
      exact before.links.link
    exact before.links.after_outside run state _ (origin.mono run _ _ _ (initialized_step _ state)) outside

theorem quote_store_initializes (run : Run 2) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) :
    (Word.exec (Dead.code 3200) state).initialized (run.a.frames+0x49f0) = true := by
  have initialized := (SPromote.Ghost.spill_initializes state (30 : Fin 31) (6 : Fin 31) 0x49f0) 0 (by decide)
  rw [frame] at initialized
  rw [quote_saved_instruction]
  have value : (Word.exec (.memory false .x 30 6 (.offset (0x49f0 : Addr))) state).initialized
      (run.a.frames+(0x49f0 : Addr)) = true := by
    simpa only [show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl,
      show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl,BitVec.add_zero,BitVec.ofNat_eq_ofNat] using initialized
  exact value

theorem ready_known_step (run : Run 2) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : ReadyInvariant run state) :
    ReadyKnown run (Word.exec (Dead.code i) state) := by
  intro j jb afterPC needed
  by_cases ret : Dead.code i = .branchReg 30 true
  · have returned : state.machine.x 30 = run.a.imageBase+BitVec.ofNat 64 (4*j) := by
      change (Arm64.exec (Dead.code i) state.machine).pc = _ at afterPC
      rw [ret] at afterPC
      exact afterPC
    rcases before.links.link with host | ⟨next,member,atPC,ready⟩
    · have outside := source_point_outside run state (reached.entry run state) j (by simpa [sourceImage] using jb)
      have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
      rw [input] at outside
      exact False.elim (outside (returned.symm.trans host))
    · have nextBound : next < 4359 := by
        have checked := dead_point_checked i bound
        simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
        have edge : next ∈ Dead.next i := by simpa only [Dead.next,ret] using member
        exact (of_decide_eq_true (List.all_eq_true.mp checked.2 next edge)).1
      have equal : next = j := source_pc_injective _ next j nextBound jb (atPC.symm.trans returned)
      subst next
      exact initialized_step _ state _ (ready needed)
  · have direct : registerBranch (Dead.code i) = false := by
      apply Bool.eq_false_of_ne_true
      intro yes
      exact ret ((origin_point i bound).2.2 yes)
    obtain ⟨next,edge,nextPC⟩ := direct_flow i state.machine run.a.imageBase pc direct (origin_point i bound).1
    have checked := dead_point_checked i bound
    simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    have nextBound := (of_decide_eq_true (List.all_eq_true.mp checked.2 next edge)).1
    have equal : next = j := source_pc_injective _ next j nextBound jb (nextPC.symm.trans afterPC)
    subst next
    rcases ready_edge i j bound edge direct needed with earlier | stored
    · exact initialized_step _ state _ (before.known i bound pc earlier)
    · subst i
      exact quote_store_initializes run state (reached.frame run state)

end SDscan.Split.Quote
