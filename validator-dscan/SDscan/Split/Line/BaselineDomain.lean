import SDscan.Split.Line.Baseline
import SShape.Split.Memory.Path
import SDscan.Split.Line.ProtectedSlots

/-! [inferred] An ordinary shaped target instruction inherits its actual
predecessor byte footprint. This adapter is local to this lane.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — export target-side memory provenance instead of assuming refinement supplies prefix facts.
-/
namespace SDscan.Split.Line.Baseline
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

abbrev Domain := SShape.Split.Memory.Bytes.Domain

def Primitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  ∀ load size rt rn mode, instruction = .memory load size rt rn mode → rt.toNat ≠ 30 →
    ∀ byte, byte < size.bytes → Domain a ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte)

def Path (a : EntryInput) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => Primitive a instruction state ∧ Path a rest (Word.exec instruction state)

theorem path_append (a : EntryInput) (head tail : List Instr) (state : FragmentV1Machine.State) :
    Path a (head++tail) state ↔ Path a head state ∧ Path a tail (Word.execute head state) := by
  induction head generalizing state with
  | nil => simp only [List.nil_append,Word.execute,Path,true_and]
  | cons instruction rest ih => simp only [List.cons_append,Path,Word.execute,ih,and_assoc]

theorem pure_primitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State)
    (checked : SPromote.PureSound.supported instruction = true) : Primitive a instruction state := by
  intro load size rt rn mode actual
  subst instruction
  simp [SPromote.PureSound.supported] at checked

theorem pure_path (a : EntryInput) (code : List Instr) (state : FragmentV1Machine.State)
    (checked : code.all SPromote.PureSound.supported = true) : Path a code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    exact ⟨pure_primitive a instruction state parts.1,ih (Word.exec instruction state) parts.2⟩

theorem relocated_memory (i : Nat) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (actual : SShape.Checker.relocated i = .memory load size rt rn mode) :
    SShape.Certificate.source i = .memory load size rt rn mode := by
  unfold SShape.Checker.relocated at actual
  generalize source : SShape.Certificate.source i = instruction at actual ⊢
  cases instruction <;> simp_all
  case adr page rd offset => cases page <;> simp_all

theorem ordinary_domain (run : SShape.Run) (head : List Instr) (word : Instr) (tail : List Instr)
    (split : run.instructions = head++word::tail) (i : Nat) (bound : i < 4419)
    (outside : SShape.Split.Memory.Demand.interior i = false)
    (normal : SShape.Split.Memory.Demand.special i = false) (target : FragmentV1Machine.State)
    (pair : SShape.Split.Memory.Machine run i (SShape.Split.Memory.Trace.stateAt run head) target) :
    Primitive run.a (SShape.Checker.relocated i) target := by
  intro load size rt rn mode actual ordinary byte small
  have shape := relocated_memory i load size rt rn mode actual
  have old := (SShape.Split.Memory.Trace.instruction run head word tail split i bound pair.sourcePC).trans shape
  obtain ⟨front⟩ := SShape.Split.Memory.source_front run head word tail split
  have domain := SShape.Split.Memory.SourceFront.ordinary run head word front load size rt rn mode old ordinary byte small
  have address := (SShape.Split.Memory.memory_address i bound outside normal _ target.machine pair.shared
    load size rt rn mode shape ordinary).1
  rw [address] at domain
  exact domain

def StorePrimitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State) : Prop :=
  ∀ size rt rn mode, instruction = .memory false size rt rn mode → rn ≠ 6 →
    SPromote.Scope.Outside a.frames protectedSlots (Arm64.address state.machine rn mode).1 size.bytes

def Stores (a : EntryInput) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::rest,state => StorePrimitive a instruction state ∧ Stores a rest (Word.exec instruction state)

theorem stores_append (a : EntryInput) (head tail : List Instr) (state : FragmentV1Machine.State) :
    Stores a (head++tail) state ↔ Stores a head state ∧ Stores a tail (Word.execute head state) := by
  induction head generalizing state with
  | nil => simp only [List.nil_append,Word.execute,Stores,true_and]
  | cons instruction rest ih => simp only [List.cons_append,Stores,Word.execute,ih,and_assoc]

def noStore : Instr → Bool | .memory false .. => false | _ => true

theorem no_store_primitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State)
    (checked : noStore instruction = true) : StorePrimitive a instruction state := by
  intro size rt rn mode actual
  subst instruction
  contradiction

theorem no_store_path (a : EntryInput) (code : List Instr) (state : FragmentV1Machine.State)
    (checked : code.all noStore = true) : Stores a code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    exact ⟨no_store_primitive a instruction state parts.1,ih (Word.exec instruction state) parts.2⟩

theorem pure_stores (a : EntryInput) (code : List Instr) (state : FragmentV1Machine.State)
    (checked : code.all SPromote.PureSound.supported = true) : Stores a code state := by
  apply no_store_path a code state
  apply List.all_eq_true.mpr
  intro instruction member
  have pure := List.all_eq_true.mp checked instruction member
  cases instruction <;> first | rfl | contradiction

#print axioms ordinary_domain
end SDscan.Split.Line.Baseline
