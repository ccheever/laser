import SDscan.Split.Quote.LimitHome

/-! [inferred] Preserve the scan-line numeric limit across all actual source
instructions, exposing only the root bound and protection of its home.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the quote bound from its real caller parameter.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem limit_home_step (run : Run 2) (stores : EndStoreInvariant run) (rootLimit : RootLimitInvariant run)
    (state : FragmentV1Machine.State) (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : LimitState run state) :
    LimitHome run (Word.exec (Dead.code i) state) := by
  by_cases root : i = 704
  · subst i
    rw [limit_root_store]
    simpa only [show Recipe.reg (15 : Fin 31) = (15 : Reg) from rfl] using
      limit_home_store run state (reached.frame run state) 15 (rootLimit state reached pc)
  · by_cases direct : frameStore (Dead.code i) = true
    · obtain ⟨size,rt,off,actual⟩ := frame_store_form (Dead.code i) direct
      rcases limit_store_form i bound root size rt off actual with ⟨_atHome,region,stored⟩ | ⟨notHome,rfl,alignment,extent⟩
      · rw [stored]
        simpa only [show Recipe.reg (9 : Fin 31) = (9 : Reg) from rfl] using
          limit_home_store run state (reached.frame run state) 9 (before.known i region pc)
      · apply before.home.after_frame run state _
        have frame := reached.frame run state
        let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
        have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
        have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
        have outside : SPromote.Scope.Outside run.a.frames [0x43c0] (run.a.frames+off) 8 := by
          rw [←encoding]
          apply SPromote.Scope.direct_slot run.a.frames 3238 [0x43c0] run.entry.frameNoWrap
            (by
              intro offset mem
              have eq : offset = 0x43c0 := by simpa using mem
              omega)
            (by
              intro offset mem
              have eq : offset = 0x43c0 := by simpa using mem
              omega) slot
          intro member
          have equal : 8*slot.val = 0x43c0 := by simpa using member
          apply notHome
          apply BitVec.eq_of_toNat_eq
          change off.toNat = 0x43c0
          omega
        intro byte small
        apply home_slot_frame run.a.frames 0x43c0 state (Dead.code i) ?_ byte small
        intro address bytes stored
        rw [actual] at stored
        have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
          simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
        obtain ⟨rfl,rfl⟩ := pair
        rw [frame]
        exact outside
    · apply before.home.after_frame run state _
      intro byte small
      exact home_slot_frame run.a.frames 0x43c0 state (Dead.code i)
        (stores state i reached bound pc (Bool.eq_false_of_ne_true direct)) byte small

theorem limit_known_step (run : Run 2) (flow : SourceFlowInvariant run) (state : FragmentV1Machine.State)
    (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (safe : Word.Safe [Dead.code i] state)
    (before : LimitState run state) : KnownLimit run (Word.exec (Dead.code i) state) := by
  intro j inside afterPC
  have region := of_decide_eq_true (Bool.and_eq_true_iff.mp inside).1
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
    rcases limit_predecessor i j bound edge inside with loaded | ⟨earlier,preserved⟩
    · have actual : Dead.code i = .memory true .x 9 6 (.offset 0x43c0) := of_decide_eq_true loaded
      rw [actual] at safe ⊢
      have permission := safe.1 ⟨true,state.machine.x 6+0x43c0,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
      obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
      have first : state.initialized (state.machine.x 6+0x43c0) = true := by
        simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
      have frame := reached.frame run state
      rw [frame] at first
      have known := before.home first
      have value : (Word.exec (.memory true .x 9 6 (.offset 0x43c0)) state).machine.x 9 = state.machine.mem.readLE (run.a.frames+0x43c0) 8 := by
        have loaded := SShape.Split.Control.load_register state.machine .x (9 : Fin 31) (6 : Fin 31) (.offset 0x43c0)
          trivial (by decide) (9 : Fin 31)
        simpa [Word.exec,Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,BitVec.setWidth_eq,
          show Recipe.reg (9 : Fin 31) = (9 : Reg) from rfl,show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded
      rw [value]
      exact known
    · change ((Arm64.exec (Dead.code i) state.machine).x 9).toNat ≤ _
      rw [preserves9_sound _ preserved state.machine]
      exact before.known i earlier pc

end SDscan.Split.Quote
