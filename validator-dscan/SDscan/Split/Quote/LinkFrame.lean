import SDscan.Split.Quote.OriginFacts
import STune.Split.Control.Links

/-! [inferred] Checked LR framing includes the predecessor's NEON forms.
All saved-link reasoning uses actual memory and initialized ghost bytes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain return-pointer provenance through the predecessor.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def preserves30 (instruction : Instr) : Bool := match instruction with
  | .vecMovi .. | .vecCompare .. | .vecLogical .. | .vecShrn .. => true
  | .vecToGP _ _ rd _ _ => rd != 30
  | _ => SShape.Split.Control.noWriteback instruction && match SPromote.Static.effects instruction with
      | some summary => !(summary.definitions.contains 30)
      | none => false

theorem scalar_preserves30 (instruction : Instr)
    (checked : (SShape.Split.Control.noWriteback instruction && match SPromote.Static.effects instruction with
      | some summary => !(summary.definitions.contains 30) | none => false) = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
    obtain ⟨writeback,effects⟩ := Bool.and_eq_true_iff.mp checked
    cases actual : SPromote.Static.effects instruction with
    | none => simp [actual] at effects
    | some summary =>
      have absent : 30 ∉ summary.definitions := by
        intro member
        have found : summary.definitions.contains 30 = true := List.contains_iff_mem.mpr member
        simp only [actual,found,Bool.not_true] at effects
        contradiction
      exact SPromote.SummarySound.register_frame _ summary actual
        (SShape.Split.Control.noWriteback_sound _ writeback) state 30 absent

theorem preserves30_sound (instruction : Instr) (checked : preserves30 instruction = true) (state : Arm64.State) :
    (Arm64.exec instruction state).x 30 = state.x 30 := by
  cases instruction
  all_goals first | rfl | (apply scalar_preserves30; simpa only [preserves30] using checked) | skip
  case vecToGP width bits rd rn index =>
    have different : rd ≠ 30 := by simpa [preserves30,beq_iff_eq] using checked
    change (state.write width rd _).x 30 = _
    apply SPromote.SummarySound.register_write_frame
    intro equal
    exact different (BitVec.eq_of_toNat_eq equal.symm)

def linkSlot (instruction : Instr) : Option (Bool × Addr) := match instruction with
  | .memory load .x rt base (.offset off) => if rt == 30 && base == 6 then some (load,off) else none
  | _ => none

def linkPointCheck (i : Nat) : Bool := match Dead.code i with
  | .branch true _ => Dead.model.calls.contains (i+1)
  | instruction => match linkSlot instruction with
    | some (_,off) => decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧ off.toNat ∈ SPromote.Context.links)
    | none => preserves30 instruction

def linkChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (4359-64*chunk))).all fun k => linkPointCheck (64*chunk+k)

def ReturnOrigin (run : Run 2) (value : Addr) : Prop :=
  value = run.target.entry.machine.x 30 ∨ ∃ next ∈ Dead.model.calls, value = run.a.imageBase+BitVec.ofNat 64 (4*next)

structure LinkState (run : Run 2) (state : FragmentV1Machine.State) : Prop where
  link : ReturnOrigin run (state.machine.x 30)
  words : STune.Split.Control.LinkWords run.a.frames (fun value _ => ReturnOrigin run value) state state

def LinkStoreInvariant (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  (∀ off, linkSlot (Dead.code i) ≠ some (false,off)) →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames SPromote.Context.links address bytes

end SDscan.Split.Quote
