import SDscan.Split.InlineIdent.Origins.StoreCases
import SDscan.Split.InlineIdent.Origins.Bounds

/-! [inferred] The memory component of the origin interpretation follows actual scalar writes.
-- @ref LLP 0002.003#34-producers — retained homes are justified by checked offsets and store provenance.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_step_homes (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (homes : OriginHomesHold a host facts s.mem) (registers : OriginRegistersHold a host facts s)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904)
    (index : Nat) (instruction : Instr) (hardware : originHardwareForm instruction = true)
    (memoryForm : originMemoryForm instruction = true) (arithmetic : originArithmeticForm instruction = true)
    (base : s.x 6 = a.frames) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (frameBounds : ∀ rn start, (originGP facts rn).exact = some (.frame start) → start%8 = 0 ∧ start < 2^32)
    (classified : ∀ size rt rn mode, instruction = .memory false size rt rn mode → rn ≠ 6 →
      FrameClass a.frames (Arm64.address s rn mode).1 size.bytes) :
    OriginHomesHold a host (originTransfer index instruction facts) (Arm64.exec instruction s).mem := by
  by_cases nonstore : SShape.Split.Control.nonStoring instruction = true
  · exact origin_nonstore_holds a host facts s homes index instruction nonstore
  obtain ⟨size,rt,rn,mode,rfl⟩ := origin_storing_cases instruction hardware nonstore
  by_cases word : size = .x
  · subst size
    cases mode with
    | reg r extension amount => simp [originArithmeticForm] at arithmetic
    | pre offset => simp [originArithmeticForm] at arithmetic
    | post offset => simp [originArithmeticForm] at arithmetic
    | offset offset =>
      have offsetBounds : offset.toNat%8 = 0 ∧ offset.toNat < 2^32 := by
        have part := (Bool.and_eq_true_iff.mp memoryForm).2
        exact of_decide_eq_true part
      by_cases direct : rn = 6
      · subst rn
        exact origin_direct_store_homes a host facts s homes registers valid base index rt offset offsetBounds.1
      · have scope := classified .x rt rn (.offset offset) rfl direct
        by_cases framed : ∃ start, (originGP facts rn).exact = some (.frame start)
        · obtain ⟨start,known⟩ := framed
          have startBounds := frameBounds rn start known
          exact origin_indirect_store_homes a host facts s homes registers valid index rt rn offset start direct known
            offsetBounds.1 startBounds.1 (by omega)
        · have result := origin_store_retained_homes a host facts s homes registers valid rt rn offset scope nowrap
          rw [originTransfer.eq_11 index facts rt rn offset (fun h => direct h)]
          cases known : (originGP facts rn).exact with
          | none => simpa only [known,OriginHomesHold,origin_default_homes] using result
          | some atom =>
            cases atom <;> try { simpa only [known,OriginHomesHold,origin_default_homes] using result }
            rename_i start
            exact False.elim (framed ⟨start,known⟩)
  · by_cases direct : rn = 6
    · subst rn
      intro home information member
      rw [origin_frame_nonword_homes index facts size rt mode word] at member
      contradiction
    · exact origin_external_nonword_holds a host facts s homes valid index size rt rn mode word direct
        (classified size rt rn mode rfl direct) nowrap

#print axioms origin_step_homes
end SDscan.Split.InlineIdent
