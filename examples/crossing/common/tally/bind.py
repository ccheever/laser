"""Quote caller words from the actual linked benchmark and replay private calls."""
import json
import hashlib
import re
import os
import struct
import subprocess as sp
import sys
from pathlib import Path
from tempfile import TemporaryDirectory
HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent))
from cuts import section, audit, audit_probe

if not __debug__:
    raise RuntimeError("Assertions are required")


def capture(exe):
    raw = exe.read_bytes()
    desc = sp.check_output(["otool","-l",exe],text=True)
    addr,size,pos = section(desc,"__text")
    nm = sp.check_output(["nm","-n",exe],text=True)
    info = dict(image=hashlib.sha256(raw).hexdigest(),text=[addr,size,pos])
    for suffix in ("","4"):
        record = {}
        for sym,n in (("packet",20),("validate",33 if suffix else 9),("add_counts",11)):
            start, = re.findall(r"^([0-9a-f]+) T _"+sym+suffix+"$",nm,re.M)
            pc = int(start,16)
            assert addr<=pc<=addr+size-4*n
            words = struct.unpack_from(f"<{n}I",raw,pc-addr+pos)
            record[sym] = [pc,[hex(w) for w in words]]
        info["packet"+suffix] = record
    symbol, = re.findall(r"^([0-9a-f]+) T _laser_update$",nm,re.M)
    start=int(symbol,16)+0x16c
    assert addr<=start-16<=start<=addr+size-36
    setup=struct.unpack_from("<4I",raw,start-16-addr+pos)
    info["setup"]=[start-16,list(map(hex,setup))]
    info["update"]=int(symbol,16)
    tail=struct.unpack_from("<9I",raw,start-addr+pos)
    info["tail"]=[start,list(map(hex,tail))]
    return info


def updater(tag,record):
    u = record["add_counts"][0]
    counter = [(u+4*i,int(w,16)) for i,w in enumerate(record["add_counts"][1])]
    return f"""
def loop_{tag} : Code := {counter}
theorem init_{tag} (r : Regs) (m : Lap.Memory) :
    execute loop_{tag} (Lap.tracing {u+4} true) 2 {u} {{r := r}} ⟨m,[]⟩ =
      some (.next (Lap.change r 10 0) ⟨m,[]⟩) := by rfl
#print axioms init_{tag}
theorem lap_{tag} (r : Regs) (m : Lap.Memory) :
    execute loop_{tag} (Lap.tracing {u+4} false) 12 {u+4} {{r := r}} ⟨m,[]⟩ =
      some (Lap.law r m) := by
  let addr := r 0 + low (r 10) * 4
  let key := low (m addr)
  let bin := r 2 + low key * 4
  let amount := low (low (m bin) + 1)
  let t := Lap.change (Lap.change (Lap.change (Lap.change r 8 key) 9 (low (m bin))) 9 amount) 10 (low (r 10 + 1))
  have raw : execute loop_{tag} (Lap.tracing {u+4} false) 12 {u+4} {{r := r}} ⟨m,[]⟩ =
    if low (r 10) < low (r 1) then
      some (.next t ⟨Lap.put m bin (low amount),[.write bin (low amount),.read bin,.read addr]⟩)
    else some (.done (Lap.change r 10 (low (r 1))) (r 30) ⟨m,[]⟩) := by rfl
  rw [raw]
  unfold Lap.law
  split <;> simp only [Lap.update,t,amount,bin,key,addr,low_low,Lap.change_twice]
#print axioms lap_{tag}
def step_{tag} : Lap.Step := fun r m =>
    execute loop_{tag} (Lap.tracing {u+4} false) 12 {u+4} {{r := r}} ⟨m,[]⟩
theorem total_{tag} (r : Regs) (m : Lap.Memory) (ok : Lap.Rights r m) :
    ∃ final, Lap.Completed step_{tag} (Lap.change r 10 0) m (low (r 1)).toNat final := by
  have run := Lap.finish (step:=step_{tag}) lap_{tag}
    (Lap.change r 10 0) m (Lap.stable ok 10 0 (by decide))
  change ∃ final, Lap.Completed step_{tag} (Lap.change r 10 0) m
    ((low (r 1)).toNat - 0) final at run
  exact run
#print axioms total_{tag}
"""


def theorem(tag,record):
    base,words = record["packet"]
    v,u = record["validate"][0],record["add_counts"][0]
    code = [(base+4*i,int(w,16)) for i,w in enumerate(words)]
    return updater(tag,record)+f"""
def code_{tag} : Code := {code}
theorem delivery_{tag} (r x y : Regs) (a b : Word) :
    execute code_{tag} (convention {v} {u} a b x y) 20 {base} {{ r := r }} [] =
    law {v} {u} r a := by
  let k := low (r 2)
  let bins := low (r 1 - r 2)
  let first := Event.mk {v} (r 0) (low k) (low bins) (low bins)
  let second := Event.mk {u} (r 0) (low k) (r 0 + low k*4) (low bins)
  have unfolded : execute code_{tag} (convention {v} {u} a b x y) 20 {base} {{ r := r }} [] =
      if low (r 1) < k then some ⟨1,r 30,[]⟩ else
      if low a = low k then some ⟨0,r 30,[first,second]⟩
      else some ⟨low a + 2,r 30,[first]⟩ := by rfl
  rw [unfolded]
  simp only [first,second,bins,k,low_low,law]
#print axioms delivery_{tag}
"""


def k_tail(info):
    base,words=info["tail"]
    pc,setup=info["setup"]
    assert pc+16==base and base==info["update"]+0x16c
    pre=[(pc+4*i,int(w,16)) for i,w in enumerate(setup)]
    code = [(base+4*i,int(w,16)) for i,w in enumerate(words)]
    return f"""
open Lap
def tailCode : Code := {code}
theorem tailStep (r : Regs) (m : Memory) (ok : Rights (project r) m)
    (index : low (r 9) = r 9) (more : r 9 < low (r 1)) :
    execute tailCode (tailPolicy {base}) 10 {base} {{r := r}} ⟨m,[]⟩ =
       some (tailResult {base} r m) := by
  let addr := r 0 + r 9*4
  let key := low (m addr)
  let kk := if low key < low (r 3) then low key else 0
  let bin := r 2 + low kk*4
  let v := low (low (m bin)+1)
  let t := change (change (change (change (change r 10 key) 10 kk) 11 (low (m bin))) 11 v) 9 (r 9+1)
  let log : Log := ⟨put m bin (low v),[.write bin (low v),.read bin,.read addr]⟩
  have raw : execute tailCode (tailPolicy {base}) 10 {base} {{r := r}} ⟨m,[]⟩ =
    if r 9+1 < r 8 then some (.done t {base} log)
    else some (.done t {base+36} log) := by rfl
  have valid := selected ok more
  rw [raw]
  have e : kk = key := by simp only [kk,key,low_low,addr,valid,ite_true]
  unfold tailResult effect
  simp only [t,log,bin,v,e,key,low_low,change_twice,addr,project]
  split <;> simp [change,index]
#print axioms tailStep
def initTail : Step := fun r m =>
    execute {pre} {{tailPolicy {base} with canStop := fun _ => true}} 5 {pc}
      {{r := r}} ⟨m,[]⟩
def tail : Step := fun r m =>
    execute tailCode (tailPolicy {base}) 10 {base} {{r := r}} ⟨m,[]⟩
theorem loadBounds (r : Regs) (m : Memory) : initTail r m = some (Tail.start {base} r m) := by
  have raw : initTail r m =
      if (r 1 &&& 7) == 0 then some (.done r {base+36} ⟨m,[]⟩)
      else some (.done (Tail.seed r) {base} ⟨m,[]⟩) := by rfl
  rw [raw]
  unfold Tail.start
  simp only [beq_iff_eq]
  split <;> rfl
#print axioms loadBounds
theorem residual (r : Regs) (m : Memory) (ok : Rights r m) :
    Tail.Entire {base} initTail tail r m := Tail.whole loadBounds tailStep r m ok
#print axioms residual
"""

def validator(info):
    v,words = info["packet"]["validate"]
    code = [(v+4*i,int(w,16)) for i,w in enumerate(words)]
    return f"""
def validation : Code := {code}
theorem startCheck (r : Regs) (m : Memory) :
    execute validation (tracing {v+4} true) 2 {v} {{r := r}} ⟨m,[]⟩ =
      some (.next (change r 10 0) ⟨m,[]⟩) := by rfl
#print axioms startCheck
def checkStep : Step := fun r m =>
    execute validation (tracing {v+4} false) 9 {v+4} {{r := r}} ⟨m,[]⟩
theorem checkRule (r : Regs) (m : Memory) : checkStep r m = some (Scan.law r m) := by
  let i := low (r 10)
  let key := Scan.key r m i
  let t := change r 9 key
  let log : Log := ⟨m,[.read (r 0 + i*4)]⟩
  have raw : checkStep r m =
    if i < low (r 1) then
      if low key < low (r 2) then some (.next (change t 10 (low (r 10 + 1))) log)
      else some (.done t (r 30) log)
    else some (.done r (r 30) ⟨m,[]⟩) := by rfl
  rw [raw]
  unfold Scan.law
  rw [show low key = key from low_low _]
  dsimp only [i,key,t,log]
  split <;> first | rfl | (split <;> rfl)
#print axioms checkRule
theorem handoff (r : Regs) (m : Memory) (extent : Scan.Extent r) :
    Scan.Handoff checkStep step_packet r m := Scan.bridge checkRule lap_packet r m extent
#print axioms handoff
-- A cross-language use of the validator result, without assuming
-- these two cuts are actually called by the same executable path.
theorem reuse (r : Regs) (m : Memory) (extent : Scan.Extent r) :
    ∃ t, Scan.Walk checkStep m (change r 10 0) t ∧ Scan.First r m (low (t 10)) ∧
      (low (t 10) = low (r 1) → ∀ q after, Scan.SameKeys r m after → Scan.Split r q →
        Tail.Entire {info["tail"][0]} initTail tail q after) := by
  obtain ⟨t,path,_,first,_⟩ := handoff r m extent
  refine ⟨t,path,first,?_⟩
  intro done q after same split
  have all := first.valid
  rw [done] at all
  exact residual q after (Scan.across extent all same split)
#print axioms reuse

-- Instantiate the caller summary with the actual scalar validator result.
-- Private entry preconditions and normal return remain assumptions.
def actual (r : Regs) :=
  let n := low (r 1 - r 2)
  let saved := change (change r 15 (r 30)) 3 n
  change (change (change saved 1 (low (r 2))) 2 (low n)) 30 {info["packet"]["packet"][0]+28}
theorem enter (r : Regs) (cut : ¬ low (r 1) < low (r 2)) :
    execute code_packet (atCall {v} {info["packet"]["packet"][0]+28}) 8
      {info["packet"]["packet"][0]} {{r := r}} none = some (actual r) := by
  have raw : execute code_packet (atCall {v} {info["packet"]["packet"][0]+28}) 8
      {info["packet"]["packet"][0]} {{r := r}} none =
    if low (r 1) < low (r 2) then none else some (actual r) := by rfl
  rw [raw,ite_eq_right cut]
#print axioms enter
def secondState (t : Regs) :=
  change (change t 2 (t 0 + low (t 1)*4)) 30 {info["packet"]["packet"][0]+44}

theorem forward (r t : Regs) (keep : Scan.Saved (actual r) t)
    (ok : low (t 10) = low (actual r 1)) :
    execute code_packet (atCall {info["packet"]["add_counts"][0]} {info["packet"]["packet"][0]+44}) 5
      {info["packet"]["packet"][0]+28} {{r := t}} none = some (secondState t) ∧
    Scan.Split (actual r) (secondState t) := by
  have raw : execute code_packet (atCall {info["packet"]["add_counts"][0]} {info["packet"]["packet"][0]+44}) 5
      {info["packet"]["packet"][0]+28} {{r := t}} none =
    if low (t 10) = low (t 1) then some (secondState t) else none := by rfl
  have p := keep 0 (by decide) (by decide)
  have k := keep 1 (by decide) (by decide)
  have n := keep 3 (by decide) (by decide)
  refine ⟨?_,p,congrArg low k,?_,?_⟩
  · rw [raw,k,ite_eq_left ok]
  · change t 0 + low (t 1)*4 = _
    rw [p,k]
  · change low (t 3) = _
    rw [n]
    change low (low (r 1 - r 2)) = low (low (low (r 1 - r 2)))
    simp only [low_low]
#print axioms forward

theorem secondCall (r : Regs) (m : Memory) (extent : Scan.Extent (actual r)) :
    ∃ t, Scan.Walk checkStep m (change (actual r) 10 0) t ∧ Scan.First (actual r) m (low (t 10)) ∧
      (low (t 10) = low (actual r 1) →
        (execute code_packet (atCall {info["packet"]["add_counts"][0]} {info["packet"]["packet"][0]+44}) 5
          {info["packet"]["packet"][0]+28} {{r := t}} none = some (secondState t)) ∧
        ∃ final, Completed step_packet (change (secondState t) 10 0) m
            (low (secondState t 1)).toNat final) := by
  obtain ⟨t,path,keep,first,next⟩ := handoff (actual r) m extent
  refine ⟨t,path,first,?_⟩
  intro ok
  have pass := forward r t keep ok
  exact ⟨pass.1,next ok _ pass.2⟩
#print axioms secondCall
def receipt (r : Regs) (a : Word) : Receipt :=
  let k := low (r 2)
  let n := low (r 1 - r 2)
  let first := Calls.Event.mk {v} (r 0) k n n
  let second := Calls.Event.mk {info["packet"]["add_counts"][0]} (r 0) k (r 0+k*4) n
  if low a = k then ⟨0,r 30,[first,second]⟩ else ⟨low a+2,r 30,[first]⟩

theorem routed (r : Regs) (m : Memory) (cut : ¬ low (r 1) < low (r 2))
    (extent : Scan.Extent (actual r)) :
    ∃ t, Scan.Walk checkStep m (change (actual r) 10 0) t ∧
     Scan.First (actual r) m (low (t 10)) ∧
     (∀ x y b, execute code_packet
       (convention {v} {info["packet"]["add_counts"][0]} (t 10) b x y)
       20 {info["packet"]["packet"][0]} {{r := r}} [] = some (receipt r (t 10))) ∧
     (low (t 10) = low (r 2) → ∀ q, Scan.Split (actual r) q →
       ∃ final, Completed step_packet (change q 10 0) m (low (q 1)).toNat final) := by
  obtain ⟨t,path,_,first,next⟩ := handoff (actual r) m extent
  refine ⟨t,path,first,?_,?_⟩
  · intro x y b
    rw [delivery_packet]
    unfold Calls.law receipt
    dsimp only
    rw [ite_eq_right cut]
    split <;> rfl
  · intro yes
    apply next
    change low (t 10) = low (low (r 2))
    rw [low_low,yes]
#print axioms routed
def leaving (pc : Nat) (r : Regs) (m : Memory) : Option Outcome :=
   execute code_packet {{ tracing 0 false with exits := [] }} 8 pc {{r := r}} ⟨m,[]⟩

-- The three return paths use an unmodified memory log. On the
-- successful path resume with the actual completed update registers.
theorem shortExit (r : Regs) (m : Memory) (bad : low (r 1) < low (r 2)) :
    leaving {info["packet"]["packet"][0]} r m =
      some (.done (change r 0 1) (r 30) ⟨m,[]⟩) := by
  have raw : leaving {info["packet"]["packet"][0]} r m =
    if low (r 1) < low (r 2) then some (.done (change r 0 1) (r 30) ⟨m,[]⟩)
    else none := by rfl
  rw [raw,ite_eq_left bad]
#print axioms shortExit

theorem badExit (t : Regs) (m : Memory) (bad : low (t 10) ≠ low (t 1)) :
    ∃ s, leaving {info["packet"]["packet"][0]+28} t m =
      some (.done s (t 15) ⟨m,[]⟩) ∧ s 0 = low (t 10)+2 := by
  let endState := change (change (change t 0 (low (t 10))) 0 (low (t 10)+2)) 30 (t 15)
  have raw : leaving {info["packet"]["packet"][0]+28} t m =
    if low (t 10) = low (t 1) then none
    else some (.done endState (t 15) ⟨m,[]⟩) := by rfl
  exact ⟨endState,by rw [raw,ite_eq_right bad],rfl⟩
#print axioms badExit

theorem resumeUpdate (r : Regs) (m : Memory) (extent : Scan.Extent (actual r)) :
    ∃ t, Scan.Walk checkStep m (change (actual r) 10 0) t ∧
      Scan.First (actual r) m (low (t 10)) ∧ t 15 = r 30 ∧ t 30 = actual r 30 ∧
      (low (t 10) = low (actual r 1) →
        ∃ final out, Completed step_packet (change (secondState t) 10 0) m
            (low (secondState t 1)).toNat final ∧
          Returns step_packet (change (secondState t) 10 0) m final out ∧
          out 30 = secondState t 30 ∧
          ∃ s, leaving {info["packet"]["packet"][0]+44} out final =
             some (.done s (r 30) ⟨final,[]⟩) ∧ s 0 = 0) := by
  obtain ⟨t,path,keep,first,next⟩ := handoff (actual r) m extent
  have saved : t 15 = r 30 := keep 15 (by decide) (by decide)
  refine ⟨t,path,first,saved,keep 30 (by decide) (by decide),?_⟩
  intro ok
  obtain ⟨final,trace⟩ := next ok _ (forward r t keep ok).2
  obtain ⟨out,ret,frame⟩ := returns lap_packet trace
  have link : out 15 = t 15 := frame 15 (by decide) (by decide) (by decide)
  have raw : leaving {info["packet"]["packet"][0]+44} out final =
    some (.done (change (change out 0 0) 30 (out 15)) (out 15) ⟨final,[]⟩) := by rfl
  rw [link,saved] at raw
  exact ⟨final,out,trace,ret,frame 30 (by decide) (by decide) (by decide),_,raw,rfl⟩
#print axioms resumeUpdate
"""


def probes(info):
    # All variants stay inside Lean. Never patch an actual image.
    p=info["packet"]
    v,u,t=p["validate"][0],p["add_counts"][0],info["tail"][0]
    answer=f"""
def params : Regs := fun i =>
  match i with | 0 => 100 | 1 => 5 | 2 => 2 | 30 => 264 | _ => 0

def patch (code : Code) (n word : Nat) : Code :=
  code.set n ((code[n]?.map Prod.fst).getD 0,word)
def readResult (x : Option Outcome) : Option Word :=
  match x with | some (.done r _ _) => some (r 10) | _ => none

def small : Regs := change (change params 1 2) 2 3
def validateProbe (code : Code) :=
  readResult (execute code (tracing {v+4} false) 9 {v+4} {{r := small}} ⟨fun _ => 3,[]⟩)
-- An always-successful validator returns the count despite a bad first key.
example : validateProbe validation = some 0 := by decide +kernel
-- The boundary key equals the bin count. B.HI would admit it and
-- proceed to a second iteration. The prefix property would already fail.
example : validateProbe (patch validation 5 0x54000068) = none := by decide +kernel
example : ¬ Scan.Before small (fun _ => 3) 1 := by
  intro h
  exact (by decide : ¬ Scan.key small (fun _ => 3) 0 < low (small 2)) (h 0 (by decide))
example : validateProbe (patch (patch validation 1 0x2a0103ea) 2 0xd65f03c0) =
    some 2 := by decide +kernel

def observe (x : Option Outcome) : Option (List Lap.Event) :=
  match x with
  | some (.next _ l) | some (.done _ _ l) => some l.events
  | _ => none

example : ¬ Scan.Extent (fun i => if i == 0 then 0xfffffffffffffffc else
  if i == 1 then 1 else 0) := by unfold Scan.Extent; decide +kernel

def counterArgs := change (change small 2 108) 3 3
def memory : Memory := fun a => if a == 100 then 1 else 0
def expected : Option (List Lap.Event) := some [.write 112 1,.read 112,.read 100]
def increment (code : Code) :=
  observe (execute code (tracing {u+4} false) 12 {u+4} {{r := counterArgs}} ⟨memory,[]⟩)
example : increment loop_packet = expected := by decide +kernel
example : increment (patch loop_packet 5 0x11000929) ≠ expected := by decide +kernel
example : increment (patch loop_packet 6 0xb8285809) ≠ expected := by decide +kernel

def tailProbe (code : Code) (bound index : Word) : Option Outcome :=
  execute code (tailPolicy {t}) 10 {t}
      {{r := change (change counterArgs 8 bound) 9 index}} ⟨memory,[]⟩
def destination (x : Option Outcome) : Option Word :=
  match x with | some (.done _ d _) => some d | _ => none
example : observe (tailProbe tailCode 2 0) = expected := by decide +kernel
example : observe (tailProbe (patch tailCode 2 0x1a8a33ea) 2 0) ≠ expected := by decide +kernel
-- A local step can make a correct access and still branch incorrectly
-- if the caller supplied the wrong end. Show both failure modes.
example : destination (tailProbe tailCode 1 0) = some {t+36} := by decide +kernel
example : destination (tailProbe tailCode 3 1) = some {t} := by decide +kernel

-- Stale key and wrong slice length cannot support the original premise.
example : ¬ Rights counterArgs (put memory 100 3) := by
  intro h
  have bad := h.valid 0 (by decide)
  exact (by decide +kernel : ¬ low (put memory 100 3 (counterArgs 0 + 0*4)) <
      low (counterArgs 3)) bad
example : ¬ Scan.Split small (change counterArgs 3 1) := by
  intro h
  exact (by decide +kernel : low (change counterArgs 3 1 3) ≠ low (small 2)) h.limit
"""
    for name in ("packet","packet4"):
        p=info[name]
        base,words=p["packet"]
        v,u=p["validate"][0],p["add_counts"][0]
        answer+=f"""
def test_{name} (code : Code) (a : Word) :=
    execute code (convention {v} {u} a 0 params params) 20 {base} {{r := params}} []
example : test_{name} code_{name} 2 = Calls.law {v} {u} params 2 := by decide +kernel
"""
        # Fall through on rejection, change the base, lose LR or miss a call.
        for i,word,a in [(8,0x54000021,1),(9,int(words[9],16)^32,2),
                         (12,int(words[12],16)^32,2),(10,int(words[10],16)+1,2)]:
            answer+=f"""example : test_{name} (patch code_{name} {i} {word}) {a} ≠
    Calls.law {v} {u} params {a} := by decide +kernel
"""
    return answer


def compare(info):
    pc=info["tail"][0]
    addr,words=info["setup"]
    setup=[(addr+i*4,int(w,16)) for i,w in enumerate(words)]
    return f"""
theorem sameRemaining (k o : Regs) (m : Memory)
    (args : Scatter.Arguments k o) (ok : Rights k m) :
    Scatter.Both (Scatter.projectTargets k m) {pc} initTail tail step_packet k o m :=
  Scatter.together loadBounds tailStep lap_packet args ok (fun _ _ => rfl)
#print axioms sameRemaining

theorem sameRemaining4 (k o : Regs) (m : Memory)
    (args : Scatter.Arguments k o) (ok : Rights k m) :
    Scatter.Both (Scatter.projectTargets k m) {pc} initTail tail step_packet4 k o m :=
  Scatter.together loadBounds tailStep lap_packet4 args ok (fun _ _ => rfl)
#print axioms sameRemaining4

theorem reorderedOutput (k o : Regs) (m mid : Memory) (order : Scatter.Targets)
    (args : Scatter.Arguments k o) (ok : Rights k m)
    (same : (Scatter.window order 0 ((low (k 1)).toNat/8*8)).Perm
       (Scatter.window (Scatter.projectTargets k m) 0 ((low (k 1)).toNat/8*8)))
    (part : Scatter.Result order 0 ((low (k 1)).toNat/8*8) m mid) :
    Scatter.Agrees {pc} initTail tail step_packet k o m mid :=
  Scatter.through loadBounds tailStep lap_packet args ok (Scatter.reorder same part)
#print axioms reorderedOutput

theorem sameOutput (k o : Regs) (m mid : Memory)
    (args : Scatter.Arguments k o) (ok : Rights k m)
    (part : Scatter.Result (Scatter.projectTargets k m) 0 ((low (k 1)).toNat/8*8) m mid) :
    Scatter.Agrees {pc} initTail tail step_packet k o m mid :=
  Scatter.through loadBounds tailStep lap_packet args ok part
#print axioms sameOutput

theorem smallOutput (k o : Regs) (m : Memory)
    (args : Scatter.Arguments k o) (ok : Rights k m) (small : (low (k 1)).toNat < 8) :
    Scatter.Agrees {pc} initTail tail step_packet k o m m :=
  Scatter.ungrouped loadBounds tailStep lap_packet args ok small
#print axioms smallOutput

theorem anyO2Trace (r : Regs) (m final : Memory) (n : Nat)
    (path : Completed step_packet r m n final) (ok : Rights r m) :
    Scatter.Result (Scatter.projectTargets r m) (low (r 10)).toNat n m final :=
  Scatter.scalar lap_packet path ok (fun _ _ => rfl)
#print axioms anyO2Trace

theorem anyKTrace (r : Regs) (m final : Memory) (n : Nat)
    (path : Tail.Run {pc} tail r m n final) :
    Scatter.Result (Scatter.projectTargets r m) (r 9).toNat n m final :=
  Scatter.residual tailStep path (fun _ _ => rfl)
#print axioms anyKTrace

-- Observe actual setup branches with nonzero argument high halves.
def setupWords : Code := {setup}
def setupProbe (code : Code) (n : Nat) : Option (Word × Word) :=
  let r : Regs := fun i => match i with
    | 1 => 0xdecafbad00000000 + BitVec.ofNat 64 n
    | 3 => 0xa000000000000003
    | _ => 127
  match execute code {{tailPolicy {pc} with canStop := fun _ => true}} 5 {addr}
      {{r := r}} ⟨memory,[]⟩ with
  | some (.done t dest _) => some (dest,t 9)
  | _ => none
example : [0,1,7,8,9,15,16].map (setupProbe setupWords) =
    [some ({pc+36},127),some ({pc},0),some ({pc},0),some ({pc+36},127),
     some ({pc},8),some ({pc},8),some ({pc+36},127)] := by decide +kernel
example : setupProbe setupWords 12 = some ({pc},8) := by decide +kernel
example : setupProbe (patch setupWords 0 0x7200043f) 12 = some ({pc+36},127) := by decide +kernel
example : setupProbe (patch setupWords 3 0x927e7429) 12 = some ({pc},12) := by decide +kernel

-- Matching answers are insufficient if both loops charge the same
-- wrong amount. The known single-key result distinguishes them.
def twoO := increment (patch loop_packet 5 0x11000929)
def twoK := observe (tailProbe (patch tailCode 4 0x1100096b) 2 0)
example : twoO = twoK ∧ twoO = some [.write 112 2,.read 112,.read 100] ∧
    twoK ≠ expected := by decide +kernel

-- Nine identical keys, starting two below wrap. An omitted prefix
-- can leave the keys untouched while losing eight charges.
def sameBin : Scatter.Targets := fun _ => 136
def prior : Memory := fun a => if a == 136 then 0xfffffffe else 0
def partialCounts := put prior 136 6
example : Scatter.Result sameBin 0 8 prior partialCounts := by
  intro a
  by_cases hit : a = 136
  · subst a
    decide +kernel
  · have none (n i) : Scatter.hits sameBin a i n = 0 := by
      induction n generalizing i with
      | zero => rfl
      | succ n ih => rw [Scatter.hits,ite_eq_right (show sameBin i ≠ a from Ne.symm hit),ih]
    rw [none,partialCounts,Lap.frame _ _ _ _ hit]
    rfl
example : ¬ Scatter.Result sameBin 0 8 prior prior := by
  intro h
  exact (by decide +kernel : prior 136 ≠ Scatter.add (prior 136) (Scatter.hits sameBin 136 0 8)) (h 136)
example : ¬ Scatter.Result sameBin 0 8 prior (put partialCounts 100 1) := by
  intro h
  exact (by decide +kernel : put partialCounts 100 1 100 ≠
    Scatter.add (prior 100) (Scatter.hits sameBin 100 0 8)) (h 100)
example : Scatter.add (prior 136) (Scatter.hits sameBin 136 0 9) = 7 := by decide +kernel

-- Change the last unread key to a different in-range key.
example : ¬ Scatter.Result sameBin 0 8 prior (put partialCounts 132 1) := by
  intro h
  exact (by decide +kernel : put partialCounts 132 1 132 ≠
    Scatter.add (prior 132) (Scatter.hits sameBin 132 0 8)) (h 132)

def mixed : Scatter.Targets := fun i => if i == 1 then 140 else 136
def swapped : Scatter.Targets := fun i => if i == 0 then 140 else 136
example : (Scatter.window swapped 0 8).Perm (Scatter.window mixed 0 8) :=
  List.Perm.swap 136 140 [136,136,136,136,136,136]
example : Scatter.hits mixed 136 0 9 = 8 ∧ Scatter.hits mixed 140 0 9 = 1 ∧
    Scatter.hits mixed 144 0 9 = 0 := by decide +kernel
example : Scatter.hits mixed 136 7 2 = 2 ∧ Scatter.hits mixed 136 8 1 = 1 ∧
    Scatter.hits mixed 136 9 0 = 0 := by decide +kernel
"""


def problem(info):
    return ("import Join\nopen Route Calls\nset_option maxRecDepth 16000\n"
            "set_option maxHeartbeats 4000000\n"+
            "".join(theorem(key,info[key]) for key in ("packet","packet4"))+k_tail(info)+validator(info)+probes(info)+compare(info))


def validate(info,build):
    assert info["image"]==build["sha256"]
    addr,size,pos=info["text"]
    assert 0<=pos<=pos+size<=build["bytes"] and addr%4==0
    ranges=[]
    def accept(fragment,count):
        pc,words=fragment
        end=pc+4*count
        assert addr<=pc<end<=addr+size and pc%4==0
        assert len(words)==count and all(0<=int(w,16)<2**32 for w in words)
        assert all(end<=start or pc>=stop for start,stop in ranges)
        ranges.append((pc,end))
    for name in ("packet","packet4"):
        record=info[name]
        assert int(build["entry"][name],16)==record["packet"][0]
        accept(record["packet"],20)
        accept(record["validate"],9 if name=="packet" else 33)
        accept(record["add_counts"],11)
    accept(info["setup"],4)
    accept(info["tail"],9)
    assert addr<=info["update"]==info["setup"][0]-0x15c
    assert info["update"]+0x16c==info["tail"][0]


def check(info):
    source=problem(info)
    with TemporaryDirectory() as folder:
        env=dict(os.environ,LEAN_PATH=folder)
        def lean(*args):
            return sp.check_output(["lean","-DwarningAsError=true","-j2",*args],
                                   env=env,cwd=HERE,stderr=sp.STDOUT,text=True)
        try:
            for name in ("Return","Route","Calls","Lap","Frame","Scan","Tail","Scatter","Join"):
                p=HERE.parent if name in ("Return","Route") else HERE
                lean("-R",p,"-o",Path(folder)/(name+".olean"),p/(name+".lean"))
            tmp=Path(folder)/"Linked.lean"
            audit_probe(lean,tmp)
            tmp.write_text(source)
            audit(lean(tmp),29)
        except sp.CalledProcessError as e:
            print(e.output[:1300])
            raise


if __name__=="__main__":
    assert len(sys.argv)<=2
    live=len(sys.argv)==2 and sys.argv[1]!="--sensitivity"
    folder=Path(sys.argv[1]).resolve() if live else HERE
    results=folder/("sensitivity" if not live and len(sys.argv)==2 else "results")
    builds=json.loads((results/"build.json").read_text())
    file=results/"calls.json"
    records={} if live else json.loads(file.read_text())
    for p in "AB":
        if live:
            info=capture(folder/p)
            digest=hashlib.sha256(json.dumps(info,sort_keys=True).encode()).hexdigest()
            records[p]=dict(data=info,sha256=digest)
        entry=records[p]
        info=entry["data"]
        validate(info,builds[p])
        assert hashlib.sha256(json.dumps(info,sort_keys=True).encode()).hexdigest()==entry["sha256"]
        check(info)
        print(p,"29 linked statements and refusal controls passed")
    if live:
        file.write_text(json.dumps(records,indent=2,sort_keys=True)+"\n")
