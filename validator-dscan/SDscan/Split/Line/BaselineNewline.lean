import SDscan.Split.Line.BaselineDomain
import SDscan.Split.Line.ScalarEffects

/-! [inferred] The shaped newline emissions retain actual descriptor and
byte footprints on all three guarded paths.
-- @ref LLP 0002.003#34-producers — account for every memory instruction in the shortened predecessor loop.
-/
namespace SDscan.Split.Line.Baseline
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def nonmemory : Instr → Bool | .memory .. => false | _ => true

theorem nonmemory_primitive (a : EntryInput) (instruction : Instr) (state : FragmentV1Machine.State)
    (checked : nonmemory instruction = true) : Primitive a instruction state := by
  intro load size rt rn mode actual
  subst instruction
  contradiction

theorem nonmemory_path (a : EntryInput) (code : List Instr) (state : FragmentV1Machine.State)
    (checked : code.all nonmemory = true) : Path a code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    have parts := Bool.and_eq_true_iff.mp checked
    exact ⟨nonmemory_primitive a instruction state parts.1,ih (Word.exec instruction state) parts.2⟩

theorem scalar_end_domain (a : EntryInput) (state : FragmentV1Machine.State) : Path a scalarEnd state :=
  nonmemory_path a scalarEnd state (by decide +kernel)

theorem scalar_before_domain (state : FragmentV1Machine.State) :
    (Word.execute scalarEnd state).machine.mem = state.machine.mem ∧
    (Word.execute scalarEnd state).machine.x 6 = state.machine.x 6 ∧
    (Word.execute scalarEnd state).machine.x 13 = state.machine.x 13 := by
  simp +decide [scalarEnd,sourceCode,Word.execute,Word.exec,Arm64.execAdd,Arm64.State.write,
    Arm64.State.writeX,Arm64.Width.bits]

theorem scalar_byte_address (state : FragmentV1Machine.State) :
    (Arm64.address (Word.execute (scalarEnd++[scalarInstruction 2]) state).machine 1 (.reg 13 .uxtx 0)).1 =
      SDscan.Split.Line.descriptor state.machine+state.machine.x 13 := by
  have evaluated (raw : Arm64.State) :
      (Arm64.address (Arm64.exec (scalarInstruction 2) raw) 1 (.reg 13 .uxtx 0)).1 =
        raw.mem.readLE (raw.x 6+19616) 8+raw.x 13 := by
    simp +decide [scalarInstruction,sourceCode,Arm64.execMemory,Arm64.address,Arm64.State.readX,
      Arm64.State.writeX,Arm64.writeback,Arm64.extend,Arm64.Size.bytes]
  rw [Word.execute_append]
  have frame := scalar_before_domain state
  change (Arm64.address (Arm64.exec (scalarInstruction 2) (Word.execute scalarEnd state).machine) 1 (.reg 13 .uxtx 0)).1 = _
  rw [evaluated,frame.1,frame.2.1,frame.2.2]
  rfl

theorem scalar_hit_domain (a : EntryInput) (state : FragmentV1Machine.State)
    (home : ∀ byte, byte < 8 → Domain a (state.machine.x 6+19616+BitVec.ofNat 64 byte))
    (content : Domain a (SDscan.Split.Line.descriptor state.machine+state.machine.x 13)) :
    Path a scalarHit state := by
  have split : scalarHit = scalarEnd++[scalarInstruction 2,scalarInstruction 3,scalarInstruction 4,scalarInstruction 5] := by decide +kernel
  rw [split,path_append]
  refine ⟨scalar_end_domain a state,?_,?_,?_,?_,trivial⟩
  · intro load size rt rn mode actual ordinary byte small
    have same : (.memory true .x 1 6 (.offset 19616) : Instr) = .memory load size rt rn mode := actual
    cases same
    change Domain a ((Word.execute scalarEnd state).machine.x 6+19616+BitVec.ofNat 64 byte)
    rw [(scalar_before_domain state).2.1]
    exact home byte small
  · intro load size rt rn mode actual ordinary byte small
    have same : (.memory true .b 0 1 (.reg 13 .uxtx 0) : Instr) = .memory load size rt rn mode := actual
    cases same
    have byteEq : byte = 0 := by change byte < 1 at small; omega
    subst byte
    rw [BitVec.add_zero]
    have address := scalar_byte_address state
    change (Arm64.address (Word.execute (scalarEnd++[scalarInstruction 2]) state).machine 1 (.reg 13 .uxtx 0)).1 = _ at address
    change Domain a ((Arm64.address (Word.execute (scalarEnd++[scalarInstruction 2]) state).machine 1 (.reg 13 .uxtx 0)).1)
    rw [address]
    exact content
  · exact nonmemory_primitive a _ _ (by decide +kernel)
  · exact nonmemory_primitive a _ _ (by decide +kernel)

theorem scalar_miss_domain (a : EntryInput) (state : FragmentV1Machine.State)
    (home : ∀ byte, byte < 8 → Domain a (state.machine.x 6+19616+BitVec.ofNat 64 byte))
    (content : Domain a (SDscan.Split.Line.descriptor state.machine+state.machine.x 13)) :
    Path a scalarMiss state := by
  have split : scalarMiss = scalarHit++[scalarInstruction 6,scalarInstruction 7] := by decide +kernel
  rw [split,path_append]
  exact ⟨scalar_hit_domain a state home content,nonmemory_path a _ _ (by decide +kernel)⟩

theorem newline_shapes :
    SShape.Split.Memory.Newline.new 0 = scalarEnd ∧
    SShape.Split.Memory.Newline.new 1 = scalarHit ∧
    SShape.Split.Memory.Newline.new 2 = scalarMiss := by decide +kernel

theorem newline_home (run : SShape.Run) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = run.a.frames) :
    ∀ byte, byte < 8 → Domain run.a (state.machine.x 6+19616+BitVec.ofNat 64 byte) := by
  intro byte small
  rw [base]
  exact SShape.Split.Memory.Bytes.direct_range run ⟨2452,by decide⟩ (by decide +kernel) byte small

theorem newline_byte_equal (run : SShape.Run) (head : List Instr) (target : FragmentV1Machine.State)
    (pair : SShape.Split.Memory.Machine run 76 (SShape.Split.Memory.Trace.stateAt run head) target) :
    SShape.Split.Memory.Newline.byteAddress (SShape.Split.Memory.Trace.stateAt run head).machine =
      SDscan.Split.Line.descriptor target.machine+target.machine.x 13 := by
  have pointers : SDscan.Split.Line.descriptor (SShape.Split.Memory.Trace.stateAt run head).machine =
      SDscan.Split.Line.descriptor target.machine := by
    unfold SDscan.Split.Line.descriptor
    rw [pair.sourceBase,pair.targetBase]
    apply Lower.readLE_congr
    intro byte small
    exact (pair.bytes _ (SShape.Split.Memory.Bytes.direct_range run ⟨2452,by decide⟩ (by decide +kernel) byte small)).1
  have cursors := pair.shared.1 13 (by decide +kernel)
  change SDscan.Split.Line.descriptor (SShape.Split.Memory.Trace.stateAt run head).machine+
    (SShape.Split.Memory.Trace.stateAt run head).machine.x 13 = _
  rw [pointers,cursors]

theorem newline_domain (run : SShape.Run) (head tail : List Instr) (target : FragmentV1Machine.State)
    (pair : SShape.Split.Memory.Machine run 76 (SShape.Split.Memory.Trace.stateAt run head) target)
    (k : Nat) (bound : k < 3) (split : run.instructions = head++SShape.Split.Memory.Newline.old k++tail) :
    Path run.a (SShape.Split.Memory.Newline.new k) target := by
  have home := newline_home run target pair.targetBase
  have content (nonzero : k ≠ 0) : Domain run.a (SDscan.Split.Line.descriptor target.machine+target.machine.x 13) := by
    have domain := SShape.Split.Memory.Newline.source_byte_domain run head tail k bound nonzero split
    rw [newline_byte_equal run head target pair] at domain
    exact domain
  match k with
  | 0 => rw [newline_shapes.1]; exact scalar_end_domain run.a target
  | 1 => rw [newline_shapes.2.1]; exact scalar_hit_domain run.a target home (content (by decide))
  | 2 => rw [newline_shapes.2.2]; exact scalar_miss_domain run.a target home (content (by decide))
  | rest+3 => omega

theorem newline_stores (a : EntryInput) (k : Nat) (bound : k < 3) (state : FragmentV1Machine.State) :
    Stores a (SShape.Split.Memory.Newline.new k) state := by
  apply no_store_path a _ state
  match k with
  | 0 => decide +kernel
  | 1 => decide +kernel
  | 2 => decide +kernel
  | rest+3 => omega

#print axioms newline_domain

#print axioms scalar_hit_domain
#print axioms scalar_miss_domain
end SDscan.Split.Line.Baseline
