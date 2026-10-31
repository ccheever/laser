import SDscan.Split.HelperIdent.Framing
import SDscan.Split.Rows

/-! [inferred] Conditional local load safety, with initialized-byte permission
and no alignment premise. The row must derive this context at the reached site.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — cover all seventeen bytes of the overlapping reads.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def SourceAvailable (a : EntryInput) (s : FragmentV1Machine.State) : Prop :=
  ∀ offset width : Nat, 0 < width → offset+width ≤ a.n+64 →
    FragmentV1Machine.AccessAllowed s ⟨true,a.source+BitVec.ofNat 64 offset,width⟩

theorem source_available (run : Run 0) : SourceAvailable run.a run.target := by
  intro offset width positive bound
  exact Contract.source_read (after 0) run.a run.memory run.target run.contract run.machine run.entry
    offset width positive bound

def noAccess : Instr → Bool
  | .memory .. | .pair .. | .literal .. => false
  | _ => true

theorem noAccess_sound (instruction : Instr) (checked : noAccess instruction = true) (s : Arm64.State) :
    Lower.accesses instruction s = [] := by
  cases instruction <;> first | rfl | contradiction

theorem noAccess_safe (code : List Instr) (checked : code.all noAccess = true)
    (s : FragmentV1Machine.State) : Word.Safe code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    refine ⟨?_,ih parts.2 (Word.exec i s)⟩
    rw [noAccess_sound i parts.1 s.machine]
    simp

theorem loads_safe (a : EntryInput) (s : FragmentV1Machine.State)
    (available : SourceAvailable a s) (source : s.machine.x 1 = a.source)
    (bound : (s.machine.x 11).toNat ≤ a.n) : Word.Safe loads s := by
  have first := available (s.machine.x 11).toNat 16 (by omega) (by omega)
  have second := available ((s.machine.x 11).toNat+1) 16 (by omega) (by omega)
  rw [BitVec.ofNat_toNat,←source] at first
  rw [BitVec.ofNat_add,BitVec.ofNat_toNat,←source] at second
  simpa [loads,targetCode,Word.Safe,Word.exec,FragmentV1Machine.written,
    Arm64.Conformance.stores,Lower.accesses,Arm64.address,Arm64.writeback,
    Arm64.execMemory,Arm64.execAdd,Lower.add_value,Arm64.operand,Arm64.shift,
    State.readV,State.writeV,State.read,State.write,State.readX,State.writeX,
    Arm64.Width.bits,FragmentV1Machine.AccessAllowed,BitVec.add_assoc,Arm64.Size.bytes,
    show (8 : Fin 31).val = 8 from rfl,show (17 : Fin 31).val = 17 from rfl] using And.intro first second

theorem probe_safe (a : EntryInput) (s : FragmentV1Machine.State)
    (available : SourceAvailable a s) (source : s.machine.x 1 = a.source)
    (bound : (s.machine.x 11).toNat ≤ a.n) : Word.Safe probe s := by
  rw [probe_split,List.append_assoc,Word.safe_append]
  refine ⟨loads_safe a s available source bound,?_⟩
  exact noAccess_safe (classifier++extractMask) (by decide +kernel) _

theorem readonly_available (a : EntryInput) (s : FragmentV1Machine.State) (code : List Instr)
    (available : SourceAvailable a s)
    (checked : code.all SShape.Split.Values.Scan.readOnly = true) :
    SourceAvailable a (Word.execute code s) := by
  have initialized : (Word.execute code s).initialized = s.initialized :=
    funext (fun address => (SShape.Split.Values.Scan.readOnly_frame code s checked address).2)
  intro offset width positive bound
  simpa only [FragmentV1Machine.AccessAllowed,Word.execute_entry,initialized] using
    available offset width positive bound

theorem readonly_memory (s : FragmentV1Machine.State) (code : List Instr)
    (checked : code.all SShape.Split.Values.Scan.readOnly = true) :
    (Word.execute code s).machine.mem = s.machine.mem :=
  funext (fun address => (SShape.Split.Values.Scan.readOnly_frame code s checked address).1)

#print axioms source_available
#print axioms probe_safe
end SDscan.Split.HelperIdent
