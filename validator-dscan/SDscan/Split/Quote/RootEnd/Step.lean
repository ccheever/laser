import SDscan.Split.Quote.RootEnd.Semantics

/-! [inferred] Real root end loads and saves preserve the numeric certificate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — activate only bounded live end values.
-/
namespace SDscan.Split.Quote.RootEnd
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem home_kept (run : Run 2) (stores : StoreInvariant run) (state : FragmentV1Machine.State) (i : Nat)
    (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (notSaved : storeSaved (Dead.code i) = false) :
    (Word.exec (Dead.code i) state).machine.mem.readLE (run.a.frames+0x4aa0) 8 = state.machine.mem.readLE (run.a.frames+0x4aa0) 8 := by
  apply Lower.readLE_congr
  intro byte small
  apply (home_slot_frame run.a.frames 0x4aa0 state (Dead.code i) ?_ byte small).1
  by_cases direct : frameStore (Dead.code i) = true
  · obtain ⟨size,rt,off,actual⟩ := frame_store_form (Dead.code i) direct
    obtain ⟨rfl,alignment,extent,different⟩ := direct_form i bound size rt off actual notSaved
    let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
    have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
    have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have outside : SPromote.Scope.Outside run.a.frames [0x4aa0] (run.a.frames+off) 8 := by
      rw [←encoding]
      apply SPromote.Scope.direct_slot run.a.frames 3238 [0x4aa0] run.entry.frameNoWrap
        (by
          intro offset mem
          have same : offset = 0x4aa0 := by simpa using mem
          omega)
        (by
          intro offset mem
          have same : offset = 0x4aa0 := by simpa using mem
          omega) slot
      intro mem
      have same : 8*slot.val = 0x4aa0 := by simpa using mem
      apply different
      apply BitVec.eq_of_toNat_eq
      change off.toNat = 0x4aa0
      omega
    intro address bytes stored
    rw [actual] at stored
    have pair : address = state.machine.x 6+off ∧ bytes = 8 := by
      simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,Arm64.Size.bytes] using stored
    obtain ⟨rfl,rfl⟩ := pair
    rw [reached.frame run state]
    exact outside
  · exact stores state i reached bound pc (Bool.eq_false_of_ne_true direct)

theorem loaded_15 (run : Run 2) (state : FragmentV1Machine.State) (frame : state.machine.x 6 = run.a.frames) (off : Addr) :
    (Word.exec (.memory true .x 15 6 (.offset off)) state).machine.x 15 = state.machine.mem.readLE (run.a.frames+off) 8 := by
  have loaded := SShape.Split.Control.load_register state.machine .x (15 : Fin 31) (6 : Fin 31) (.offset off)
    trivial (by decide) (15 : Fin 31)
  simpa [Word.exec,Arm64.address,Recipe.read_reg,Arm64.State.readX,Arm64.Size.bytes,frame,BitVec.setWidth_eq,
    show Recipe.reg (15 : Fin 31) = (15 : Reg) from rfl,show Recipe.reg (6 : Fin 31) = (6 : Reg) from rfl] using loaded

theorem transfer_sound (run : Run 2) (stores : StoreInvariant run) (trimmed : TrimResultInvariant run)
    (facts : Facts) (state : FragmentV1Machine.State) (i : Nat) (reached : SourceReachable run state)
    (bound : i < 4359) (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : Meaning run facts state) :
    Meaning run (transfer i facts) (Word.exec (Dead.code i) state) := by
  refine ⟨?_,?_⟩
  · intro wanted
    by_cases produced : i = 128
    · subst i
      have actual : Dead.code 128 = .memory true .x 15 6 (.offset 0x450) := by decide +kernel
      rw [actual,loaded_15 run state (reached.frame run state)]
      exact trimmed state reached pc
    · by_cases loaded : loadSaved (Dead.code i) = true
      · have old : facts.saved = true := by simpa only [transfer,produced,ite_false,loaded,ite_true] using wanted
        rw [load_form _ loaded,loaded_15 run state (reached.frame run state)]
        exact before.2 old
      · have parts : preserves (Dead.code i) = true ∧ facts.register = true := by
          simpa only [transfer,produced,ite_false,Bool.eq_false_of_ne_true loaded,Bool.false_eq_true,ite_false,Bool.and_eq_true] using wanted
        change ((Arm64.exec (Dead.code i) state.machine).x 15).toNat ≤ _
        rw [preserves_sound _ parts.1 state.machine]
        exact before.1 parts.2
  · intro wanted
    by_cases stored : storeSaved (Dead.code i) = true
    · have old : facts.register = true := by simpa only [transfer,stored,ite_true] using wanted
      rw [store_form _ stored]
      have spilled := SPromote.Ghost.spilled_value state.machine (15 : Fin 31) 0x4aa0
      rw [reached.frame run state] at spilled
      have value : (Word.exec (.memory false .x 15 6 (.offset 0x4aa0)) state).machine.mem.readLE (run.a.frames+0x4aa0) 8 = state.machine.x 15 := by
        simpa only [Word.exec,BitVec.ofNat_eq_ofNat,show Recipe.reg (15 : Fin 31) = (15 : Reg) from rfl] using spilled
      rw [value]
      exact before.1 old
    · have old : facts.saved = true := by simpa only [transfer,Bool.eq_false_of_ne_true stored,Bool.false_eq_true,ite_false] using wanted
      rw [home_kept run stores state i reached bound pc (Bool.eq_false_of_ne_true stored)]
      exact before.2 old

#print axioms transfer_sound
end SDscan.Split.Quote.RootEnd
