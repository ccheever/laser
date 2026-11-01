import Layout.Dscan.SlicePR.Domain
import SDscan.Split.Bridge.SliceX2.BlockPolicies

/-! [inferred] Read policy for every Quote block, including refusal recovery.
LR reloads remain link operations; every other frame byte excludes saved links.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain native Q loads and complete recovery interiors.
-/
namespace Layout.Dscan.SlicePR.QuoteReads
open Validator Arm64 Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan SDscan.Split SDscan.Split.Bridge SDscan.Split.Quote
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev ReadFootprint (a : EntryInput) (_slots : List Nat) := ReadGuard a
abbrev quiet := SliceX2.quiet

theorem quiet_footprint (a : EntryInput) (slots : List Nat) (i : Arm64.Instr)
    (yes : quiet i = true) (s : FragmentV1Machine.State) : ReadFootprint a slots i s := by
  intro size rt rn mode actual
  subst i
  contradiction

theorem quiet_policy (a : EntryInput) (slots : List Nat) (code : List Arm64.Instr)
    (yes : code.all quiet = true) (s : FragmentV1Machine.State) :
    PolicyPath (ReadFootprint a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    have parts := Bool.and_eq_true_iff.mp yes
    exact ⟨quiet_footprint a slots i parts.1 s,ih parts.2 _⟩

def frameCheck : Arm64.Instr → Bool
  | .memory true size rt rn (.offset off) => decide (rt.toNat = 30 ∨
      rn = 6 ∧ size.bytes ≤ 8 ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧
      off.toNat ∉ SClean.Links.proposal.links)
  | .memory false .. => true
  | i => quiet i

theorem frameCheck_footprint (run : Run 2) (slots : List Nat) (i : Arm64.Instr)
    (yes : frameCheck i = true) (s : FragmentV1Machine.State)
    (frame : s.machine.x 6 = run.a.frames) : ReadFootprint run.a slots i s := by
  intro size rt rn mode actual ordinary byte small
  subst i
  cases mode <;> try contradiction
  case offset off =>
    have parts := (of_decide_eq_true yes).resolve_left ordinary
    obtain ⟨rfl,width,aligned,bound,separate⟩ := parts
    have slotBound : off.toNat/8 < 3238 := by omega
    have position : 8*(off.toNat/8) = off.toNat := by omega
    have domain := frame_domain run.a run.entry.frameNoWrap ⟨off.toNat/8,slotBound⟩
      (by simpa only [position] using separate) byte (by omega)
    apply read_of_kept
    simpa only [Arm64.address,show s.machine.readX 6 true = s.machine.x 6 from rfl,
      frame,position,BitVec.ofNat_toNat,BitVec.setWidth_eq] using domain

theorem frame_policy (run : Run 2) (slots : List Nat) (code : List Arm64.Instr)
    (checked : code.all frameCheck = true) (reserved : code.all reservedCheck = true)
    (s : FragmentV1Machine.State) (frame : s.machine.x 6 = run.a.frames) :
    PolicyPath (ReadFootprint run.a slots) code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    have checks := Bool.and_eq_true_iff.mp checked
    have keeps := Bool.and_eq_true_iff.mp reserved
    exact ⟨frameCheck_footprint run slots i checks.1 s frame,
      ih checks.2 keeps.2 _ (((reservedCheck_sound i keeps.1 s.machine).2.1).trans frame)⟩

theorem entry_ready_policy (run : Run 2) (slots : List Nat) (s : FragmentV1Machine.State)
    (frame : s.machine.x 6 = run.a.frames) :
    PolicyPath (ReadFootprint run.a slots) entryReady s :=
  frame_policy run slots entryReady (by decide +kernel) (by decide +kernel) s frame

theorem entry_exhaust_policy (run : Run 2) (slots : List Nat) (s : FragmentV1Machine.State) :
    PolicyPath (ReadFootprint run.a slots) entryExhaust s :=
  quiet_policy run.a slots entryExhaust (by decide +kernel) s

theorem recovery_policy (run : Run 2) (slots : List Nat) (s : FragmentV1Machine.State)
    (frame : s.machine.x 6 = run.a.frames) :
    PolicyPath (ReadFootprint run.a slots) (refusal++recovery) s :=
  frame_policy run slots (refusal++recovery) (by decide +kernel) (by decide +kernel) s frame

theorem load_footprint (a : EntryInput) (slots : List Nat) (size : Size)
    (rt rn : Reg) (off : Addr) (s : FragmentV1Machine.State)
    (domain : ∀ byte, byte < size.bytes → KeptDomain a (s.machine.readX rn true+off+BitVec.ofNat 64 byte)) :
    ReadFootprint a slots (.memory true size rt rn (.offset off)) s := by
  intro size' rt' rn' mode' actual _ordinary byte small
  cases actual
  exact read_of_kept a _ _ (domain byte small)

theorem quote_qload_public (run : Run 2) (cursor : Nat) (bound : cursor ≤ run.a.n)
    (byte : Nat) (small : byte < 16) :
    KeptDomain run.a (run.a.source+BitVec.ofNat 64 cursor+BitVec.ofNat 64 byte) := by
  rw [BitVec.add_assoc,←BitVec.ofNat_add]
  exact source_domain run.a run.memory run.contract run.entry.frameNoWrap _ (by omega)
theorem classify_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (ReadFootprint run.a slots) classify state := by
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
    PolicyPath (ReadFootprint run.a slots) (classify++advance) state := by
  rw [policyPath_append]
  exact ⟨classify_policy run slots state source bound,
    quiet_policy run.a slots advance (by decide +kernel) _⟩

theorem zero_exhaust_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (ReadFootprint run.a slots) (classify++advance++[vector 4411]) state := by
  rw [policyPath_append]
  exact ⟨advance_policy run slots state source bound,
    quiet_policy run.a slots [vector 4411] (by decide +kernel) _⟩

theorem nonzero_exhaust_policy (run : Run 2) (slots : List Nat) (state : FragmentV1Machine.State)
    (source : state.machine.x 1 = run.a.source) (bound : (state.machine.x 11).toNat ≤ run.a.n) :
    PolicyPath (ReadFootprint run.a slots) (classify++[vector 4407]++hitGuard) state := by
  rw [List.append_assoc,policyPath_append]
  exact ⟨classify_policy run slots state source bound,
    quiet_policy run.a slots _ (by decide +kernel) _⟩


end Layout.Dscan.SlicePR.QuoteReads
