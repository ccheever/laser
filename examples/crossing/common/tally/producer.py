"""Check lane dependencies and control transfers in the frozen tally images."""
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess as sp
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from cuts import section, audit, audit_probe
from bind import k_tail, validate as check_prior

if not __debug__:
    raise RuntimeError("Assertions required")


def capture(exe, build):
    raw = exe.read_bytes()
    digest = hashlib.sha256(raw).hexdigest()
    assert digest == build["sha256"]
    desc = sp.check_output(["otool", "-l", exe], text=True)
    addr,size,pos = section(desc,"__text")
    nm = sp.check_output(["nm", "-n", exe], text=True)
    result = dict(image=digest, section=[addr,size,pos])
    for name,n in (("laser_validate",184), ("expert",105), ("laser_outlined",41)):
        start, = re.findall(r"^([0-9a-f]+) T _"+name+"$",nm,re.M)
        pc = int(start,16)
        assert addr <= pc <= addr+size-4*n
        words = struct.unpack_from(f"<{n}I",raw,pc-addr+pos)
        result[name] = [pc,[hex(w) for w in words]]
    start, = re.findall(r"^([0-9a-f]+) T _laser_update$",nm,re.M)
    result["update"] = int(start,16)
    pc=result["update"]
    assert addr <= pc <= addr+size-0x190
    for key,off,n in (("setup",0x15c,4),("tail",0x16c,9)):
        words=struct.unpack_from(f"<{n}I",raw,pc+off-addr+pos)
        result[key]=[pc+off,list(map(hex,words))]
    return result


def quote(rec, name, start, end):
    pc,words=rec[name]
    assert 0<=start<end<=len(words)
    return [(pc+4*i,int(words[i],16)) for i in range(start,end)]


def batch(rec):
    name="laser_validate"
    base=rec[name][0]
    def cut(start,end,*exits):
        code=quote(rec,name,start,end)
        stops=[base+4*i for i in exits]
        return f"fun r m => execute {code} (observe {stops}) {end-start+1} {base+4*start} {{r := r}} ⟨m,[]⟩"
    return f"""
open Route Lap Envelope Batch
def program : Plan where
  header := {base+4*76}
  vector := {base+4*81}
  invalid := {base+4*2}
  passed := {base+4*70}
  replay := {base+4*169}
  rest := {base+4*30}
  start := {cut(62,70,76)}
  head := {cut(76,81,2,81)}
  check := {cut(163,169,70,169)}
  back := {cut(70,76,76,30)}
  words := blockCode

theorem equations : Equations program := by
  refine ⟨?_,?_,blockPass,?_,?_⟩
  · intro r m; rfl
  · intro r m; rfl
  · intro r m
    let t := merged r
    have raw : program.check r m =
      if low (t 9) < low (r 8) then exit program.passed t m else exit program.replay t m := by rfl
    rw [raw]
    unfold choose
    dsimp only
    split <;> rfl
  · intro r m; rfl
#print axioms equations


def restScan : Remainder.Plan where
  header := {base+4*35}
  success := {base+4*46}
  failure := {base+4*181}
  setup := {cut(30,35,46,35)}
  body := fun r m => execute {quote(rec,name,35,46)}
    {{observe [{base+4*35},{base+4*46},{base+4*181}] with canStop := fun l => !l.events.isEmpty}}
    12 {base+4*35} {{r := r}} ⟨m,[]⟩

theorem remainderEq : Remainder.Equations restScan := by
  refine ⟨?_,?_⟩
  · intro r m; rfl
  · intro r m; rfl
#print axioms remainderEq

def retry : Search.Plan where
  header := {base+4*170}
  bad := {base+4*177}
  missed := {base+4*176}
  init := {cut(169,170,170)}
  step := fun r m => execute {quote(rec,name,170,176)}
    {{observe [{base+4*170},{base+4*176},{base+4*177}] with canStop := fun l => !l.events.isEmpty}}
    7 {base+4*170} {{r := r}} ⟨m,[]⟩

theorem retryEq : Search.Equations retry := by
  refine ⟨?_,?_⟩ <;> intro r m <;> rfl
#print axioms retryEq

def shortScan : Short.Plan where
  header := {base+4*11}
  pass := {base+4*17}
  fail := {base+4*54}
  start := {cut(8,11,11,17)}
  body := fun r m => execute {quote(rec,name,11,17)}
    {{observe [{base+4*11},{base+4*17},{base+4*54}] with canStop := fun l => !l.events.isEmpty}}
    7 {base+4*11} {{r := r}} ⟨m,[]⟩

theorem shortEq : Short.Equations shortScan := by
  refine ⟨?_,?_⟩ <;> intro r m <;> rfl
#print axioms shortEq

def entry : Producer.Site where
  fast := ⟨program,restScan,retry⟩
  tiny := shortScan
  splitPC := {base+8}
  smallPC := {base+32}
  checkPC := {base+80}
  zeroPC := {base+4*50}
  onePC := {base+4*57}
  suffixPC := {base+4*30}
  groupsPC := {base+4*62}
  enter := fun r m => execute {quote(rec,name,0,2)+quote(rec,name,6,8)}
     (observe [{base+8},{base+32},{base+80}]) 5 {base} {{r := r}} ⟨m,[]⟩
  probe := {cut(20,30,50,57,30,62)}

theorem linked : Producer.Checked entry := by
  refine ⟨⟨equations,remainderEq,retryEq⟩,shortEq,?_,?_⟩ <;> intro r m <;> rfl
#print axioms linked

theorem verified (r : Regs) (m : Memory) (fit : Fits (r 0) (low (r 2)))
    (cut : ¬low (r 1) < low (r 2)) (v : Nat → Values) :
    ∃ t, (Producer.Accepted entry r m v t ∧ Producer.All r m) ∨
      (∃ kind, Producer.Rejected entry r m v t kind ∧ Producer.Bad r m (Producer.code kind t)) := by
  obtain ⟨t,h⟩ := Producer.verify linked r m fit cut v
  exact ⟨t,h.imp_left (fun a => ⟨a,Producer.authorized a⟩)⟩
#print axioms verified
"""


def transport(rec):
    caller=rec["laser_outlined"][0]
    base=rec["laser_validate"][0]
    def writer(first,end):
        ws=quote(rec,"laser_validate",first,end)
        return f"fun r m => execute {ws} Slot.writePolicy {end-first} {base+4*first} {{r := r}} (m,[])"
    call=quote(rec,"laser_outlined",14,15)+quote(rec,"laser_outlined",20,32)
    return f"""
def boundary : Slot.Interface where
  short := {writer(17,20)}
  full := {writer(46,50)}
  inspect := fun r m => execute {call} (Slot.nextCall {rec["update"]} {caller+128} {caller+60} {caller+136} m)
    12 {caller+56} {{r := r}} (none,[])
  retPC := {caller+128}
  abort := {caller+60}
  report := {caller+136}

theorem bridge : Slot.Equations boundary := by
  constructor
  · intro r m
    change some (Slot.Output.mk (change r 0 0) (r 30)
      (Slot.put64 (Slot.put64 m (r 3+0) 0) (r 3+0+8) 0)
      [r 3+0+8+4,r 3+0+8,r 3+0+4,r 3+0]) = _
    simp only [Slot.emitted,Slot.record,Slot.put64,Slot.cells,BitVec.add_assoc]
    rfl
  · intro r m
    rfl
  · intro r m
    have raw : boundary.inspect r m =
      if (low (r 0) == 0) != false then
        if (Slot.load64 m (r 31+16) == 0) != true then some (.stop boundary.report (Slot.load64 m (r 31+16)),Slot.status (r 31))
        else if low (r 22) < low (r 21) then some (.stop boundary.report 0x100000000,Slot.status (r 31))
        else some (.call (Slot.args r m boundary.retPC),Slot.reads (r 31))
      else some (.stop boundary.abort (r 8),[]) := by rfl
    rw [raw]
    simp
#print axioms bridge

theorem stopBeforeUpdate (r : Regs) (stack : Memory)
    (failed : low (r 0) ≠ 0 ∨ Slot.load64 stack (r 31+16) ≠ 0 ∨ low (r 22) < low (r 21)) :
    ∃ v, boundary.proceed r stack = some (.stop {caller+60} v) ∨
      boundary.proceed r stack = some (.stop {caller+136} v) := Slot.no_call bridge failed
#print axioms stopBeforeUpdate
theorem invalidCut (r : Regs) (m : Memory) (bad : low (r 1) < low (r 2)) :
    entry.enter r m = exit {base+8} (Producer.split r) m := by
  rw [linked.cut,Producer.initial,ite_eq_left bad]
  rfl
#print axioms invalidCut

def failure : Producer.Reason → Denial.Writer
  | .short => {writer(54,57)}
  | .zero => {writer(50,54)}
  | .one => {writer(57,62)}
  | .suffix => {writer(181,184)}
  | .replay => {writer(177,181)}

def widthError : Denial.Writer := {writer(2,6)}

theorem reports : ∀ k, Denial.Writes (failure k) (Producer.code k) := by
  intro k
  cases k <;> apply Denial.pair <;> intro r m
  · exact ⟨change r 0 0,rfl,rfl,rfl⟩
  · exact ⟨change (change r 8 0x200000000) 0 0,rfl,rfl,rfl⟩
  · let x : Word := ((1 : Word) &&& ~~~((0xffff : Word) <<< (32 : Nat))) ||| ((2 : Word) <<< (32 : Nat))
    have eq : x = Producer.code .one r := by unfold x; change _ = (0x200000001 : Word); decide +kernel
    refine ⟨change (change (change r 8 1) 8 x) 0 0,?_,rfl,rfl⟩
    rw [←eq]
    rfl
  · exact ⟨change r 0 0,rfl,rfl,rfl⟩
  · exact ⟨change (change r 8 (r 16-r 14)) 0 0,rfl,rfl,rfl⟩
#print axioms reports

theorem tooFew : Denial.Writes widthError (fun _ => 0x100000000) := by
  apply Denial.pair
  intro r m
  exact ⟨change (change r 8 0x100000000) 0 0,rfl,rfl,rfl⟩
#print axioms tooFew

theorem frameBound (sp : Word) (room : Denial.Space sp) :
    Denial.Footprint sp [(sp+8,0),(sp+16+8,0),(sp+16,0)] := Denial.inside room
#print axioms frameBound
"""


def chain(rec):
    pc=rec["laser_outlined"][0]
    link=pc+56
    return f"""
open Calls
{k_tail(rec)}
def entryRegs (r : Regs) := Slot.entry r {link}
def firstCall (r : Regs) :=
  execute {quote(rec,"laser_outlined",5,14)} (Slot.begin {rec["laser_validate"][0]} {link})
    10 {pc+20} {{r := r}} (none,[])

def writesBefore (r : Regs) : Slot.Zeros := [(r 31+8,0),(r 31+16+8,0),(r 31+16,0)]
theorem beginCall (r : Regs) : firstCall r = some (entryRegs r,writesBefore r) := by rfl
#print axioms beginCall

theorem badWidth (caller : Regs) (m stack : Memory) (room : Denial.Space (caller 31))
    (bad : low (caller 1) < low (caller 2)) :
    let r := entryRegs caller
    let writes := writesBefore caller
    let frame := writes.foldr (fun w m => Slot.put64 m w.1 w.2) stack
    firstCall caller = some (r,writes) ∧ Denial.Footprint (caller 31) writes ∧
    entry.enter r m = exit {rec["laser_validate"][0]+8} (Producer.split r) m ∧
    Denial.Reaches boundary widthError r (Producer.split r) (caller 31) frame 0x100000000 := by
  refine ⟨beginCall caller,frameBound _ room,invalidCut _ _ ?_,Denial.stop bridge tooFew _ _ _ _ rfl rfl rfl (by decide)⟩
  change low (low (caller 1)) < low (caller 2)
  rwa [low_low]
#print axioms badWidth

theorem handoff (caller : Regs) (m stack : Memory) (v : Nat → Values)
    (room : Denial.Space (caller 31)) (cut : ¬low (caller 1) < low (caller 2))
    (fit : Scan.Extent (Slot.view (entryRegs caller))) :
    let r := entryRegs caller
    let writes := writesBefore caller
    let frame := writes.foldr (fun w m => Slot.put64 m w.1 w.2) stack
    firstCall caller = some (r,writes) ∧ Denial.Footprint (caller 31) writes ∧ ((∃ t k, Producer.Rejected entry r m v t k ∧
      Producer.Bad r m (Producer.code k t) ∧
      Denial.Reaches boundary (failure k) r t (caller 31) frame (Producer.code k t)) ∨
    ∃ t q, Producer.Accepted entry r m v t ∧
      Slot.Pass boundary r t q (caller 31) frame ∧ Slot.Transport r m q ∧
      ∀ later after, Scan.Split (Slot.view r) later → Scan.SameKeys (Slot.view r) m after →
        Tail.Entire {rec["tail"][0]} initTail tail later after) := by
  refine ⟨beginCall caller,frameBound _ room,?_⟩
  let frame := (writesBefore caller).foldr (fun w m => Slot.put64 m w.1 w.2) stack
  let r := entryRegs caller
  have legal : ¬low (r 1) < low (r 2) := by
    change ¬low (low (caller 1)) < low (caller 2)
    rwa [low_low]
  have keys : Fits (r 0) (low (r 2)) := by
    have ok : (r 0).toNat + (low (low (r 2))).toNat*4 < 2^64 := fit.1
    rw [low_low] at ok
    exact Nat.le_of_lt ok
  obtain ⟨t,hit|miss⟩ := Producer.verify linked r m keys legal v
  · obtain ⟨q,flow,given⟩ := Slot.receive bridge linked hit
      (Slot.context caller {link}) legal fit frame
    exact .inr ⟨t,q,hit,flow,given,fun later after split same =>
      residual later after (Scan.across fit (Slot.all (Producer.authorized hit)) same split)⟩
  · obtain ⟨kind,trace,bad⟩ := miss
    exact .inl ⟨_,kind,trace,bad,Denial.rejected bridge linked reports
      (Slot.context caller {link}) frame trace bad⟩
#print axioms handoff
"""


def problem(rec):
    k = rec["laser_validate"][1]
    e = rec["expert"][1]
    arms = (
        ("block",k[81:163],"⟨16,128,[16,17],0xf00ff,[(16,.upper,span 128 128),(17,.lower,span 128 128)]⟩"),
        ("wide",e[61:103],"⟨9,64,[10],0x300ff,[(10,.upper,span 64 4 ||| span 128 64)]⟩"),
        ("single",e[24:50],"⟨9,64,[10],0x1003f,[(10,.upper,span 64 4 ||| span 128 64)]⟩"))
    src = """import Denial
open Lanes
set_option maxRecDepth 14000
set_option maxHeartbeats 5000000
"""
    for tag,words,demand in arms:
        vals = [int(w,16) for w in words]
        src += f"""
def {tag}Code : List Nat := {vals}
def {tag}Ask : Demand := {demand}
theorem {tag}Pass : accepts {tag}Ask {tag}Code := by decide +kernel
#print axioms {tag}Pass
"""
    return src+batch(rec)+transport(rec)+chain(rec)+assembly(rec)+probes(rec)

def assembly(rec):
    base=rec["expert"][0]
    text = ""
    for tag,end in (("single",50), ("wide",103)):
        after=base+4*(end+2)
        target=base+0x1c0
        text += f"""
theorem {tag}Range (r : Regs) (v : Values) (m : Memory) :
    ∃ f, Lanes.run 9 {tag}Code {{}} = some f ∧
      VectorStep.execute m {tag}Code (VectorStep.realize m (r 9) r v {{}}) =
        some (VectorStep.realize m (r 9) r v f) ∧
      addresses f = List.range 64 ∧
      let t := (VectorStep.realize m (r 9) r v f).gpr
      execute {quote(rec,"expert",end,end+2)} (observe [{after},{target}]) 3
        {base+4*end} {{r := t}} ⟨m,[]⟩ =
        (if low (t 10) < low (r 1) then exit {after} t m else exit {target} t m) ∧
      (low (t 10) < low (r 1) ↔
        (∀ i, i < 4 → low (v (64+i)) < low (r 1)) ∧
          FitsBelow (data m (r 9)) 0 64 (low (r 1))) := by
  obtain ⟨f,ran,order,written,_,proof⟩ := evidence {tag}Pass
  refine ⟨f,ran,VectorStep.replay ran m _ v,order,?_⟩
  let t := collect r f (inputs m (r 9) v)
  have mask : sources f 10 .upper = some (span 64 4 ||| span 128 64) := by
    have mem : (10,Kind.upper,span 64 4 ||| span 128 64) ∈ {tag}Ask.results := by decide
    -- Reuse the structural test on the same, deterministic file.
    have ok := {tag}Pass
    unfold accepts at ok
    change Lanes.run {tag}Ask.pointer {tag}Code {{}} = some f at ran
    rw [ran] at ok
    simp only [Bool.and_eq_true,List.all_eq_true,beq_iff_eq] at ok
    exact ok.2 _ mem
  have pass := carried (start:=64) (width:=64) (by decide) mask (r 9) m v (low (r 1)) (r 10)
  have same : t 1 = r 1 := retained (by decide) (by rw [written];decide)
  have value : low (t 10) = t 10 := by
    obtain ⟨i,_,e⟩ := (proof 10 .upper (span 64 4 ||| span 128 64) (by decide)
      (inputs m (r 9) v) (r 10)).taken
    change t 10 = _ at e
    rw [e,low_low]
  constructor
  · have raw : execute {quote(rec,"expert",end,end+2)} (observe [{after},{target}]) 3
        {base+4*end} {{r := t}} ⟨m,[]⟩ =
        (if low (t 10) < low (t 1) then exit {after} t m else exit {target} t m) := by rfl
    rw [same] at raw
    exact raw
  · change low (t 10) < _ ↔ _
    rw [value]
    exact pass
#print axioms {tag}Range
"""
    return text


def probes(rec):
    caller,words=rec["laser_outlined"]
    pre=quote(rec,"laser_outlined",14,15)+quote(rec,"laser_outlined",20,32)
    outside = (int(words[20],16) & ~(0xfff<<10)) | (10<<10)
    truncated = int(words[21],16) ^ (1<<31)
    init = quote(rec,"laser_outlined",5,14)
    init[5] = (caller+40, (int(words[10],16) & ~(0xfff<<10)) | (10<<10))
    changed=int(words[26],16) ^ (1 | (1<<10))
    return f"""
-- Do not execute any modified image. Distinguish failed interpretation,
-- a real stop before the call, and a call delivering two extrema.
def demand (code : Code) (fuel status error : Nat) : Option (Nat × Word × Word) :=
  let r : Regs := fun i => match i with
    | 0 => BitVec.ofNat 64 status | 20 => 100 | 21 => 128 | 22 => 131 | 31 => 800 | _ => 0
  let m := Slot.put64 (Slot.record (fun _ => 0) 816 1 2) 816 (BitVec.ofNat 64 error)
  match execute code (Slot.nextCall {rec["update"]} {caller+128} {caller+60} {caller+136} m)
    fuel {caller+56} {{r := r}} (none,[]) with
  | some (.stop pc _,_) => some (pc,0,0)
  | some (.call t,_) => some (0,t 4,t 5)
  | none => none

def actualCall : Code := {pre}
example : demand actualCall 12 0 0 = some (0,1,2) := by decide +kernel
example : demand actualCall 12 1 0 = some ({caller+60},0,0) := by decide +kernel
example : demand actualCall 12 0 1 = some ({caller+136},0,0) := by decide +kernel
example : demand actualCall 11 0 0 = none := by decide +kernel
example : demand (actualCall.set 12 ({caller+124},{int(words[31],16)+1})) 12 0 0 = none := by decide +kernel
example : demand (actualCall.set 7 ({caller+104},{changed})) 12 0 0 = some (0,2,1) := by decide +kernel

-- Width failure and index zero have no bits set in the low word.
def narrowStatus := actualCall.set 2 ({caller+84},{truncated})
example : demand actualCall 12 0 0x100000000 = some ({caller+136},0,0) := by decide +kernel
example : demand actualCall 12 0 0x200000000 = some ({caller+136},0,0) := by decide +kernel
example : demand narrowStatus 12 0 0x100000000 = some (0,1,2) := by decide +kernel
example : demand narrowStatus 12 0 0x200000000 = some (0,1,2) := by decide +kernel
example : Denial.Space 0xffffffffffffffb0 := by unfold Denial.Space; decide
example : ¬ Denial.Space 0xffffffffffffffc0 := by unfold Denial.Space; decide
example : (execute {init} (Slot.begin {rec["laser_validate"][0]} {caller+56}) 10 {caller+20}
    {{r := fun _ => 0}} (none,[])).map Prod.snd =
    some [(80,0),(24,0),(16,0)] := by decide +kernel
example : ¬ Denial.Footprint 0 [(80,0),(24,0),(16,0)] := by
  intro h
  exact (show ¬ Within 0 20 80 by unfold Within; decide) (h 80 (by decide))
example : (VectorStep.concrete (fun _ => 0)
    ⟨fun _ => 0,fun _ _ => 0xffffffff80000001,[]⟩ (.copy 5 1)).gpr 5 = 0x80000001 := by decide +kernel
example : Producer.code .replay (fun i => if i = 14 then 0xfffffffdffffff80 else 0) =
    0x200000080 := by decide +kernel

-- Even when the loaded value is still zero, a read at SP+80 breaks the footprint.
def locations (code : Code) : Option Slot.Cells :=
  let r : Regs := fun i => if i == 31 then 800 else 0
  (execute code (Slot.nextCall {rec["update"]} {caller+128} {caller+60} {caller+136} (fun _ => 0))
    12 {caller+56} {{r := r}} (none,[])).map Prod.snd
example : locations actualCall = some (Slot.reads 800) := by decide +kernel
example : locations (actualCall.set 1 ({caller+80},{outside})) = some [828,824,884,880] := by decide +kernel

-- Differing data dependencies, even with exactly the right read order.
example : accepts blockAsk (blockCode.set 4 0x6ea46490) = false := by decide +kernel
example : accepts blockAsk (blockCode.set 4 0x6ea06c90) = false := by decide +kernel
example : accepts blockAsk (blockCode.set 2 0xad401604) = false := by decide +kernel
example : accepts blockAsk (blockCode.set 81 0x1e260012) = false := by decide +kernel
example : accepts blockAsk (blockCode.set 3 0xad431e26) = false := by decide +kernel
example : accepts blockAsk (blockCode.set 4 0x6ea46410) = true := by decide +kernel
example : Lanes.run 16 [0x1e260010,0xad400600] {{}} |>.isNone := by decide +kernel
example : Lanes.decode 0xad400200 = none := by decide +kernel
example : Lanes.decode 0xad7f0600 = none := by decide +kernel

-- A dead write to a preserved vector register must also be noticed.
example : accepts blockAsk (blockCode ++ [0x6ea06408]) = false := by decide +kernel
example : extended 0 0xb85fc40b = none := by decide +kernel
example : extended 0 0xb8404400 = none := by decide +kernel
example : ¬ Within 100 3 112 := by unfold Within; decide
example : ¬ Denial.Space 0xfffffffffffffff0 := by unfold Denial.Space; decide
example : pick .upper 0x80000000 0x7fffffff = 0x80000000 := by decide +kernel

-- No tail transfer by memory alone. Changing the count loses the split.
def original : Regs := fun i => if i == 0 then 100 else if i == 1 then 9 else 1
def destination : Regs := change original 2 136
example : Scan.Split original destination := ⟨rfl,rfl,rfl,rfl⟩
example : ¬ Scan.Split original (change destination 1 8) := by
  intro h
  exact (by decide : low (change destination 1 8 1) ≠ low (original 1)) h.size
example : ¬ Scan.Split original (change destination 0 104) := by
  intro h
  exact (by decide : change destination 0 104 0 ≠ original 0) h.ptr
example : ¬ Scan.Split original (change destination 2 140) := by
  intro h
  exact (by decide : change destination 2 140 2 ≠ original 0 + low (original 1)*4) h.suffix
example : ¬ Scan.Split original (change destination 3 0) := by
  intro h
  exact (by decide : low (change destination 3 0 3) ≠ low (original 2)) h.limit
"""

def validate(info,build,prior):
    assert info["image"]==build["sha256"]==prior["image"]
    addr,size,pos=info["section"]
    assert info["section"]==prior["text"]
    assert 0<=pos<=pos+size<=build["bytes"] and addr%4==0
    for key in ("update","setup","tail"):
        assert info[key]==prior[key]
    occupied=[]
    for name,n in (("laser_validate",184),("expert",105),("laser_outlined",41),("setup",4),("tail",9)):
        start,words=info[name]
        if name in build["entry"]:
            assert start==int(build["entry"][name],16)
        end=start+4*n
        assert addr<=start<end<=addr+size and start%4==0
        assert all(end<=a or b<=start for a,b in occupied)
        assert len(words)==n and all(0<=int(w,16)<2**32 for w in words)
        occupied.append((start,end))
    assert info["update"]==info["laser_validate"][0]+184*4


def records(root,live):
    builds=json.loads((root/"build.json").read_text())
    prior=json.loads((root/"calls.json").read_text())
    dest=root/"producer.json"
    saved={} if live else json.loads(dest.read_text())
    for letter in "AB":
        build=builds[letter]
        if live:
            info=capture(root.parent/letter,build)
        else:
            info=saved[letter]["data"]
        digest=hashlib.sha256(json.dumps(info,sort_keys=True).encode()).hexdigest()
        if live:
            saved[letter]=dict(data=info,sha256=digest)
        assert saved[letter]["sha256"]==digest
        previous=prior[letter]['data']
        check_prior(previous,build)
        assert hashlib.sha256(json.dumps(previous,sort_keys=True).encode()).hexdigest()==prior[letter]['sha256']
        validate(info,build,previous)
        yield letter,info
    if live:
        dest.write_text(json.dumps(saved,indent=2,sort_keys=True)+"\n")


def check(roots,live):
    with TemporaryDirectory() as folder:
        env=dict(os.environ,LEAN_PATH=folder)
        def lean(*args):
            try:
                return sp.check_output(["lean","-j2","-DwarningAsError=true",*args],
                                       env=env,cwd=HERE,text=True,stderr=sp.STDOUT)
            except sp.CalledProcessError as err:
                print(err.output[:1300])
                raise
        shared=["Return","Route","Lanes","Vector"]
        local=["Calls","Lap","Frame","Scan","Tail","Envelope","Batch","Remainder",
               "Search","Short","Producer","Saved","Slot","Denial"]
        for name in shared+local:
            p=HERE.parent if name in shared else HERE
            lean("-R",p,"-o",Path(folder)/(name+".olean"),p/(name+".lean"))
        tmp=Path(folder)/"Checks.lean"
        audit_probe(lean,tmp)
        for root in roots:
            for layout,record in records(root,live):
                tmp.write_text(problem(record))
                audit(lean(tmp),23)
                print(root.name,layout,record["image"][:12],"23 statements plus controls passed",flush=True)


def probe(work):
    exe=work/"probe"
    sp.run(["rustc","+1.99.1","--edition=2024","-O","-Clink-arg="+str(work/"calls.a"),
            HERE/"probe.rs","-o",exe],check=True)
    recorded=json.loads((work/"results/producer.json").read_text())
    nm=sp.check_output(["nm","-n",exe],text=True)
    addr,size,pos=section(sp.check_output(["otool","-l",exe],text=True),"__text")
    raw=exe.read_bytes()
    for name,label,off in (("laser_validate","laser_validate",0),("laser_update","setup",0x15c),
                           ("laser_update","tail",0x16c)):
        start,=re.findall(r"^([0-9a-f]+) T _"+name+"$",nm,re.M)
        pc=int(start,16)+off
        expected=recorded["A"]["data"][label][1]
        assert expected==recorded["B"]["data"][label][1]
        assert addr<=pc<=addr+size-len(expected)*4
        actual=struct.unpack_from(f"<{len(expected)}I",raw,pos+pc-addr)
        assert list(map(hex,actual))==expected
        print(label,len(actual),"identical words",flush=True)
    sp.run([exe],check=True)


if __name__=="__main__":
    if sys.argv[1:2]==["--probe"]:
        assert len(sys.argv)==3
        probe(Path(sys.argv[2]).resolve())
        sys.exit(0)
    live=len(sys.argv)>1
    folders=[Path(arg).resolve()/"results" for arg in sys.argv[1:]] if live else [
        HERE/"results", HERE/"sensitivity"]
    check(folders,live)
