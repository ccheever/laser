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
from bind import k_tail, updater, validate as check_prior, capture as capture_prior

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
    assert addr <= pc <= addr+size-242*4
    result['body']=[pc,list(map(hex,struct.unpack_from('<242I',raw,pc-addr+pos)))]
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
        if (Slot.load64 m (r 31+16) == 0) != true then some (.stop boundary.report (Slot.load64 m (r 31+16)) (r 19) (r 31),Slot.status (r 31))
        else if low (r 22) < low (r 21) then some (.stop boundary.report 0x100000000 (r 19) (r 31),Slot.status (r 31))
        else some (.call (Slot.args r m boundary.retPC),Slot.reads (r 31))
      else some (.stop boundary.abort (r 8) (r 19) (r 31),[]) := by rfl
    rw [raw]
    simp
#print axioms bridge

theorem stopBeforeUpdate (r : Regs) (stack : Memory)
    (failed : low (r 0) ≠ 0 ∨ Slot.load64 stack (r 31+16) ≠ 0 ∨ low (r 22) < low (r 21)) :
    ∃ v, boundary.proceed r stack = some (.stop {caller+60} v (r 19) (r 31)) ∨
      boundary.proceed r stack = some (.stop {caller+136} v (r 19) (r 31)) := Slot.no_call bridge failed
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
  · exact ⟨change r 0 0,rfl,rfl,rfl,rfl⟩
  · exact ⟨change (change r 8 0x200000000) 0 0,rfl,rfl,rfl,rfl⟩
  · let x : Word := ((1 : Word) &&& ~~~((0xffff : Word) <<< (32 : Nat))) ||| ((2 : Word) <<< (32 : Nat))
    have eq : x = Producer.code .one r := by unfold x; change _ = (0x200000001 : Word); decide +kernel
    refine ⟨change (change (change r 8 1) 8 x) 0 0,?_,rfl,rfl,rfl⟩
    rw [←eq]
    rfl
  · exact ⟨change r 0 0,rfl,rfl,rfl,rfl⟩
  · exact ⟨change (change r 8 (r 16-r 14)) 0 0,rfl,rfl,rfl,rfl⟩
#print axioms reports

theorem tooFew : Denial.Writes widthError (fun _ => 0x100000000) := by
  apply Denial.pair
  intro r m
  exact ⟨change (change r 8 0x100000000) 0 0,rfl,rfl,rfl,rfl⟩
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
  refine ⟨beginCall caller,frameBound _ room,invalidCut _ _ ?_,Denial.stop bridge tooFew _ _ _ _ rfl rfl rfl rfl (by decide)⟩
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


def body(rec,previous):
    start,words=rec["body"]
    pc,public=rec["laser_outlined"]
    validator,check=rec["laser_validate"]
    peer,loop=previous["packet"]["add_counts"]
    prefix = f"""
open Rows
def image : Image := ⟨{start},{[int(w,16) for w in words]}⟩
def callerImage : Image := ⟨{pc},{[int(w,16) for w in public]}⟩
def images : Mapped.Images := ⟨callerImage,⟨{validator},{[int(w,16) for w in check]}⟩,
    image,⟨{peer},{[int(w,16) for w in loop]}⟩⟩
""" + updater("peer",previous["packet"])
    return prefix + """
theorem cellsOK : Rows.Checked image := by
  unfold Rows.Checked
  simp only [Fin.forall_fin_succ,Fin.forall_fin_zero,and_true]
  repeat' first | constructor | intro r m; rfl
#print axioms cellsOK

theorem counted : Groups.Checked image := by
  refine ⟨cellsOK,?_,?_,?_⟩ <;> intro r m <;> rfl
#print axioms counted

open Choice
theorem dispatchOK : Choice.Checked image := by
  constructor
  · intro r m
    let std := if (low (r 3) == 0) != false then Groups.jump image 100 r m
      else if low (r 1) < 8 then Groups.jump image 87 r m else Groups.jump image 30 r m
    let t := Choice.compare r
    have edge : dispatch image r m =
      if low (r 1) < 64 then std else
        if low (r 5) < low (r 3) then
          if low (r 5) = low (r 4) then Groups.jump image 7 t m
          else if low (r 4) < low (r 5) then
            if 3 < low (t 8) then Groups.jump image 30 t m else Groups.jump image 22 t m
          else Groups.jump image 30 t m
        else std := by rfl
    rw [edge]
    simp [std,t,decision,ordinary]
  · intro r m
    have edge : image.block 7 4 [11] r m =
        Segment.endAt (image.pc 11) (Choice.done r m)
          ⟨put m (address r) (low (Choice.sum r m)),
           [.write (address r) (low (Choice.sum r m)),.read (address r)]⟩ := by rfl
    rw [edge]
    unfold effects output Choice.sum
    simp only [Calls.low_low]
#print axioms dispatchOK

theorem stackOK : Stack.Checked image callerImage := by
  constructor
  · intro q m; rfl
  · intro i h t m; rcases h with rfl | rfl <;> rfl
  · intro t m
    have raw : Stack.visit callerImage 32 2 [15,34] t m =
      if (low (t 0) == 0) != true then
        some ⟨t,.atPC (callerImage.pc 15),m,[]⟩
      else some ⟨change t 8 (Slot.load64 m (t 31+8)),.atPC (callerImage.pc 34),m,[.read (t 31+8)]⟩ := by rfl
    rw [raw]
    simp [Stack.resume]
    split <;> rfl
#print axioms stackOK

theorem publicOK : Wrapper.Checked callerImage := by
  constructor <;> intro r m <;> rfl
#print axioms publicOK

def process : Chain.Program :=
  ⟨callerImage,image,entry,boundary,failure,widthError,initTail,tail,step_peer⟩

theorem aligned : process = Mapped.program images := by
  -- The independently quoted cuts must match the image projection.
  have e : failure = Mapped.reject images.validator := by
    funext reason
    cases reason <;> rfl
  unfold process
  rw [e]
  rfl
#print axioms aligned

theorem active : Chain.Checked process := by
  exact ⟨publicOK,stackOK,beginCall,rfl,rfl,linked,reports,tooFew,bridge,
    ⟨counted,dispatchOK,loadBounds,tailStep⟩,lap_peer⟩
#print axioms active

theorem bound : Mapped.Bound images :=
  ⟨⟨rfl,rfl,rfl,rfl⟩,rfl,init_peer,aligned ▸ active⟩
#print axioms bound

theorem whole (r : Regs) (m mem : Memory) (v : Nat → Values)
    (frame : Wrapper.Room r) (room : Chain.Room r) : Chain.Outcome (Mapped.program images) r m mem v :=
  Mapped.replay bound r m mem v frame room
#print axioms whole

theorem frontier (r q : Regs) (m : Memory)
    (ok : Slot.Transport (Chain.entry (Mapped.program images) r) m q) :
    (Chain.Narrow r m ↔ Flow.Open image (Stack.pushed q) m) ∧
    (Chain.Narrow r m → ∀ mem, ¬ Chain.Complete (Mapped.program images) r q m mem) :=
  Chain.boundary bound.run ok
#print axioms frontier

theorem shared (r : Regs) (m mem : Memory) (v : Nat → Values)
    (layout : Regions.Layout r) :
    let g := Mapped.program images
    LocalStep.NoByteRequest (images.peer.code 0 11) ∧
    Chain.Outcome g r m mem v ∧
    (¬ low (r 1) < low (r 2) →
        Chain.Rejected g r m mem v ∨ LocalStep.AtCall g r m mem v) := by
  exact ⟨LocalStep.noByte (by decide +kernel),whole r m mem v layout.frame layout.data,
         LocalStep.client bound r m mem v layout⟩
#print axioms LocalStep.carry
#print axioms LocalStep.client
#print axioms shared

-- Check both O2 cuts with a stricter observer. The actual step
-- cannot use a byte request to impersonate the loop back edge.
theorem explicitHeader : Peer.Checked images := by
  intro r m
  exact ⟨rfl,rfl⟩
#print axioms explicitHeader
#print axioms Writes.logged

theorem errorReload : Report.Checked callerImage := by
  intro r m ok bad
  have step : Report.reload callerImage r m =
      if (low (r 0) == 0) != false then
        if (Slot.load64 m (r 31+16) == 0) != true then
          some ⟨change r 8 (Slot.load64 m (r 31+16)),.atPC (callerImage.pc 34),m,[.read (r 31+16)]⟩
        else some ⟨change r 8 (Slot.load64 m (r 31+16)),.atPC (callerImage.pc 22),m,[.read (r 31+16)]⟩
      else some ⟨r,.atPC (callerImage.pc 15),m,[]⟩ := by rfl
  rw [step]
  simp [ok]
  exact fun eq => (bad eq).elim
#print axioms errorReload

#print axioms Route.Transport.run
#print axioms Journal.project
#print axioms Stamp.success
#print axioms Stamp.rejection

theorem entered : Stamp.Checked images := by
  intro r m c
  rfl
#print axioms entered
#print axioms Stamp.instanceAt
theorem unified (r : Regs) (m : Memory) (v : Nat → Values) (layout : Regions.Layout r) :
    Unified.Outcome images r m v :=
  Unified.replay bound errorReload explicitHeader entered r m v layout
#print axioms unified
#print axioms Unified.Outcome.rejects
#print axioms Unified.Outcome.runs

-- Reach the first word of the captured vector accumulator. No statement
-- describes a step of the vector accumulator beyond this cut.
theorem narrowStart (q : Regs) (m : Memory) (stop : Flow.Open image q m) :
    let r := Choice.compare q
    image.block 22 3 [25,104] r m =
      Groups.jump image 104 (change r 8 (low (r 1))) m := by
  let r := Choice.compare q
  let s := change r 8 (low (r 1))
  have step : image.block 22 3 [25,104] r m =
      if s 8 < 4 then Groups.jump image 25 s m else Groups.jump image 104 s m := by rfl
  have big : 64 ≤ (s 8).toNat := stop.1.1
  have ge : ¬s 8 < 4 := by rw [BitVec.lt_def]; change ¬ _ < 4;omega
  rw [ite_eq_right ge] at step
  exact step
#print axioms narrowStart

theorem groupAgreement (k o : Regs) (m : Memory)
    (args : Scatter.Arguments k o) (ok : Rights k m) (many : 8 ≤ (low (k 1)).toNat) :
    ∃ out mid, Groups.Through image k m out mid ∧ Groups.Keep k out ∧
      Scatter.Agrees (image.pc 91) initTail tail step_peer out o m mid :=
  Groups.agrees counted loadBounds tailStep lap_peer args ok many
#print axioms groupAgreement
""" + update_controls()


def update_controls():
    # Change only the input to the model. Never run modified instructions.
    return """
def variant (a : Image) (index replacement : Nat) : Image :=
  { a with words := a.words.set index replacement }

def branches (a : Image) (n bins lo hi : Word) :=
  let r : Regs := fun | 1 => n | 3 => bins | 4 => lo | 5 => hi | _ => 0
  match dispatch a r (fun _ => 0) with
  | some (.done _ target _) => some target.toNat
  | _ => none

example : branches image 0 0 0 0 = some (image.pc 100) := by decide +kernel
example : branches image 7 4 0 0 = some (image.pc 87) := by decide +kernel
example : branches image 8 4 0 0 = some (image.pc 30) := by decide +kernel
example : branches image 63 4 0 0 = some (image.pc 30) := by decide +kernel
example : branches image 64 4 3 3 = some (image.pc 7) := by decide +kernel
example : branches image 64 4 0 3 = some (image.pc 22) := by decide +kernel
example : branches image 0xffffffff 5 0 4 = some (image.pc 30) := by decide +kernel
example : branches (variant image 21 0x54000122) 64 4 0 3 = some (image.pc 30) := by decide +kernel

def inputs : Regs := fun
  | 1 => 8 | 2 => 200 | 3 => 2 | 8 => 0xabcdef00000001 | 9 => 116 | 10 => 8
  | _ => 0

def boundaryPC (a : Image) (i n x y : Nat) :=
  match a.block i n [x,y] inputs (fun _ => 0) with
  | some (.done _ pc _) => some pc.toNat
  | _ => none

example : boundaryPC image 33 2 35 100 = some (image.pc 35) := by decide +kernel
example : boundaryPC (variant image 34 0x54000842) 33 2 35 100 = some (image.pc 100) := by decide +kernel
example : boundaryPC image 83 4 33 87 = some (image.pc 87) := by decide +kernel
example : boundaryPC (variant image 85 0xf1000508) 83 4 33 87 = some (image.pc 33) := by decide +kernel

def firstLog (a : Image) :=
  let mem : Memory := fun i => if i = 100 then 1 else if i = 204 then 0xffffffff else 0
  match a.block 35 6 [41] inputs mem with
  | some (.done _ _ log) => log.events
  | _ => []

example : firstLog image = [.write 204 0,.read 204,.read 100] := by decide +kernel
example : firstLog (variant image 35 0xb940112b) =
    [.write 200 1,.read 200,.read 132] := by decide +kernel
example : firstLog (variant image 37 0x1a9f816b) =
    [.write 200 1,.read 200,.read 100] := by decide +kernel

def hotValue (a : Image) :=
  match a.block 7 4 [11] (change inputs 1 0x100000040) (fun _ => 0xfffffff0) with
  | some (.done _ _ log) => some (log.mem 200)
  | _ => none

example : hotValue image = some 48 := by decide +kernel
example : hotValue (variant image 9 0x0b080108) = some 0xffffffe0 := by decide +kernel

def saves : Regs := fun
  | 31 => 800 | 41 => 0xffff000000010009 | 40 => 0xaaaa000000010008
  | 6 => 808 | 19 => 1000 | 8 => 0x200000000
  | _ => 0

def restored (a : Image) := do
  let start ← Stack.visit a 0 1 [1] saves (fun _ => 0)
  let finish ← Stack.visit a 100 4 [] start.r start.mem
  return (finish.r 31,finish.r 41,finish.r 40,finish.log)

example : restored image = some (800,saves 41,saves 40,
    [.read 792,.read 784,.write 808 0]) := by decide +kernel
example : (restored (variant image 0 0x6dbf23ea)).map (fun t => t.2.1) =
    some 0 := by decide +kernel
example : (restored (variant image 102 0x6cc227e8)).map (fun t => (t.1,t.2.1,t.2.2.1)) =
    some (816,saves 40,saves 41) := by decide +kernel

def stored (a : Image) :=
  (Stack.visit a 34 2 [36] saves (fun _ => 0)).map Stack.End.log

example : stored callerImage = some [.write 1000 0x200000000] := by decide +kernel
example : stored (variant callerImage 35 0xf9000288) = some [.write 0 0x200000000] := by decide +kernel
example : ¬ Wrapper.Room (change saves 31 80) := by unfold Wrapper.Room; decide +kernel
example : ¬ Wrapper.Room (change saves 31 104) := by unfold Wrapper.Room; decide +kernel
example : Wrapper.Room (change saves 31 96) := by unfold Wrapper.Room; decide +kernel

def testLayout (n dest : Word) : Regs := fun
  | 0 => 640 | 1 => n | 3 => dest | 31 => 800 | _ => 0

-- A packet can abut the output, which can abut the 96-byte frame.
example : Regions.Layout (testLayout 14 696) := by
  constructor
  all_goals try unfold Wrapper.Room
  all_goals try unfold Regions.Range.away
  all_goals decide +kernel
example : ¬ Regions.Layout (testLayout 15 696) := by
  intro h
  exact (by unfold Regions.Range.away; decide +kernel : ¬ (Regions.output (testLayout 15 696)).away
    (Regions.packet (testLayout 15 696))) h.outData
example : ¬ Regions.Layout (testLayout 14 704) := by
  intro h
  exact (by unfold Regions.Range.away; decide +kernel : ¬ (Regions.output (testLayout 14 704)).away
    (Regions.stack (testLayout 14 704))) h.localOut
example : ¬ Regions.Layout (testLayout 17 632) := by
  intro h
  exact (by unfold Regions.Range.away; decide +kernel : ¬ (Regions.stack (testLayout 17 632)).away
    (Regions.packet (testLayout 17 632))) h.localData

def savedLink (a : Image) := do
  let r := change saves 30 0x1234567887654321
  let start ← Stack.visit a 0 5 [5] r (fun _ => 0)
  let finish ← Stack.visit a 36 5 [] start.r start.mem
  return finish.stop

example : savedLink callerImage = some (.back 0x1234567887654321) := by decide +kernel
example : savedLink (variant callerImage 36 0xa9437bfd) = some (.back 1000) := by decide +kernel
example : savedLink (variant callerImage 3 0xa9037bfd) = some (.back 0) := by decide +kernel

def headPC (a : Image) :=
  match a.block 22 3 [25,104] (change inputs 1 64) (fun _ => 0) with
  | some (.done _ pc _) => some pc.toNat
  | _ => none
example : headPC image = some (image.pc 104) := by decide +kernel
example : headPC (variant image 24 0x54000a03) = some (image.pc 25) := by decide +kernel

-- A concrete counterexample to dropping disjointness. Only the model
-- runs this case. The saved link at SP-8 is overwritten by the report.
def resumeAt (dest : Word) := do
  let r := change (change saves 30 0x1111222233334444) 3 dest
  let start ← Stack.visit callerImage 0 5 [5] r (fun _ => 0)
  let t := change start.r 19 dest
  let put ← Stack.visit callerImage 34 2 [36] t start.mem
  let last ← Stack.visit callerImage 36 5 [] put.r put.mem
  return last.stop
example : resumeAt 696 = some (.back 0x1111222233334444) := by decide +kernel
example : resumeAt 792 = some (.back 0x200000000) := by decide +kernel

-- The frame may be sparse. A read of either half of a pair counts.
def swapPair : Image := ⟨240,[0x29401444,0x29001045]⟩

def pairIn : Memory := fun a => if a = 200 then 7 else if a = 204 then 9 else 0
def layer (a b v : Word) : LocalStep.Layer := ⟨fun i => i == a || i == b,fun _ => v⟩

def movedPair (s : LocalStep.Layer) :=
  match swapPair.block 0 2 [2] inputs (s.apply pairIn) with
  | some (.done r pc log) => some (pc,r 4,r 5,log.events,log.mem 196,log.mem 200,log.mem 204,log.mem 208)
  | _ => none

example : movedPair (layer 196 208 42) =
    some (248,7,9,[.write 204 7,.write 200 9,.read 204,.read 200],42,9,7,42) := by rfl
example : movedPair (layer 196 204 42) =
    some (248,7,42,[.write 204 7,.write 200 42,.read 204,.read 200],42,42,7,0) := by rfl
example : ¬ LocalStep.Free (layer 196 204 9) ⟨pairIn,[.read 204,.read 200]⟩ := by
  intro h
  have eq := h (.read 204) (by simp)
  contradiction
example : ¬ LocalStep.Free (layer 200 208 7) ⟨pairIn,[.write 200 7]⟩ := by
  intro h
  have eq := h (.write 200 7) (by simp)
  contradiction
example : LocalStep.Free (layer 196 208 42) ⟨pairIn,firstLog image⟩ := by
  rw [show firstLog image = [.write 204 0,.read 204,.read 100] by decide +kernel]
  intro e h
  simp only [List.mem_cons,List.not_mem_nil,or_false] at h
  rcases h with rfl|rfl|rfl <;> rfl
example : ¬ LocalStep.Free (layer 196 204 42) ⟨pairIn,firstLog image⟩ := by
  intro h
  have eq := h (.read 204) (by decide +kernel)
  contradiction
example : ¬ LocalStep.Free (layer 100 208 42) ⟨pairIn,firstLog image⟩ := by
  intro h
  have eq := h (.read 100) (by decide +kernel)
  contradiction
example : ((image.block 0 1 [1] inputs pairIn).isNone) := by decide +kernel
example : ((callerImage.block 13 1 [14] inputs pairIn).isNone) := by decide +kernel

-- The legacy peer observer accepts a byte request as a header.
-- A separate code check must fail for that replacement.
def requested : Code := [(240,0x38e16800)]
example : (execute requested (tracing 244 false) 2 240 {r := inputs} ⟨pairIn,[]⟩).isSome :=
  by decide +kernel
example : LocalStep.noRequest requested = false := by decide +kernel
example : LocalStep.noRequest (loop_peer.set 7 (images.peer.pc 7,0x38e16800)) =
    false := by decide +kernel
example : Peer.start (variant images.peer 0 0x38e16800) inputs pairIn = none := by rfl
example : Peer.step (variant images.peer 1 0x38e16800) inputs pairIn = none := by rfl
example : ¬ LocalStep.Free (layer 204 208 9)
    ⟨pairIn,[.write 204 9,.write 204 0,.read 200]⟩ := by
  intro h
  have eq := h (.write 204 0) (by simp)
  contradiction
example : ¬ LocalStep.Free (layer 220 224 9)
    ⟨pairIn,[.read 200,.read 220]⟩ := by
  intro h
  have eq := h (.read 220) (by simp)
  contradiction

def pairHistory (s : LocalStep.Layer) :=
  execute (swapPair.code 0 2) (Envelope.observe [248]) 3 240
    {r := inputs} ⟨s.apply pairIn,[.read 220]⟩
example : (pairHistory (layer 196 208 42)).map (fun y => (LocalStep.logOf y).events) =
    some [.write 204 7,.write 200 9,.read 204,.read 200,.read 220] := by decide +kernel

-- Distinct public x3, incoming x19 and updater w3. Both halves of
-- the output start nonzero. A second stack cell also contains zero.
def publicRound (a : Image) (pc : Nat) (dest : Word) := do
  -- At the updater's return cut, with SP=784. The caller saved
  -- x19 at SP+72, the link at SP+88 and initialized two zero slots.
  let m : Memory := fun
    | 128 => 77 | 856 => 91 | 872 => 7776 | 1000 => 0x87654321 | 1004 => 0x12345678
    | _ => 0
  let t : Regs := fun
    | 3 => 5 | 6 => 808 | 19 => dest | 30 => BitVec.ofNat 64 (a.pc 32)
    | 31 => 784 | _ => 0
  let x ← Stack.visit image pc 4 [] t m
  let y ← Stack.visit a 32 2 [15,34] x.r x.mem
  let u ← Stack.visit a 34 2 [36] y.r y.mem
  let z ← Stack.visit a 36 5 [] u.r u.mem
  return (y.log,u.log,Slot.load64 z.mem 1000,z.mem 128,z.r 19,z.stop)
example : publicRound callerImage 11 1000 =
    some ([.read 808],[.write 1000 0],0,77,91,.back 7776) := by rfl
example : publicRound callerImage 100 1000 =
    some ([.read 808],[.write 1000 0],0,77,91,.back 7776) := by rfl
example : publicRound callerImage 100 1008 =
    some ([.read 808],[.write 1008 0],0x1234567887654321,77,91,.back 7776) := by rfl
example : publicRound (variant callerImage 33 0xf9400be8) 11 1000 =
    some ([.read 816],[.write 1000 0],0,77,91,.back 7776) := by rfl

-- A real return on a width error. Load and branch must both observe
-- the high half. Address 128 and the result at 1000 start nonzero.
def errorRound (a : Image) := do
  let m : Memory := fun
    | 128 => 77 | 856 => 91 | 872 => 7776 | 1000 => 0x87654321 | 1004 => 0x12345678
    | _ => 0
  let t : Regs := fun
    | 3 => 816 | 19 => 1000 | 30 => BitVec.ofNat 64 (a.pc 14) | 31 => 800 | _ => 0
  let out ← Mapped.writer images.validator 2 4 t m
  let y ← Report.reload a out.r out.stack
  if y.stop ≠ Stack.Stop.atPC (a.pc 34) then none else
    let u ← Stack.visit a 34 2 [36] y.r y.mem
    let z ← Stack.visit a 36 5 [] u.r u.mem
    return (out.writes,y.log,u.log,Slot.load64 z.mem 1000,z.mem 128,z.r 19,z.stop)

example : errorRound callerImage = some ([828,824,820,816],[.read 816],[.write 1000 0x100000000],
    0x100000000,77,91,.back 7776) := by rfl
example : errorRound (variant callerImage 20 0xb94013e8) = none := by rfl
example : errorRound (variant callerImage 21 0x350001a8) = none := by rfl
example : errorRound (variant callerImage 20 0xf9400fe8) = none := by rfl

-- Zeroing the wrong two fields can give the same loaded status.
-- The shifted store overwrites the low half of a caller save at 832.
def fieldRound (a : Image) := do
  let m : Memory := fun i => if i == 832 then 77 else 0
  let out ← Mapped.writer a 17 3 (fun i => if i == 3 then 816 else 0) m
  return (Slot.load64 out.stack 816,out.stack 832,out.writes)
example : fieldRound images.validator = some (0,77,[828,824,820,816]) := by rfl
example : fieldRound (variant images.validator 17 0xa900fc7f) =
    some (0,0,[836,832,828,824]) := by rfl

-- A nonzero procedure status bypasses even an initialized error slot.
example : (Report.reload callerImage (change saves 0 1) (fun _ => 1)).map
    (fun z => (z.stop,z.log)) = some (.atPC (callerImage.pc 15),[]) := by rfl

-- The first cell beyond the whole public frame is live. Shift the
-- same writer out of the frame and check the semantic violation.
def priorCell : Memory := fun i => if i = 880 then 77 else 0
def misplaced : Memory :=
  match Mapped.writer (variant images.validator 17 0xa9047c7f) 17 3
      (fun i => if i == 3 then 816 else 0) priorCell with
  | some out => out.stack
  | none => priorCell

example : ¬ Writes.Outside (Regions.stack (change saves 31 880)).has priorCell misplaced := by
  intro same
  have h := same 880 (by unfold Regions.Range.has; decide +kernel)
  exact (by decide +kernel : (0 : Word) ≠ 77) h

example : branches image 64 5 0 4 = some (image.pc 30) := by decide +kernel
example : image.block 22 3 [25,104] (change inputs 1 3) (fun _ => 0) =
    Groups.jump image 25 (change (change inputs 1 3) 8 3) (fun _ => 0) := by rfl

-- A one-key packet increments the next cell from u32::MAX to zero.
def wrapping := change (testLayout 2 648) 2 1
def beforeWrap : Memory := fun a => if a = 644 then 0xffffffff else 0

example : PacketView.Updated wrapping beforeWrap (fun _ => 0) := by
  intro a _
  by_cases hit : a = 644
  · subst a
    rfl
  have start : PacketView.target wrapping beforeWrap 0 = 644 := by rfl
  change 0 = Scatter.add (beforeWrap a)
    (Scatter.hits (PacketView.target wrapping beforeWrap) a 0 1)
  rw [Scatter.hits,start,ite_eq_right (Ne.symm hit),beforeWrap,ite_eq_right hit]
  rfl

-- Apply the whole theorem. The two keys at indices 129 and 257
-- are invalid. The second never determines the reported index.
def manyKeys : Regs := fun
  | 0 => 128 | 1 => 260 | 2 => 258 | 3 => 1168 | 31 => 1280 | _ => 0

def twoBad : Memory := fun x =>
  if x = 644 then 2 else if x = 1156 then 0xffffffff else 0

example : let g := Mapped.program images
    ∃ t k, Producer.Rejected g.site (Chain.entry g manyKeys) (Chain.stack manyKeys twoBad)
      (fun _ _ => 0) t k ∧ Report.Failure images manyKeys twoBad t (g.failure k) 0x200000081 := by
  have layout : Regions.Layout manyKeys := by
    constructor
    all_goals try unfold Wrapper.Room
    all_goals try unfold Regions.Range.away
    all_goals decide +kernel
  apply (unified _ _ _ layout).rejects (by decide +kernel)
  refine ⟨129,by decide +kernel,?_,by decide +kernel,rfl⟩
  intro j h
  rw [Nat.zero_add]
  have small : (Envelope.addr (manyKeys 0) j).toNat < 644 := by
    change ((128 : Word) + BitVec.ofNat 64 j * 4).toNat < _
    rw [BitVec.toNat_add,BitVec.toNat_mul,BitVec.toNat_ofNat]
    change (128 + (j % 2^64 * 4 % 2^64)) % 2^64 < _
    omega
  have miss : Envelope.addr (manyKeys 0) j ≠ 644 := fun eq =>
    (show ¬ (644 : Word).toNat < 644 by decide) (eq ▸ small)
  have last : Envelope.addr (manyKeys 0) j ≠ 1156 := fun eq =>
    (show ¬ (1156 : Word).toNat < 644 by decide) (eq ▸ small)
  rw [Envelope.data,twoBad,ite_eq_right miss,ite_eq_right last]
  decide +kernel

-- Adjacent packet, destination and stack. The saved D registers
-- and link are nonzero. The only key wraps its bin to zero.
def abutting : Regs := fun
  | 0 => 688 | 1 => 2 | 2 => 1 | 3 => 696 | 31 => 800 | 30 => 7776
  | 40 => 0x1111222233334444 | 41 => 0xaaaabbbbccccdddd | _ => 0
def liveBin : Memory := fun x => if x = 692 then 0xffffffff else 0

theorem adjacent : let g := Mapped.program images
    ∃ t q out, Producer.Accepted g.site (Chain.entry g abutting)
      (Chain.stack abutting liveBin) (fun _ _ => 0) t ∧
      Slot.Delivered g.port (Chain.entry g abutting) t q (Wrapper.base abutting)
        (Chain.stack abutting liveBin) out ∧ Stamp.Installed images abutting liveBin out ∧
        Unified.Done images abutting q liveBin out.stack := by
  have layout : Regions.Layout abutting := by
    constructor
    all_goals try unfold Wrapper.Room
    all_goals try unfold Regions.Range.away
    all_goals decide +kernel
  apply (unified _ _ _ layout).runs (by decide +kernel)
  · intro j h
    change j < 1 at h
    have hj : j = 0 := by omega
    subst j
    decide +kernel
  · exact fun openCase => (by decide +kernel : ¬ 64 ≤ (low (abutting 2)).toNat) openCase.1
#print axioms adjacent

-- Check both bad positions even though only the first determines the error.
example : Envelope.data twoBad 128 129 = 2 ∧ Envelope.data twoBad 128 257 = 0xffffffff :=
  by decide +kernel

-- A request after the loop's first load must also be refused.
example : Peer.step (variant images.peer 4 0x38e16800) (change inputs 10 0) pairIn = none :=
  by rfl

-- The first call still reaches its destination if the initializer
-- duplicates the error field at SP+16 instead of writing SP+8.
def firstWrites (p : Image) :=
  (Chain.invoke (Mapped.program {images with caller := p}) (fun _ => 0)).map Prod.snd
example : firstWrites callerImage = some (Wrapper.writes 0) := by rfl
example : firstWrites (variant callerImage 10 0xf9000bff) =
    some [(16,0),(24,0),(16,0)] := by rfl

-- A duplicate initializer stays inside the frame but skips SP+8.
-- A callback inspecting that cell sees a different incoming memory.
def skip : Mapped.Images := {images with caller := variant callerImage 10 0xf9000bff}
def observes : Journal.Call := fun _ s m =>
  if m 24 == 0 then some (s,[]) else none

def roomy : Regs := fun i => if i == 31 then 96 else 0
example : Wrapper.Room roomy := by unfold Wrapper.Room; decide +kernel
theorem skipped : ¬Stamp.Checked skip := by
  intro claim
  have h := claim roomy (fun _ => 7) observes
  have bad := congrArg Option.isSome h
  exact (by decide : false ≠ true) bad
#print axioms skipped

-- Keep the observations attached to the same caller and updater.
def Receipt (r : Regs) (m : Memory) (post : Stack.End → Stack.End → Regs → Prop) :=
  let g := Mapped.program images
  ∃ v q out t body pc x y u z,
    Producer.Accepted g.site (Chain.entry g r) (Chain.stack r m) (fun _ _ => 0) v ∧
    Slot.Delivered g.port (Chain.entry g r) v q (Wrapper.base r) (Chain.stack r m) out ∧
    Stamp.Installed images r m out ∧ Unified.Start g q out.stack ∧
    Flow.Path g.update g.setup g.tail (Stack.pushed q) (Stack.spill q out.stack) t body pc ∧
    Peer.Compared images.peer q (Stack.spill q out.stack) body ∧
    Stack.visit g.update pc 4 [] t body = some x ∧
    x.stop = .back (BitVec.ofNat 64 (g.caller.pc 32)) ∧ Unified.Restored q x ∧
    Stack.visit g.caller 32 2 [15,34] x.r x.mem = some y ∧ y.stop = .atPC (g.caller.pc 34) ∧
    Stack.visit g.caller 34 2 [36] y.r y.mem = some u ∧ u.stop = .atPC (g.caller.pc 36) ∧
    u.log = [.write (r 3) 0] ∧ Stack.visit g.caller 36 5 [] u.r u.mem = some z ∧
    Report.Final r 0 z ∧ post x z q

theorem observeReturns {r m} {post : Stack.End → Stack.End → Regs → Prop} (execution : let g := Mapped.program images
    ∃ v q out, Producer.Accepted g.site (Chain.entry g r) (Chain.stack r m) (fun _ _ => 0) v ∧
      Slot.Delivered g.port (Chain.entry g r) v q (Wrapper.base r) (Chain.stack r m) out ∧
      Stamp.Installed images r m out ∧ Unified.Done images r q m out.stack)
    (read : ∀ x z q, Unified.Restored q x → Report.Final r 0 z →
        PacketView.Updated r m z.mem → post x z q) :
    Receipt r m post := by
  obtain ⟨v,q,out,hit,sent,stamp,t,body,pc,x,y,start,path,peer,pop,link,saved,
    resume,report,u,z,send,arrive,log,restore,last,_,updated,_⟩ := execution
  exact ⟨v,q,out,t,body,pc,x,y,u,z,hit,sent,stamp,start,path,peer,pop,link,saved,
    resume,report,send,arrive,log,restore,last,read x z q saved last updated⟩
#print axioms observeReturns

example : Receipt abutting liveBin (fun x z q =>
    x.r 41 = q 41 ∧ x.r 40 = q 40 ∧ z.mem 688 = 0 ∧ z.mem 692 = 0 ∧
    Slot.load64 z.mem 696 = 0 ∧ z.stop = .back 7776) := by
  apply observeReturns adjacent
  intro x z q saved last updated
  obtain ⟨back,_,_,_,_,_,_,_,_,zero⟩ := last
  have key := updated 688 (by unfold Regions.Range.has;decide +kernel)
  have bin := updated 692 (by unfold Regions.Range.has;decide +kernel)
  exact ⟨saved.2.2.1,saved.2.2.2.1,key,bin,zero,back⟩

-- A wrong first branch sends an abort through the reload path.
example : (Report.reload (variant callerImage 14 0x350000c0) (change saves 0 1) (fun _ => 1)).map
    (fun z => (z.stop,z.log)) = some (.atPC (callerImage.pc 34),[.read (saves 31+16)]) := by rfl

-- All three spans at and on both sides of the dispatch threshold.
def border (n : Word) : Regs := fun
  | 0 => 128 | 1 => 69 | 2 => n | 3 => 408 | 31 => 800 | _ => 0

def ends (hi : Word) : Memory := fun a => if a = 128 then hi else 0

theorem around (n hi : Word) (len : n = 63 ∨ n = 64 ∨ n = 65)
    (span : hi = 1 ∨ hi = 2 ∨ hi = 3) :
    let r := border n
    let m := ends hi
    let g := Mapped.program images
    ∃ t q out, Producer.Accepted g.site (Chain.entry g r) (Chain.stack r m) (fun _ _ => 0) t ∧
      Slot.Delivered g.port (Chain.entry g r) t q (Wrapper.base r) (Chain.stack r m) out ∧
      Stamp.Installed images r m out ∧
      if 64 ≤ n.toNat then
        let s := Choice.compare (Stack.pushed q)
        let mem := Stack.spill q out.stack
        Unified.Pending g r q m out.stack ∧
        image.block 22 3 [25,104] s mem = Groups.jump image 104 (change s 8 (low (s 1))) mem
      else Unified.Done images r q m out.stack := by
  have layout : Regions.Layout (border n) := by
    constructor
    all_goals try unfold Wrapper.Room
    all_goals try unfold Regions.Range.away
    all_goals rcases len with rfl|rfl|rfl <;> decide +kernel
  have valid : ¬low (border n 1) < low (border n 2) := by
    rcases len with rfl|rfl|rfl <;> decide +kernel
  have bound : hi < low (border n 1-border n 2) := by
    rcases len with rfl|rfl|rfl <;> rcases span with rfl|rfl|rfl <;> decide +kernel
  have high : low hi = hi := by rcases span with rfl|rfl|rfl <;> rfl
  have size : low (border n 2) = n := by rcases len with rfl|rfl|rfl <;> rfl
  have part : Envelope.Part (Envelope.data (ends hi) (border n 0)) 0
      (low (border n 2)).toNat 0 hi := by
    have many : 1 < (low (border n 2)).toNat := by
      rcases len with rfl|rfl|rfl <;> decide +kernel
    refine ⟨?_,⟨1,many,?_⟩,⟨0,Nat.lt_trans (by decide) many,?_⟩⟩
    · intro j _
      simp only [Envelope.data,ends]
      split <;> rcases span with rfl|rfl|rfl <;> decide +kernel
    · rfl
    · exact high.symm
  have ok : Producer.All (border n) (ends hi) :=
    fun i h => Nat.lt_of_le_of_lt (part.between i h).2 bound
  have result := (unified _ (ends hi) (fun _ _ => 0) layout).2.2.2.2.2
  rw [ite_eq_right valid] at result
  rcases result with ⟨_,_,_,bad,_⟩|⟨t,q,out,hit,_,sent,stamp,_,_,rest⟩
  · exact False.elim (Unified.impossible ok bad)
  refine ⟨t,q,out,hit,sent,stamp,?_⟩
  split
  next large =>
    rcases rest with openCase|⟨closed,_⟩
    · exact ⟨openCase,narrowStart _ _ openCase.2.2⟩
    apply False.elim
    apply closed
    refine ⟨by rw [size];exact large,0,hi,part,?_,?_⟩
    all_goals rcases span with rfl|rfl|rfl <;> decide +kernel
  next small =>
    rcases rest with openCase|⟨_,done⟩
    · exact False.elim (small (size ▸ openCase.1.1))
    exact done
#print axioms around

-- Alternating keys hit the endpoint bins. A uniform variant hits
-- only the first. Cells without hits must retain the whole word.
def sparse (hi : Word) : Memory := fun a =>
  if a.toNat < 384 then (if a.toNat % 8 = 0 then 0 else hi)
  else if a = 384 ∨ a = 400 then 0xffffffe0 else 0xabcdef0198765432

theorem endpoints (hi : Word) (choice : hi = 0 ∨ hi = 4) :
    Receipt (border 64) (sparse hi) (fun _ z _ =>
      z.mem 384 = (if hi = 0 then 32 else 0) ∧ z.mem 388 = 0xabcdef0198765432 ∧
      z.mem 392 = 0xabcdef0198765432 ∧ z.mem 396 = 0xabcdef0198765432 ∧
      z.mem 400 = (if hi = 0 then 0xffffffe0 else 0)) := by
  have layout : Regions.Layout (border 64) := by
    constructor
    all_goals try unfold Wrapper.Room
    all_goals try unfold Regions.Range.away
    all_goals decide +kernel
  have part : Envelope.Part (Envelope.data (sparse hi) (border 64 0)) 0 64 0 hi := by
    refine ⟨?_,⟨0,by decide,rfl⟩,⟨1,by decide,?_⟩⟩
    · intro j h
      have before : (Envelope.addr (border 64 0) (0+j)).toNat < 384 := by
        rw [Nat.zero_add]
        change ((128 : Word) + BitVec.ofNat 64 j * 4).toNat < _
        rw [BitVec.toNat_add,BitVec.toNat_mul,BitVec.toNat_ofNat]
        change (128 + (j % 2^64 * 4 % 2^64)) % 2^64 < _
        omega
      rw [Envelope.data,sparse,ite_eq_left before]
      split <;> rcases choice with rfl|rfl <;> decide +kernel
    · rcases choice with rfl|rfl <;> rfl
  have ok : Producer.All (border 64) (sparse hi) :=
    fun i h => Nat.lt_of_le_of_lt (part.between i h).2
      (by rcases choice with rfl|rfl <;> decide +kernel)
  have covered : ¬Chain.Narrow (border 64) (sparse hi) := by
    rintro ⟨_,lo,high,other,lt,small⟩
    obtain ⟨rfl,rfl⟩ := part.unique other
    rcases choice with rfl|rfl
    · exact (by decide : ¬(0 : Word) < 0) lt
    · exact (by decide +kernel : ¬low (4-0) ≤ 3) small
  apply observeReturns ((unified _ _ _ layout).runs (by decide +kernel) ok covered)
  intro x z q _ _ updated
  refine ⟨?_,?_,?_,?_,?_⟩
  all_goals
    rw [updated _ (by unfold Regions.Range.has; decide +kernel)]
    rcases choice with rfl|rfl <;> decide +kernel
#print axioms endpoints
"""


def problem(rec,previous):
    k = rec["laser_validate"][1]
    e = rec["expert"][1]
    arms = (
        ("block",k[81:163],"⟨16,128,[16,17],0xf00ff,[(16,.upper,span 128 128),(17,.lower,span 128 128)]⟩"),
        ("wide",e[61:103],"⟨9,64,[10],0x300ff,[(10,.upper,span 64 4 ||| span 128 64)]⟩"),
        ("single",e[24:50],"⟨9,64,[10],0x1003f,[(10,.upper,span 64 4 ||| span 128 64)]⟩"))
    src = """import Mapped
import Boundary
import Shared
import Unified
import Stamp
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
    return src+batch(rec)+transport(rec)+chain(rec)+assembly(rec)+probes(rec)+body(rec,previous)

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
  | some (.stop pc _ _ _,_) => some (pc,0,0)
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
    pc,ws=info["body"]
    assert pc==info["update"] and len(ws)==242
    assert pc+4*242==info["laser_outlined"][0]
    assert all(0<=int(w,16)<2**32 for w in ws)
    assert ws[87:91]==info["setup"][1] and ws[91:100]==info["tail"][1]
    occupied=[(p,p+4*len(words)) for key in ("packet","packet4")
              for p,words in prior[key].values()]
    for name,n in (("laser_validate",184),("expert",105),("laser_outlined",41),("body",242)):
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
        if live:
            assert previous == capture_prior(root.parent/letter)
        check_prior(previous,build)
        assert hashlib.sha256(json.dumps(previous,sort_keys=True).encode()).hexdigest()==prior[letter]['sha256']
        validate(info,build,previous)
        yield letter,info,previous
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
        shared=["Return","Route","Transport","Journal","Lanes","Vector"]
        local=["Calls","Lap","Frame","Scan","Tail","Envelope","Batch","Remainder",
               "Search","Short","Producer","Saved","Slot","Denial","Scatter","Join",
               "Segment","Rows","Groups","Choice","Flow","Stack","Wrapper","Regions","Chain","Boundary","Mapped",
               "LocalStep","Layers","Carry","Residual","WholePath","Shared",
               "Writes","Stores","PacketView","Stamp","Report","Peer","Unified"]
        for name in shared+local:
            p=HERE.parent if name in shared else HERE
            lean("-R",p,"-o",Path(folder)/(name+".olean"),p/(name+".lean"))
        tmp=Path(folder)/"Checks.lean"
        audit_probe(lean,tmp)
        for root in roots:
            for layout,record,previous in records(root,live):
                src=problem(record,previous)
                assert src.count("\nexample :")==114
                tmp.write_text(src)
                audit(lean(tmp),58)
                print(root.name,layout,record["image"][:12],"58 statements and 114 controls passed",flush=True)


def calls_reach(pc, words, validator, updater):
    for i,expected in ((13,validator),(31,updater)):
        w=words[i]
        if w >> 26 != 0b100101:
            return False
        delta=(w & 0x3ffffff)
        if delta >= 1 << 25:
            delta -= 1 << 26
        if pc+4*(i+delta) != expected:
            return False
    return True


def probe(work):
    exe=work/"probe"
    rust=["rustc","+1.99.1","--edition=2024","-O","-Ccodegen-units=1",
          "-Ctarget-cpu=native","-Cpanic=abort"]
    with TemporaryDirectory() as build:
        args=[]
        for name in ("controls","matched"):
            obj=Path(build)/(name+".o")
            sp.run([*rust,"--crate-type=lib","--emit=obj",HERE/(name+".rs"),"-o",obj],check=True)
            args.append("-Clink-arg="+str(obj))
        sp.run([*rust,*args,"-Clink-arg="+str(work/"outlined.a"),
                HERE/"probe.rs","-o",exe],check=True)
    recorded=json.loads((work/"results/producer.json").read_text())
    nm=sp.check_output(["nm","-n",exe],text=True)
    addr,size,pos=section(sp.check_output(["otool","-l",exe],text=True),"__text")
    raw=exe.read_bytes()
    observed={}
    for name,label,off in (("laser_outlined","laser_outlined",0),("laser_validate","laser_validate",0),("laser_update","body",0),
                           ("laser_update","setup",0x15c),
                           ("laser_update","tail",0x16c)):
        start,=re.findall(r"^([0-9a-f]+) T _"+name+"$",nm,re.M)
        pc=int(start,16)+off
        expected=recorded["A"]["data"][label][1]
        assert expected==recorded["B"]["data"][label][1]
        assert addr<=pc<=addr+size-len(expected)*4
        actual=struct.unpack_from(f"<{len(expected)}I",raw,pos+pc-addr)
        assert list(map(hex,actual))==expected
        observed[label]=(pc,actual)
        print(label,len(actual),"identical words",flush=True)
    pc,words=observed["laser_outlined"]
    left,right=observed["laser_validate"][0],observed["body"][0]
    assert calls_reach(pc,words,left,right)
    forward=[0]*32
    forward[13],forward[31]=0x94000003,0x94000001
    assert calls_reach(0x1000,forward,0x1040,0x1080)
    for i in (13,31):
        altered=list(words)
        altered[i]+=1
        assert not calls_reach(pc,altered,left,right)
        altered[i]=words[i] ^ 0x80000000
        assert not calls_reach(pc,altered,left,right)
    assert not calls_reach(pc,words,left+4,right)
    assert not calls_reach(pc,words,left,right+4)
    print("both direct call targets checked, six mismatches refused",flush=True)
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
