import SDscan.Split.Bridge.PolicyAdapters
import SDscan.Split.Quote.EntryExhaustPath
import SDscan.Split.Quote.ClassifierHit
import SDscan.Split.Quote.Recovery

/-! [inferred] Footprints for the finite target blocks used by Quote's
existing macro traversal. Frame reads use canonical region separation;
the classifier and hit reads use the same padded source domain.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain data provenance at every macro instruction.
-/
namespace SDscan.Split.Bridge.SliceX2
open Validator Arm64 Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan.Split.Quote
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem frame_public (run : Run 2) (offset : Nat) (bound : offset < 25904) :
    PublicByte run.a (run.a.frames+BitVec.ofNat 64 offset) := by
  have separate := privateFrameRegion_disjoint run.contract
    (SPromote.ShiftedRegions.image_mem lexerS3 run.a) (by change BufferRole.constant ≠ .frames; decide)
  have extent : run.a.imageBytes = 24420 := by
    rw [run.entry.extent,show (after 2).words.length = 6105 from word_count 3]
  have frameWrap : run.a.frames.toNat+25904 ≤ 2^64 := run.entry.frameNoWrap
  have address := Lower.add_toNat run.a.frames offset (by omega)
  apply Or.inl
  change ¬ (run.a.imageBase.toNat ≤ (run.a.frames+BitVec.ofNat 64 offset).toNat ∧
    (run.a.frames+BitVec.ofNat 64 offset).toNat < run.a.imageBase.toNat+24420)
  rw [address]
  change run.a.frames.toNat+25904 ≤ run.a.imageBase.toNat ∨
    run.a.imageBase.toNat+run.a.imageBytes ≤ run.a.frames.toNat at separate
  rw [extent] at separate
  omega

def quiet : Arm64.Instr → Bool
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

theorem quiet_footprint (a : EntryInput) (slots : List Nat) (instruction : Arm64.Instr)
    (yes : quiet instruction = true) (state : FragmentV1Machine.State) :
    Footprint a slots instruction state := by
  cases instruction <;> simp only [quiet] at yes <;> try contradiction
  all_goals constructor <;> simp [Lower.accesses,Arm64.Conformance.stores]

theorem quiet_policy (a : EntryInput) (slots : List Nat) (code : List Arm64.Instr)
    (yes : code.all quiet = true) (state : FragmentV1Machine.State) :
    PolicyPath (Footprint a slots) code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have checked := Bool.and_eq_true_iff.mp yes
    exact ⟨quiet_footprint a slots instruction checked.1 state,
      ih checked.2 (Word.exec instruction state)⟩

/-- [inferred] Only bounded frame reads and direct frame stores are accepted. -/
def frameCheck : Arm64.Instr → Bool
  | .memory true size _ base (.offset offset) =>
    base == 6 && decide (offset.toNat+size.bytes ≤ 25904)
  | .memory false _ _ base (.offset _) => base == 6
  | instruction => quiet instruction

theorem frameCheck_footprint (run : Run 2) (slots : List Nat) (instruction : Arm64.Instr)
    (yes : frameCheck instruction = true) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) : Footprint run.a slots instruction state := by
  cases instruction <;> try exact quiet_footprint run.a slots _ (by rfl) state
  case pair => simp [frameCheck,quiet] at yes
  case literal => simp [frameCheck,quiet] at yes
  case memory load size d base mode =>
    cases mode <;> try simp [frameCheck,quiet] at yes
    case offset offset =>
      cases load with
      | false =>
        have baseEq : base = 6 := by simpa [frameCheck] using yes
        subst base
        constructor
        · simp [Lower.accesses]
        · simp [DirectFrameStore]
      | true =>
        have checked := Bool.and_eq_true_iff.mp yes
        have baseEq : base = 6 := by simpa using checked.1
        have bound := of_decide_eq_true checked.2
        subst base
        constructor
        · intro event member _load byte small
          have equal : event = ⟨true,state.machine.x 6+offset,size.bytes⟩ := by
            simpa [Lower.accesses,Arm64.address,Arm64.State.readX] using member
          subst event
          change byte < size.bytes at small
          change PublicByte run.a ((state.machine.x 6+offset)+BitVec.ofNat 64 byte)
          rw [frame]
          simpa only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,←BitVec.add_assoc] using
            frame_public run (offset.toNat+byte) (by omega)
        · simp [Arm64.Conformance.stores]

theorem frame_policy (run : Run 2) (slots : List Nat) (code : List Arm64.Instr)
    (checked : code.all frameCheck = true) (reserved : code.all reservedCheck = true)
    (state : FragmentV1Machine.State) (frame : state.machine.x 6 = run.a.frames) :
    PolicyPath (Footprint run.a slots) code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have checks := Bool.and_eq_true_iff.mp checked
    have keeps := Bool.and_eq_true_iff.mp reserved
    have six := (reservedCheck_sound instruction keeps.1 state.machine).2.1
    exact ⟨frameCheck_footprint run slots instruction checks.1 state frame,
      ih checks.2 keeps.2 (Word.exec instruction state) (six.trans frame)⟩

theorem entry_ready_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) :
    PolicyPath (Footprint run.a slots) entryReady state :=
  frame_policy run slots entryReady (by decide +kernel) (by decide +kernel) state frame

theorem entry_exhaust_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State) :
    PolicyPath (Footprint run.a slots) entryExhaust state :=
  quiet_policy run.a slots entryExhaust (by decide +kernel) state

theorem recovery_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) :
    PolicyPath (Footprint run.a slots) (refusal++recovery) state :=
  frame_policy run slots (refusal++recovery) (by decide +kernel) (by decide +kernel) state frame

theorem load_footprint (a : EntryInput) (slots : List Nat) (size : Arm64.Size)
    (d base : Arm64.Reg) (offset : Addr) (state : FragmentV1Machine.State)
    (domain : ∀ byte, byte < size.bytes →
      PublicByte a (state.machine.readX base true+offset+BitVec.ofNat 64 byte)) :
    Footprint a slots (.memory true size d base (.offset offset)) state := by
  constructor
  · intro event member _load byte small
    have equal : event = ⟨true,state.machine.readX base true+offset,size.bytes⟩ := by
      simpa [Lower.accesses,Arm64.address,Arm64.State.readX] using member
    subst event
    exact domain byte small
  · simp [Arm64.Conformance.stores]

theorem classify_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (Footprint run.a slots) classify state := by
  rw [classify_eq]
  refine ⟨quiet_footprint _ _ _ rfl state,?_,?_⟩
  · apply load_footprint run.a slots .q 0 8 0
    intro byte small
    simp +instances [Word.exec,Arm64.execAdd,Lower.add_value,Arm64.operand,Arm64.shift,
      Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,Arm64.Width.bits,
      BitVec.add_zero,BitVec.shiftLeft_zero,BitVec.setWidth_eq,show (8 : Fin 31).val = 8 from rfl]
    rw [source]
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      quote_qload_public run _ bound byte small
  · exact quiet_policy run.a slots _ (by decide +kernel) _

theorem advance_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (Footprint run.a slots) (classify++advance) state := by
  rw [policyPath_append]
  exact ⟨classify_policy run slots state source bound,
    quiet_policy run.a slots advance (by decide +kernel) _⟩

theorem zero_exhaust_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (Footprint run.a slots) (classify++advance++[vector 4411]) state := by
  rw [policyPath_append]
  exact ⟨advance_policy run slots state source bound,
    quiet_policy run.a slots [vector 4411] (by decide +kernel) _⟩

theorem nonzero_exhaust_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (Footprint run.a slots) (classify++[vector 4407]++hitGuard) state := by
  rw [List.append_assoc,policyPath_append]
  exact ⟨classify_policy run slots state source bound,
    quiet_policy run.a slots _ (by decide +kernel) _⟩

end SDscan.Split.Bridge.SliceX2
