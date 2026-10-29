import SShape.Split.Values.Scan.Memory
import SShape.Split.Values.Scan.SourceProbe

-- @ref LLP 0002.003#34-producers — obtain both load footprints from the actual returning source path, then identify the byte.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Arm64.exec

 theorem valid_of_check (p : Plan) (checked : validCheck p = true) : ValidPlan p := by
  intro index instruction member
  exact of_decide_eq_true (List.all_eq_true.mp checked (index,instruction) member)

 theorem byte_equal (run : SShape.Run) (source target : FragmentV1Machine.State)
    (pair : MachinePair run 76 source target)
    (equal : LiveEq (ordinaryLive 76) source.machine target.machine)
    (code : List Instr) (located : Word.Located STune.tunedImage code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source)
    (inside : decide ((source.machine.x 9).toNat ≤ (source.machine.x 13).toNat) = false) :
    byte source.machine = byte target.machine := by
  have checked := probe_checked
  simp only [probeCheck,Bool.and_eq_true,decide_eq_true_eq] at checked
  rcases checked with ⟨⟨⟨⟨⟨⟨⟨⟨valid,sourceRO⟩,source6⟩,source13⟩,targetRO⟩,target6⟩,target13⟩,inputs⟩,points⟩
  have sourceBeforeRO : beforeSource.all readOnly = true := by decide +kernel
  have pc := sourceProbe source.machine run.a.imageBase pair.sourcePC inside
  have entry : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
  have probe : sourceProbePlan = probeSource := rfl
  rw [probe] at pc
  have localLocated := (plan_located probeSource run.a.imageBase 82 source entry (valid_of_check _ valid) pc.1).1
  have outside (index : Nat) (bound : index < STune.tunedImage.intentions.length) :
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ run.target.machine.x 30 := by
    rw [entry]
    apply host_outside run index
    rw [←STune.DecodeFacts.instruction_count]
    omega
  obtain ⟨rest,split⟩ := returning_prefix STune.tunedImage (run.target.machine.x 30) (instructions probeSource) code source
    (by rw [STune.DecodeFacts.instruction_count]; decide) outside localLocated located returned
  have prefixMon := ((Monitor.append run.a (run.target.machine.x 30) (instructions probeSource) rest source).mp
    (by rw [←split]; exact monitor)).1
  change Monitor.Path run.a (run.target.machine.x 30) (beforeSource++[s80,s81]) source at prefixMon
  have loads := ((Monitor.append run.a (run.target.machine.x 30) beforeSource [s80,s81] source).mp prefixMon).2
  let ls := Word.execute beforeSource source
  let lt := Word.execute beforeTarget target
  let cs := Word.exec s80 ls
  let ct := Word.exec s80 lt
  have memBefore := memory_prefix run source target pair.memory beforeSource beforeTarget sourceBeforeRO targetRO
  have base : ls.machine.x 6 = lt.machine.x 6 := by
    rw [SClean.RegisterPath.execute beforeSource 6 source source6,SClean.RegisterPath.execute beforeTarget 6 target target6]
    exact pair.sourceBase.trans pair.targetBase.symm
  have descriptorEqual := read_on run ls lt memBefore .x (1#5) (6#5) (6#5) (.offset (19616#64)) (.offset (19616#64))
    (by decide) loads.1 (by change ls.machine.x 6+19616 = lt.machine.x 6+19616; rw [base])
  have x1 : cs.machine.x 1 = ct.machine.x 1 := by
    change (Arm64.exec s80 ls.machine).x 1 = (Arm64.exec s80 lt.machine).x 1
    simpa only [s80,frame_load_x,show (1 : Fin 31).val = 1 from rfl,↓reduceIte] using (show descriptor ls.machine = descriptor lt.machine from by
      simpa [STune.Split.Values.loadValue,Arm64.address,State.readX,Arm64.Size.bytes,descriptor] using descriptorEqual)
  have x13 : cs.machine.x 13 = ct.machine.x 13 := by
    change (Arm64.exec s80 ls.machine).x 13 = (Arm64.exec s80 lt.machine).x 13
    simp only [s80,frame_load_x,show (13 : Fin 31).val = 13 from rfl,↓reduceIte]
    rw [SClean.RegisterPath.execute beforeSource 13 source source13,SClean.RegisterPath.execute beforeTarget 13 target target13]
    exact equal.register 13 inputs.1
  have memAfter : SPromote.MemoryFrame.EqualOn (Monitor.Domain run.a) cs ct := by
    exact SPromote.MemoryFrame.pair_frame _ ls lt cs ct memBefore
      (fun address _ => no_store_frame s80 ls (by rfl) address)
      (fun address _ => no_store_frame s80 lt (by rfl) address)
  have byteRead := read_on run cs ct memAfter .b (3#5) (1#5) (1#5) (.reg (13#5) .uxtx 0) (.reg (13#5) .uxtx 0)
    (by decide) loads.2.2.1 (by
      simp only [Arm64.address,State.readX,Arm64.extend,BitVec.setWidth_eq,BitVec.shiftLeft_zero]
      change cs.machine.x 1+cs.machine.x 13 = ct.machine.x 1+ct.machine.x 13
      rw [x1,x13])
  rw [load_prefix_byte beforeSource source sourceBeforeRO source6 source13,
    load_prefix_byte beforeTarget target targetRO target6 target13] at byteRead
  exact byteRead

#print axioms byte_equal
end SShape.Split.Values.Scan
