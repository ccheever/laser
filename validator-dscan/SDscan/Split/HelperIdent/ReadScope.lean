import SDscan.Split.HelperIdent.ScopeScan

/-! [inferred] Non-frame shaped loads retain actual caller/pool provenance.
Direct frame accesses have their own checked slot rule in the simulation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exclude changed instruction bytes from ordinary data reads.
-/
namespace SDscan.Split.HelperIdent.ReadScope
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SShape SShape.Split.Values MacroPaths Scan
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ByteDomain (a : EntryInput) (address : Addr) : Prop :=
  SClean.MachineMemory.Ordinary a address ∨ STune.Split.Values.SourceReads.PoolContains a address

def Primitive (a : EntryInput) (i : Instr) (s : FragmentV1Machine.State) : Prop :=
  match i with
  | .memory true size _ rn mode => if rn = 6 then True else
      ∀ byte, byte < size.bytes → ByteDomain a ((Arm64.address s.machine rn mode).1+BitVec.ofNat 64 byte)
  | _ => True

def Path (a : EntryInput) : List Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | i::rest,s => Primitive a i s ∧ Path a rest (Word.exec i s)

theorem append (a : EntryInput) (left right : List Instr) (s : FragmentV1Machine.State) :
    Path a (left++right) s ↔ Path a left s ∧ Path a right (Word.execute left s) := by
  induction left generalizing s with
  | nil => simp [Path,Word.execute]
  | cons i rest ih => simp [Path,Word.execute,ih,and_assoc]

 theorem source_byte_address (s : FragmentV1Machine.State) :
    (Arm64.address (Word.exec s80 (Word.execute beforeSource s)).machine (1#5) (.reg (13#5) .uxtx 0)).1 =
      descriptor s.machine+s.machine.x 13 := by
  have ro : beforeSource.all readOnly = true := by decide +kernel
  have keep6 : beforeSource.all (SClean.RegisterPath.keeps 6) = true := by decide +kernel
  have keep13 : beforeSource.all (SClean.RegisterPath.keeps 13) = true := by decide +kernel
  let before := Word.execute beforeSource s
  have base : (Word.exec s80 before).machine.x 1 = descriptor before.machine := by
    change (Arm64.exec s80 before.machine).x 1 = _
    simp only [s80,frame_load_x,show (1 : Fin 31).val = 1 from rfl,↓reduceIte]
  have cursor : (Word.exec s80 before).machine.x 13 = s.machine.x 13 := by
    change (Arm64.exec s80 before.machine).x 13 = _
    simp only [s80,frame_load_x,show (13 : Fin 31).val = 13 from rfl,↓reduceIte]
    exact SClean.RegisterPath.execute beforeSource 13 s keep13
  have desc := descriptor_prefix beforeSource s ro keep6
  simp only [Arm64.address,State.readX,Arm64.extend,BitVec.setWidth_eq,BitVec.shiftLeft_zero]
  change (Word.exec s80 before).machine.x 1+(Word.exec s80 before).machine.x 13 = _
  rw [base,cursor,desc]

 theorem scan_tail (mode : Nat) (bound : mode < 3) (nonzero : mode ≠ 0) :
    instructions (sourcePlan mode) = beforeSource++[s80,s81]++(instructions (sourcePlan mode)).drop 6 := by
  match mode with
  | 0 => contradiction
  | 1 => decide +kernel
  | 2 => decide +kernel
  | n+3 => omega

 theorem scan_source_byte (a : EntryInput) (host : Addr) (mode : Nat) (bound : mode < 3)
    (nonzero : mode ≠ 0) (s : FragmentV1Machine.State)
    (monitor : Monitor.Path a host (instructions (sourcePlan mode)) s) :
    ByteDomain a (descriptor s.machine+s.machine.x 13) := by
  rw [scan_tail mode bound nonzero,List.append_assoc,Monitor.append] at monitor
  have primitive := monitor.2.2.2.1
  change Monitor.Footprint a s81 (Word.exec s80 (Word.execute beforeSource s)) at primitive
  have range := (show SPromote.Scope.Outside a.frames SPromote.Context.links _ 1 ∧
      (true = true → ∀ byte, byte < 1 → ByteDomain a (_+BitVec.ofNat 64 byte)) from by
    simpa [Monitor.Footprint,STune.Split.Values.SourceReads.Primitive,s81,Arm64.Size.bytes,ByteDomain] using primitive).2 rfl 0 (by decide)
  rw [source_byte_address] at range
  simpa only [BitVec.add_zero] using range

 theorem scan_target_scope (a : EntryInput) (mode : Nat) (bound : mode < 3) (s : FragmentV1Machine.State)
    (bytes : mode ≠ 0 → ByteDomain a (descriptor s.machine+s.machine.x 13)) :
    Path a (instructions (targetPlan mode)) s := by
  match mode with
  | 0 => simp [targetPlan,targetOutsidePlan,instructions,Path,Primitive,t76,t77]
  | 1 =>
    have domain := bytes (by decide)
    simpa [targetPlan,targetStopPlan,instructions,Path,Primitive,t76,t77,t78,t79,t80,t81,
      Word.exec,Arm64.execMemory,Arm64.execAdd,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,
      State.read,State.write,State.readX,State.writeX,Arm64.operand,Arm64.shift,Arm64.Width.bits,Arm64.extend,
      descriptor,Arm64.Size.bytes,BitVec.setWidth_eq,Nat.lt_one_iff,show (13 : Fin 31).val = 13 from rfl] using domain
  | 2 =>
    have domain := bytes (by decide)
    simpa [targetPlan,targetMorePlan,instructions,Path,Primitive,t76,t77,t78,t79,t80,t81,t82,t83,
      Word.exec,Arm64.execMemory,Arm64.execAdd,Arm64.execLogical,Arm64.execMoveWide,Arm64.address,Arm64.writeback,
      State.read,State.write,State.readX,State.writeX,Arm64.operand,Arm64.shift,Arm64.Width.bits,Arm64.extend,
      descriptor,Arm64.Size.bytes,BitVec.setWidth_eq,Nat.lt_one_iff,show (13 : Fin 31).val = 13 from rfl] using domain
  | n+3 => omega

 theorem scan_scope (run : SShape.Run) (mode : Nat) (bound : mode < 3)
    (source target : FragmentV1Machine.State) (pair : MachinePair run 76 source target)
    (equal : LiveEq (ordinaryLive 76) source.machine target.machine)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) (instructions (sourcePlan mode)) source) :
    Path run.a (instructions (targetPlan mode)) target := by
  have footprint := STune.Split.Values.SourceReads.direct run.a source true (1#5) (⟨2452,by decide⟩ : Fin 3238)
    pair.sourceBase run.entry.frameNoWrap (by decide +kernel)
  have address : (Arm64.address source.machine (6#5) (.offset (19616#64))).1 =
      (Arm64.address target.machine (6#5) (.offset (19616#64))).1 := by
    change source.machine.x 6+19616#64 = target.machine.x 6+19616#64
    rw [pair.sourceBase,pair.targetBase]
  have value := read_on run source target pair.memory .x (1#5) (6#5) (6#5) (.offset (19616#64)) (.offset (19616#64))
    (by decide) footprint address
  have descriptors : descriptor source.machine = descriptor target.machine := by
    simpa [STune.Split.Values.loadValue,Arm64.address,State.readX,Arm64.Size.bytes,descriptor] using value
  have cursor := equal.register 13 input13
  apply scan_target_scope run.a mode bound target
  intro nonzero
  rw [←descriptors,←cursor]
  exact scan_source_byte run.a (run.target.machine.x 30) mode bound nonzero source monitor

#print axioms scan_scope
end SDscan.Split.HelperIdent.ReadScope
