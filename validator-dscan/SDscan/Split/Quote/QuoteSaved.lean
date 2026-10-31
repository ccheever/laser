import SDscan.Split.Quote.CalleeLR
import SDscan.Split.Quote.LinkMonitor

/-! [inferred] The initialized quote LR home carries the exact caller
continuation 738. Other saved links remain distinct private words.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the exhaustion return home from real source prefixes.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SavedQuoteReturn (run : Run 2) (state : FragmentV1Machine.State) : Prop :=
  state.initialized (run.a.frames+0x49f0) = true →
    state.machine.mem.readLE (run.a.frames+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738)

theorem initial_saved_quote_return (run : Run 2) : SavedQuoteReturn run (sourceInitial run) := by
  intro initialized
  have absent : (sourceInitial run).initialized (run.a.frames+0x49f0) = false := by
    apply SClean.Split.Memory.Source.entry_frame_uninitialized run.a run.memory run.contract
    have nowrap := run.entry.frameNoWrap
    change run.a.frames.toNat+25904 ≤ 2^64 at nowrap
    change run.a.frames.toNat ≤ (run.a.frames+0x49f0).toNat ∧ (run.a.frames+0x49f0).toNat < run.a.frames.toNat+25904
    have address : (run.a.frames+(0x49f0 : Addr)).toNat = run.a.frames.toNat+0x49f0 :=
      Lower.add_toNat run.a.frames 0x49f0 (by omega)
    rw [address]
    omega
  rw [absent] at initialized
  contradiction

theorem SavedQuoteReturn.after_frame (run : Run 2) (s t : FragmentV1Machine.State)
    (before : SavedQuoteReturn run s)
    (frame : ∀ byte, byte < 8 →
      t.machine.mem (run.a.frames+0x49f0+BitVec.ofNat 64 byte) = s.machine.mem (run.a.frames+0x49f0+BitVec.ofNat 64 byte) ∧
      t.initialized (run.a.frames+0x49f0+BitVec.ofNat 64 byte) = s.initialized (run.a.frames+0x49f0+BitVec.ofNat 64 byte)) :
    SavedQuoteReturn run t := by
  intro initialized
  have first : t.initialized (run.a.frames+0x49f0) = s.initialized (run.a.frames+0x49f0) := by simpa using (frame 0 (by decide)).2
  have known := before (first.symm.trans initialized)
  have equal := Lower.readLE_congr t.machine.mem s.machine.mem (run.a.frames+0x49f0) 8 (fun byte small => (frame byte small).1)
  exact equal.trans known

theorem saved_quote_step (run : Run 2) (stores : LinkStoreInvariant run) (flow : SourceFlowInvariant run)
    (state : FragmentV1Machine.State) (i : Nat) (reached : SourceReachable run state) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (before : SavedQuoteReturn run state) :
    SavedQuoteReturn run (Word.exec (Dead.code i) state) := by
  by_cases special : i = 3200
  · subst i
    intro _initialized
    have origin := source_callee_lr run flow state reached pc
    have spilled := SPromote.Ghost.spilled_value state.machine (30 : Fin 31) 0x49f0
    have frame := reached.frame run state
    rw [frame] at spilled
    rw [quote_saved_instruction]
    exact spilled.trans origin
  · apply before.after_frame run state _
    rcases link_actions i bound with ⟨off,actual,_member⟩ | saved | ⟨_kept,noSlot⟩
    · intro byte small
      apply SPromote.MemoryFrame.no_stores (fun _ => True) (Dead.code i) state
        (by rw [actual]; rfl) _ trivial
    · obtain ⟨load,off,actual,alignment,extent,_member⟩ := saved
      cases load with
      | true =>
        intro byte small
        apply SPromote.MemoryFrame.no_stores (fun _ => True) (Dead.code i) state
          (by rw [actual]; rfl) _ trivial
      | false =>
        let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
        have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
        have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
        have different : (0x49f0 : Nat) ≠ 8*slot.val := by
          intro equal
          have same : off = (0x49f0 : Addr) := by apply BitVec.eq_of_toNat_eq; change off.toNat = 0x49f0; omega
          have atHome : linkSlot (Dead.code i) = some (false,0x49f0) := by rw [actual,same]; rfl
          exact special (quote_saved_unique i bound atHome)
        intro byte small
        rw [actual,←encoded]
        exact STune.Split.Control.link_store_other run.a.frames state slot (reached.frame run state)
          run.entry.frameNoWrap 0x49f0 quote_saved_member different byte small
    · have outside := stores state i reached bound pc (by intro off; rw [noSlot]; simp)
      intro byte small
      exact STune.Split.Control.link_slot_frame _ state (Dead.code i) outside 0x49f0 quote_saved_member byte small

theorem source_saved_quote_return (run : Run 2) (stores : LinkStoreInvariant run)
    (state : FragmentV1Machine.State) (reached : SourceReachable run state) : SavedQuoteReturn run state := by
  have flow := source_flow_of_returns run (source_returns_of_stores run stores)
  exact source_reachable_induction run (SavedQuoteReturn run) (initial_saved_quote_return run)
    (fun state i reached bound pc _safe before => saved_quote_step run stores flow state i reached bound pc before) state reached

#print axioms source_saved_quote_return
end SDscan.Split.Quote
