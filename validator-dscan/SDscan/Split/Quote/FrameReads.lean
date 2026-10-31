import SDscan.Split.Quote.OpenQuote
import SDscan.Split.Quote.CommonRegions

/-! [inferred] Direct private-frame reads have a common byte domain from
the fixed x6 and the finite instruction offsets. Indirect and public reads
remain an explicit source provenance obligation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — discharge direct frame accesses independently of dynamic pointer origins.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def frameRead (instruction : Instr) : Bool := match instruction with
  | .memory true _ _ base (.offset _) => base == 6
  | _ => false

def frameReadCheck (instruction : Instr) : Bool := match instruction with
  | .memory true size _ base (.offset off) => base != 6 || decide (off.toNat+size.bytes ≤ 25904)
  | _ => true

theorem SourceReachable.frame (run : Run 2) (state : FragmentV1Machine.State)
    (reached : SourceReachable run state) : state.machine.x 6 = run.a.frames := by
  obtain ⟨head,rfl,_safe,located⟩ := reached
  exact (Word.reserved_execute head (sourceInitial run) (located_reserved head _ located)).2.1.trans
    run.machine.2.2.2.2.2.2.2.2

theorem frame_read_common (run : Run 2) (state : FragmentV1Machine.State) (instruction : Instr)
    (frame : state.machine.x 6 = run.a.frames) (direct : frameRead instruction = true)
    (checked : frameReadCheck instruction = true) :
    ∀ event ∈ Lower.accesses instruction state.machine, event.load = true →
      ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte) := by
  cases instruction <;> simp only [frameRead] at direct <;> try contradiction
  case memory load size rt base mode =>
    cases load <;> cases mode <;> simp only [frameRead] at direct <;> try contradiction
    rename_i off
    have baseEq : base = 6 := beq_iff_eq.mp direct
    subst base
    have bound : off.toNat+size.bytes ≤ 25904 := by simpa [frameReadCheck] using checked
    intro event member _loaded byte byteBound
    have eventEq : event = ⟨true,state.machine.x 6+off,size.bytes⟩ := by
      simpa [Lower.accesses,Arm64.address,Arm64.State.readX] using member
    subst event
    change byte < size.bytes at byteBound
    rw [frame]
    have encoding : BitVec.ofNat 64 off.toNat = off := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [←encoding,BitVec.add_assoc,←BitVec.ofNat_add]
    exact frame_common run (off.toNat+byte) (by omega)

def IndirectReadInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → frameRead (Dead.code i) = false →
  ∀ event ∈ Lower.accesses (Dead.code i) state.machine, event.load = true →
    ∀ byte, byte < event.bytes → commonByte run.a (event.addr+BitVec.ofNat 64 byte)

end SDscan.Split.Quote
