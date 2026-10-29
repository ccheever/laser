import SShape.Split.Values.Scan.Static

-- @ref LLP 0002.003#34-producers — use actual source footprints for the descriptor and byte reads of the shortened loop.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Arm64.exec

theorem read_on (run : SShape.Run) (source target : FragmentV1Machine.State)
    (memory : SPromote.MemoryFrame.EqualOn (Monitor.Domain run.a) source target)
    (size : Arm64.Size) (rt rn base : Reg) (mode addr : Address)
    (ordinary : rt ≠ 30) (primitive : Monitor.Footprint run.a (.memory true size rt rn mode) source)
    (address : (Arm64.address source.machine rn mode).1 = (Arm64.address target.machine base addr).1) :
    STune.Split.Values.loadValue source.machine size rn mode = STune.Split.Values.loadValue target.machine size base addr := by
  have primitive : SPromote.Scope.Outside run.a.frames SPromote.Context.links (Arm64.address source.machine rn mode).1 size.bytes ∧
      (true = true → ∀ byte, byte < size.bytes →
        SClean.MachineMemory.Ordinary run.a ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 byte) ∨
        STune.Split.Values.SourceReads.PoolContains run.a ((Arm64.address source.machine rn mode).1+BitVec.ofNat 64 byte)) := by
    simpa only [Monitor.Footprint,STune.Split.Values.SourceReads.Primitive,ordinary,↓reduceIte] using primitive
  unfold STune.Split.Values.loadValue
  rw [←address]
  congr 1
  apply Lower.readLE_congr
  intro byte bound
  exact (memory _ ⟨primitive.2 rfl byte bound,primitive.1 byte bound⟩).1

 theorem memory_prefix (run : SShape.Run) (source target : FragmentV1Machine.State)
    (equal : SPromote.MemoryFrame.EqualOn (Monitor.Domain run.a) source target)
    (left right : List Instr) (lc : left.all readOnly = true) (rc : right.all readOnly = true) :
    SPromote.MemoryFrame.EqualOn (Monitor.Domain run.a) (Word.execute left source) (Word.execute right target) :=
  SPromote.MemoryFrame.pair_frame _ source target _ _ equal
    (fun address _ => readOnly_frame left source lc address) (fun address _ => readOnly_frame right target rc address)

 theorem descriptor_prefix (code : List Instr) (source : FragmentV1Machine.State)
    (ro : code.all readOnly = true) (keeps : code.all (SClean.RegisterPath.keeps 6) = true) :
    descriptor (Word.execute code source).machine = descriptor source.machine := by
  unfold descriptor
  have mem : (Word.execute code source).machine.mem = source.machine.mem := funext (fun address => (readOnly_frame code source ro address).1)
  rw [mem,SClean.RegisterPath.execute code 6 source keeps]

 theorem load_prefix_byte (code : List Instr) (source : FragmentV1Machine.State)
    (ro : code.all readOnly = true) (keep6 : code.all (SClean.RegisterPath.keeps 6) = true)
    (keep13 : code.all (SClean.RegisterPath.keeps 13) = true) :
    STune.Split.Values.loadValue (Word.exec s80 (Word.execute code source)).machine .b (1#5) (.reg (13#5) .uxtx 0) = byte source.machine := by
  let before := Word.execute code source
  have base : (Word.exec s80 before).machine.x 1 = descriptor before.machine := by
    change (Arm64.exec s80 before.machine).x 1 = _
    simp only [s80,frame_load_x,show (1 : Fin 31).val = 1 from rfl,↓reduceIte]
  have cursor : (Word.exec s80 before).machine.x 13 = source.machine.x 13 := by
    change (Arm64.exec s80 before.machine).x 13 = _
    simp only [s80,frame_load_x,show (13 : Fin 31).val = 13 from rfl,↓reduceIte]
    exact SClean.RegisterPath.execute code 13 source keep13
  have mem : (Word.exec s80 before).machine.mem = source.machine.mem := by
    change (Arm64.exec s80 before.machine).mem = _
    rw [readOnly_memory s80 before.machine (by decide)]
    exact funext (fun address => (readOnly_frame code source ro address).1)
  have descriptor := descriptor_prefix code source ro keep6
  simp only [STune.Split.Values.loadValue,Arm64.address,State.readX,Arm64.extend,Arm64.Size.bytes,
    BitVec.setWidth_eq,BitVec.shiftLeft_zero]
  change ( (Word.exec s80 before).machine.mem.readLE
    ((Word.exec s80 before).machine.x 1+(Word.exec s80 before).machine.x 13) 1).setWidth 64 = _
  rw [mem,base,cursor,descriptor]
  rfl

end SShape.Split.Values.Scan
