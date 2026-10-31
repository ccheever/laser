import SDscan.Split.Line.Startup.Memory

-- @ref LLP 0002.003#34-producers — frame the startup scratch homes while interpreting direct and indirect stores.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def homes : List Nat := [19664,19720]
theorem home_bounds : ∀ offset ∈ homes, offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel

theorem direct_other (run : Run 3) (source : FragmentV1Machine.State) (base : source.machine.x 6 = run.a.frames)
    (rt : Reg) (off : Addr) (aligned : off.toNat%8 = 0) (bounded : off.toNat+8 ≤ 25904)
    (home : Nat) (homeAligned : home%8 = 0) (homeBound : home+8 ≤ 25904)
    (different : off.toNat ≠ home) :
    (Arm64.exec (.memory false .x rt 6 (.offset off)) source.machine).mem.readLE (run.a.frames+BitVec.ofNat 64 home) 8 =
      source.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 home) 8 := by
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoded : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [←encoded]
  have outside := direct_store_scope run.a.frames source.machine rt slot base run.entry.frameNoWrap [home]
    (fun offset member => by cases List.mem_singleton.mp member; exact homeAligned)
    (fun offset member => by cases List.mem_singleton.mp member; exact homeBound)
    (by simpa only [List.mem_singleton,numeric] using different)
  exact protected_word run.a.frames [home] _ source outside home (by simp)

theorem direct_homes (run : Run 3) (r : RootRow) (source : FragmentV1Machine.State)
    (base : source.machine.x 6 = run.a.frames) (rt : Reg) (off : Addr)
    (aligned : off.toNat%8 = 0) (bounded : off.toNat+8 ≤ 25904) :
    ∀ slot, 31 ≤ slot → slot < 33 →
      (∀ ref, action r (.memory false .x rt 6 (.offset off)) ≠ some (slot,ref)) →
      value run.a (Arm64.exec (.memory false .x rt 6 (.offset off)) source.machine) slot = value run.a source.machine slot := by
  intro slot lo hi unassigned
  have choices : slot = 31 ∨ slot = 32 := by omega
  rcases choices with rfl | rfl
  · by_cases same : off = 19664#64
    · subst off
      exact False.elim (unassigned (rootRegisterRef rt) (by simp +decide [action]))
    · apply direct_other run source base rt off aligned bounded 19664 (by decide) (by decide)
      intro equal
      apply same
      exact BitVec.eq_of_toNat_eq equal
  · by_cases same : off = 19720#64
    · subst off
      exact False.elim (unassigned (rootRegisterRef rt) (by simp +decide [action]))
    · apply direct_other run source base rt off aligned bounded 19720 (by decide) (by decide)
      intro equal
      apply same
      exact BitVec.eq_of_toNat_eq equal

theorem no_store_homes (a : EntryInput) (instruction : Instr) (source : Arm64.State)
    (empty : Arm64.Conformance.stores instruction source = []) :
    ∀ slot, 31 ≤ slot → slot < 33 → value a (Arm64.exec instruction source) slot = value a source slot := by
  have memory := no_stores_memory instruction source empty
  intro slot lo hi
  have choices : slot = 31 ∨ slot = 32 := by omega
  rcases choices with rfl | rfl <;> change (Arm64.exec instruction source).mem.readLE _ 8 = _ <;> rw [memory] <;> rfl

theorem framed_homes (run : Run 3) (trace : SourceTrace run) (instruction : Instr) (rest : List Instr)
    (source : FragmentV1Machine.State) (history : History run trace (instruction::rest) source)
    (bound : sourceIndex run source < 76) (held : Holds run.a (row (sourceIndex run source)) source.machine) :
    ∀ slot, 31 ≤ slot → slot < 33 →
      (∀ ref, action (row (sourceIndex run source)) instruction ≠ some (slot,ref)) →
      value run.a (Arm64.exec instruction source.machine) slot = value run.a source.machine slot := by
  have current := history.position
  have form := context_form instruction (source_context _ current.1 instruction current.2.1).2
  have shape := context_data_shape instruction form
  cases shape with
  | free _ checked =>
    intro slot lo hi _unassigned
    exact no_store_homes run.a instruction source.machine (data_free_effects instruction checked source.machine).2 slot lo hi
  | memory load size rt rn mode plain =>
    cases load with
    | true =>
      intro slot lo hi _unassigned
      exact no_store_homes run.a _ source.machine rfl slot lo hi
    | false =>
      by_cases frame : rn = 6
      · subst rn
        have classification := source_frame_class _ current.1 _ current.2.1
        cases mode with
        | offset off =>
          have shape := of_decide_eq_true (Bool.and_eq_true_iff.mp classification).1
          have width := shape.1
          subst size
          exact direct_homes run _ source history.facts.base rt off shape.2.1 shape.2.2
        | reg rm ext amount | pre off | post off => contradiction
      · have outside := indirect_outside run _ bound source.machine held size rt rn mode current.2.1 frame homes
          (fun offset member => (home_bounds offset member).2)
        have allStores : ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (.memory false size rt rn mode) source.machine →
            SPromote.Scope.Outside run.a.frames homes address bytes := by
          intro address bytes member
          change (address,bytes) ∈ [((Arm64.address source.machine rn mode).1,size.bytes)] at member
          have same := List.mem_singleton.mp member
          have addressEq : address = (Arm64.address source.machine rn mode).1 := congrArg Prod.fst same
          have bytesEq : bytes = size.bytes := congrArg Prod.snd same
          rw [addressEq,bytesEq]
          exact outside
        intro slot lo hi _unassigned
        have choices : slot = 31 ∨ slot = 32 := by omega
        rcases choices with rfl | rfl
        · exact protected_word run.a.frames homes _ source allStores 19664 (by simp [homes])
        · exact protected_word run.a.frames homes _ source allStores 19720 (by simp [homes])

#print axioms framed_homes
end SDscan.Split.Line.Startup
