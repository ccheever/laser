import SDscan.Split.Quote.ReadOnly
import SDscan.Split.Quote.Advance
import SDscan.Split.Quote.Refusal

/-! [inferred] The conditional and hit paths have explicit visited PCs;
the local fetch lemma then excludes every zero hole on those paths.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — check the internal branch visits, not just final PC arithmetic.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape.Split.Memory.Classifiers
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem advance_at (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4407))
    (zero : state.machine.x 0 = 0#64) : At [4407,4408,4409,4410] state := by
  simp +instances [At,vector,regions,Word.exec,exec_cb,exec_sub,
    SShape.Split.Memory.Classifiers.exec_add,stackOperand,condition3,zero,pc,
    Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,BitVec.add_assoc]

 theorem hit_at (state : FragmentV1Machine.State)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4412))
    (inside : state.machine.x 11+((state.machine.x 0).reverse.clz >>> 2) < state.machine.x 9) :
    At [4412,4413,4414,4415,4416,4417,4418,4419,4420,4421,4422] state := by
  have ge : (state.machine.x 9).ule (state.machine.x 11+((state.machine.x 0).reverse.clz >>> 2)) = false := by
    simp only [BitVec.ule_eq_decide,decide_eq_false_iff_not,BitVec.le_def,BitVec.lt_def] at inside ⊢
    omega
  simp +instances [At,vector,regions,Word.exec,exec_cb,exec_sub,
    SShape.Split.Memory.Classifiers.exec_add,stackOperand,condition2,ge,pc,
    Arm64.execBit,Arm64.execMemory,Arm64.execLogical,Arm64.address,Arm64.extend,
    Arm64.writeback,Arm64.Size.bytes,Arm64.State.read,Arm64.State.readX,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,quoteFlags,read_byte,BitVec.add_assoc]

 theorem advance_safe (state : FragmentV1Machine.State) : Word.Safe advance state := by
  simp [advance,vectorPath,vector,regions,Word.Safe,Lower.accesses]

 theorem advance_fetched (state : FragmentV1Machine.State)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) state)
    (pc : state.machine.pc = state.entry.input.imageBase+BitVec.ofNat 64 (4*4407))
    (zero : state.machine.x 0 = 0#64) :
    Word.Decodes advance state ∧ Word.InCode (after 2).toArtifact advance state := by
  apply vector_fetch _ state runtime (advance_safe state) (advance_at state pc zero)
  intro i member
  simp only [List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl <;> constructor <;> decide

#print axioms hit_at
#print axioms advance_fetched
end SDscan.Split.Quote
