import SDscan.Split.Quote.FramePointer.Metadata

/-! [inferred] Actual frame-pointer invariants and the residual public-store
obligation. No generated constant table is assumed to hold on an execution.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — interpret fixed frame pointers on actual predecessor states.
-/
namespace SDscan.Split.Quote.FramePointer
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def value (run : Run 2) (tag : Bool × Nat) : Addr := if tag.1 then run.a.frames+BitVec.ofNat 64 tag.2 else BitVec.ofNat 64 tag.2
def SetupKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → ∀ tag, setup i = some tag → state.machine.x 0 = value run tag
def Reg16Known (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ i, i < 4359 →
  state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) → ∀ target, frame16 i = some target → state.machine.x 16 = run.a.frames+target
def HomesKnown (run : Run 2) (state : FragmentV1Machine.State) : Prop := ∀ h ∈ homes,
  state.initialized (run.a.frames+BitVec.ofNat 64 h.offset) = true →
    state.machine.mem.readLE (run.a.frames+BitVec.ofNat 64 h.offset) 8 = run.a.frames+BitVec.ofNat 64 h.target

structure Context (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  links : LinkState run state
  setup : SetupKnown run state
  reg16 : Reg16Known run state
  homes : HomesKnown run state

def PublicStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false → callback i = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames protectedSlots address bytes

theorem preserves16_sound (instruction : Instr) (checked : preserves16 instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 16 = state.x 16 := by
  cases instruction
  all_goals first | rfl | (apply scalar_preserves_register; simpa only [preserves16] using checked) | skip
  case branch link off => cases link <;> rfl
  case vecToGP width bits rd rn index =>
    have different : rd ≠ 16 := by simpa [preserves16,beq_iff_eq] using checked
    change (state.write width rd _).x 16 = _
    apply SPromote.SummarySound.register_write_frame
    intro equal
    exact different (BitVec.eq_of_toNat_eq equal.symm)

theorem flow_at (run : Run 2) (state : FragmentV1Machine.State) (i : Nat) (bound : i < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i)) (link : ReturnOrigin run (state.machine.x 30)) :
    (Word.exec (Dead.code i) state).machine.pc = run.target.entry.machine.x 30 ∨
      ∃ next ∈ Dead.next i, (Word.exec (Dead.code i) state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next) := by
  by_cases ret : registerBranch (Dead.code i) = true
  · have actual := (origin_point i bound).2.2 ret
    rcases link with host | ⟨next,member,atPC⟩
    · exact Or.inl (by rw [actual]; exact host)
    · exact Or.inr ⟨next,by simpa only [Dead.next,actual] using member,by rw [actual]; exact atPC⟩
  · exact Or.inr (direct_flow i state.machine run.a.imageBase pc (Bool.eq_false_of_ne_true ret) (origin_point i bound).1)

theorem actual_edge (run : Run 2) (state : FragmentV1Machine.State) (i j : Nat)
    (reached : SourceReachable run state) (bound : i < 4359) (jb : j < 4359)
    (pc : state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i))
    (afterPC : (Word.exec (Dead.code i) state).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*j))
    (link : ReturnOrigin run (state.machine.x 30)) : j ∈ Dead.next i := by
  rcases flow_at run state i bound pc link with host | ⟨next,edge,nextPC⟩
  · have outside := source_point_outside run state (reached.entry run state) j (by simpa [sourceImage] using jb)
    have input : state.entry.input = run.a := by rw [reached.entry run state]; rfl
    rw [input] at outside
    exact False.elim (outside (afterPC.symm.trans host))
  · have checked := dead_point_checked i bound
    simp only [Dead.check,Bool.and_eq_true,decide_eq_true_eq] at checked
    have nextBound := (of_decide_eq_true (List.all_eq_true.mp checked.2 next edge)).1
    have same : next = j := source_pc_injective _ next j nextBound jb (nextPC.symm.trans afterPC)
    exact same ▸ edge

end SDscan.Split.Quote.FramePointer
