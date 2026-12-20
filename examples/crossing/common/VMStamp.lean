-- @ref LLP 0049.017.014#replaying-effects
import Journal

namespace VMStamp
open Route Journal

inductive Site where
  | first
  | second
  deriving DecidableEq

def Site.cursor : Site → Nat | .first => 23 | .second => 22
def Site.distance : Site → Nat | .first => 112 | .second => 116
def Site.atPC : Site → Nat | .first => 0x100121e78 | .second => 0x100122868
def Site.fail : Site → Nat | .first => 0x100124678 | .second => 0x100124b08
def Site.taken : Site → Nat | .first => 0x100122480 | .second => 0x1001224a0
def Site.pass : Site → Nat | .first => 0x100121ea4 | .second => 0x1001228f0

def job (i : Site) (code : Code) : Job :=
  ⟨code,[i.fail,i.taken,i.pass],20,i.atPC-24⟩

def slot (i : Site) (r : Regs) := r 29 - BitVec.ofNat 64 i.distance
def unscaled (i : Site) (r : Regs) := r 29 + BitVec.ofNat 64 (2^64 - i.distance)
def saved (i : Site) (r : Regs) : Word :=
  match i with
  | .first => r 31+80
  | .second => unscaled .first r

def entry (i : Site) (r : Regs) :=
  let t := (({r := r} : State).set 24 (r 0)).set 25 (r 1)
  let u := (t.set 0 (r 26 + r i.cursor)).set 1 (r 20 - r i.cursor)
  (u.set 2 (slot i r)).set 30 (BitVec.ofNat 64 (i.atPC+4))

-- Quantify over scratch registers, high bits and both status outcomes.
-- At the boundary the callee supplies a final low word at the initialized
-- output even on failure. The initialized zero covers an unchanged cell.
def back (s : State) (other : Regs) (status : Word) : State :=
  {r := fun i => if i == 0 then status else
    if (18 ≤ i && i ≤ 29) || i == 31 || (40 ≤ i && i ≤ 47) then s.r i else other i}

def provider (pc : Nat) (other : Regs) (status value : Word) : Call :=
  fun dest s _ => if dest == (pc : Int) then
    some (back s other status,[⟨s.r 2,value,false⟩]) else none

def pending (i : Site) (pc : Nat) (r : Regs) (status value : Word) : History :=
  [.write ⟨saved i r,low status,false⟩,
   .call pc (entry i r) [⟨slot i r,value,false⟩],.write ⟨unscaled i r,0,false⟩]

def count (w : Word) := w &&& 0x7fffffff

def arrived (i : Site) (r : Regs) (t : State) (w : Word) (l : History) : Answer History :=
  let a := t.set 8 w
  let log := Event.read (slot i r) w false :: l
  match i with
  | .first =>
    let b := ((a.set 21 (count w)).set 11 (low w >>> 31))
    let next := count w + r 23
    let c := ((b.set 1 (r 1)).set 0 (r 0)).set 24 next
    ⟨{c with wordFlags := false, zero := none, flags := some (next,r 20)},.exit (if next < r 20 then i.taken else i.pass),log⟩
  | .second =>
    let b := (a.set 1 (r 1)).set 0 (r 0)
    let c := ((b.set 37 0x2020202020202020).set 38 0x2222222222222222).set 39 0x5c5c5c5c5c5c5c5c
    if w.toNat.testBit 31 then ⟨c.set 2 (count w),.exit i.pass,log⟩
    else ⟨c,.exit i.taken,log⟩

def response (i : Site) (pc : Nat) (r other : Regs) (status value w : Word) :=
  let l := pending i pc r status value
  let t := back (entry i r) other status
  if low status = 0 then arrived i r t w l else ⟨t,.exit i.fail,l⟩

-- The raw reload still depends on the initial registers and the
-- intervening status store. Require proof of separation below.
-- The complete implementation can now be installed as a callback.
-- Only its reply at the actual initialized input enters this proof.
def initialized (i : Site) (r : Regs) : History := [.write ⟨unscaled i r,0,false⟩]

def Reply (i : Site) (pc : Nat) (r other : Regs) (m : Memory) (status value : Word) (c : Call) :=
  c pc (entry i r) (replay m (initialized i r)) =
    some (back (entry i r) other status,[⟨slot i r,value,false⟩])

def Checked (i : Site) (pc : Nat) (code : Code) :=
  ∀ r other m status value c, Reply i pc r other m status value c →
    trace (job i code) c {r := r} m =
      some (response i pc r other status value (low (replay m (pending i pc r status value) (slot i r))))

def part (i : Site) (code : Code) (c : Call) (m : Memory) (n : Nat) (pc : Int) :=
  execute code (record m c (job i code).stops) n pc

def Prefix (i : Site) (pc : Nat) (code : Code) :=
  ∀ r m c n,
    let p := part i code c m
    p (n+7) (i.atPC-24) {r := r} [] =
      (do
        let (t,ws) ← c pc (entry i r) (replay m (initialized i r))
        return (t,Event.call pc (entry i r) ws :: initialized i r)).bind
          fun reply => p n (i.atPC+4) reply.1 reply.2

def Spill (i : Site) (pc : Nat) (code : Code) :=
  ∀ r other m status value c n,
    let p := part i code c m
    let l := Event.call pc (entry i r) [⟨slot i r,value,false⟩] :: initialized i r
    p (n+1) (i.atPC+4) (back (entry i r) other status) l =
      p n (i.atPC+8) (back (entry i r) other status) (pending i pc r status value)

def CheckedLoad (i : Site) (code : Code) :=
  ∀ t l c m,
    let p := part i code c m
    p 12 (i.atPC+8) t l =
      if (low (t.r 0) == 0) != true then some ⟨t,.exit i.fail,l⟩ else
      let src := unscaled i t.r
      let u := low (replay m l src)
      p 10 (i.atPC+16) (t.set 8 (low u)) (.read src u false :: l)

def Consumer (i : Site) (code : Code) :=
  ∀ a log c m,
    part i code c m 10 (i.atPC+16) a log =
    let w := a.r 8
    match i with
    | .first =>
      let b := ((a.set 21 (count w)).set 11 (low w >>> 31))
      let next := count w + a.r 23
      let x := ((b.set 1 (a.r 25)).set 0 (a.r 24)).set 24 next
      let d := {x with wordFlags := false, zero := none, flags := some (next,a.r 20)}
      if next < a.r 20 then some ⟨d,.exit i.taken,log⟩ else some ⟨d,.exit i.pass,log⟩
    | .second =>
      let b := (a.set 1 (a.r 25)).set 0 (a.r 24)
      let x := ((b.set 37 0x2020202020202020).set 38 0x2222222222222222).set 39 0x5c5c5c5c5c5c5c5c
      if w.toNat.testBit 31 == false then some ⟨x,.exit i.taken,log⟩
      else some ⟨x.set 2 (count w),.exit i.pass,log⟩

theorem offset (i : Site) (r : Regs) : unscaled i r = slot i r := by
  unfold slot unscaled
  rw [BitVec.sub_eq_add_neg]
  cases i <;> rfl

theorem narrow (v : Word) : low (low v) = low v := by simp [low]

theorem early {i pc code} (start : Prefix i pc code) (store : Spill i pc code)
    {r other m status value c} (reply : Reply i pc r other m status value c) (n : Nat) :
    part i code c m (n+1+7) (i.atPC-24) {r := r} [] =
      part i code c m n (i.atPC+8) (back (entry i r) other status) (pending i pc r status value) := by
  have first := start r m c (n+1)
  dsimp only at first
  unfold Reply at reply
  rw [first,reply]
  simp only [bind,Option.bind,pure]
  exact store r other m status value c n

theorem quoted {i pc code} (start : Prefix i pc code) (store : Spill i pc code)
    (guarded : CheckedLoad i code) (consumer : Consumer i code) : Checked i pc code := by
  intro r other m status value c reply
  change part i code c m (12+1+7) (i.atPC-24) {r := r} [] = _
  rw [early start store reply 12]
  have step := guarded (back (entry i r) other status) (pending i pc r status value) c m
  dsimp only at step
  rw [step]
  have input : unscaled i (back (entry i r) other status).r = slot i r := offset i r
  have tag : (back (entry i r) other status).r 0 = status := rfl
  rw [input,tag]
  unfold Consumer at consumer
  simp only [consumer,narrow,response,bne_iff_ne,ne_eq,beq_iff_eq]
  by_cases good : low status = 0
  · simp only [good,not_true,ite_false,ite_true]
    generalize low (replay m (pending i pc r status value) (slot i r)) = w
    let a := (back (entry i r) other status).set 8 w
    have read : a.r 8 = w := rfl
    have cur : a.r 23 = r 23 := rfl
    have len : a.r 20 = r 20 := rfl
    cases i
    · dsimp only [arrived]
      rw [read,cur,len]
      by_cases eq : count w + r 23 < r 20
      · rw [ite_eq_left eq,ite_eq_left eq];rfl
      · rw [ite_eq_right eq,ite_eq_right eq];rfl
    · dsimp only [arrived]
      rw [read]
      cases h : w.toNat.testBit 31 <;> rfl
  · simp only [good,not_false_eq_true,ite_true,ite_false]

-- Distances in bytes from the live SP. These facts are conditional
-- on the frame convention at the call site, not just the prologue.
def Frame (r : Regs) :=
  r 29 = r 31+752 ∧ (r 31).toNat+752 < 2^64 ∧ (r 31).toNat % 16 = 0

def resultOffset : Site → Nat | .first => 640 | .second => 636
def statusOffset : Site → Nat | .first => 80 | .second => 640

theorem places {r : Regs} (h : Frame r) (i : Site) :
    (slot i r).toNat = (r 31).toNat + resultOffset i ∧
    (saved i r).toNat = (r 31).toNat + statusOffset i ∧ slot i r ≠ saved i r := by
  obtain ⟨fp,room,_⟩ := h
  have first : slot .first r = r 31+640 := by
    rw [slot,fp,BitVec.sub_eq_add_neg,BitVec.add_assoc]
    rfl
  have second : slot .second r = r 31+636 := by
    rw [slot,fp,BitVec.sub_eq_add_neg,BitVec.add_assoc]
    rfl
  have eq (n : Nat) (small : n ≤ 640) :
      (r 31 + BitVec.ofNat 64 n).toNat = (r 31).toNat + n := by
    rw [BitVec.toNat_add,BitVec.toNat_ofNat]
    omega
  have a : (r 31+640).toNat = (r 31).toNat+640 := eq 640 (by decide)
  have b : (r 31+636).toNat = (r 31).toNat+636 := eq 636 (by decide)
  have d : (r 31+80).toNat = (r 31).toNat+80 := eq 80 (by decide)
  cases i
  · rw [first,saved,a,d]
    exact ⟨rfl,rfl,fun bad => by rw [bad] at a;omega⟩
  · rw [second,saved,offset,first,b,a]
    exact ⟨rfl,rfl,fun bad => by rw [bad] at b;omega⟩

theorem fields {r : Regs} (h : Frame r) (i : Site) (pc : Nat) (status value : Word)
    (m : Memory) :
    let after := replay m (pending i pc r status value)
    after (slot i r) = low value ∧ after (saved i r) = low status := by
  have sep := (places h i).2.2
  simp [replay,pending,Event.apply,Write.apply,put,sep,narrow]

def stack (r : Regs) : Region := ⟨(r 31).toNat,752⟩

theorem access {r : Regs} (h : Frame r) (i : Site) (pc : Nat) (other : Regs) (status value : Word) :
    Within (stack r) (response i pc r other status value (low value)).data ∧
    ((slot i r).toNat + 4 ≤ (saved i r).toNat ∨ (saved i r).toNat + 4 ≤ (slot i r).toNat) := by
  obtain ⟨a,b,diff⟩ := places h i
  obtain ⟨_,inside,aligned⟩ := h
  have pair : (stack r).fits (slot i r) false ∧ (stack r).fits (saved i r) false := by
    simp only [stack,Region.fits,a,b,Bool.false_eq_true,ite_false]
    cases i <;> simp only [resultOffset,statusOffset] <;> omega
  have before : Within (stack r) (pending i pc r status value) := by
    simp [Within,pending,Event.within,offset,pair.1,pair.2]
  refine ⟨?_,Region.apartCells pair.1 pair.2 diff⟩
  have next : Within (stack r) (.read (slot i r) (low value) false :: pending i pc r status value) := by
    intro e mem
    rcases List.mem_cons.mp mem with rfl|tail
    · exact pair.1
    exact before e tail
  unfold response
  split
  · cases i <;> dsimp only [arrived]
    · exact next
    · split <;> exact next
  · exact before

def Delivered (i : Site) (pc : Nat) (code : Code) (r other : Regs) (m : Memory)
    (status value : Word) (call : Call) :=
  let y := response i pc r other status value (low value)
  let post := replay m (pending i pc r status value)
  Result (job i code) call {r := r} m y ∧
  Within (stack r) y.data ∧
  ((slot i r).toNat + 4 ≤ (saved i r).toNat ∨ (saved i r).toNat + 4 ≤ (slot i r).toNat) ∧
  run (job i code) call {r := r} m = some ⟨y.state,y.stop,post⟩ ∧
  (entry i r).r 0 = r 26 + r i.cursor ∧ (entry i r).r 1 = r 20 - r i.cursor ∧
  (entry i r).r 2 = slot i r ∧ (entry i r).r 30 = BitVec.ofNat 64 (i.atPC+4) ∧
  (slot i r).toNat = (r 31).toNat + resultOffset i ∧
  (saved i r).toNat = (r 31).toNat + statusOffset i ∧
  post (slot i r) = low value ∧ post (saved i r) = low status ∧
  ∀ a, a ≠ slot i r → a ≠ saved i r → post a = m a

theorem effect (i : Site) (r : Regs) (t : State) (w : Word) (l : History) (m : Memory) :
    replay m (arrived i r t w l).data = replay m l := by
  cases i <;> dsimp only [arrived]
  · rfl
  · split <;> rfl

theorem data (i : Site) (pc : Nat) (r other : Regs) (status value : Word) (m : Memory) :
    replay m (response i pc r other status value (low value)).data =
      replay m (pending i pc r status value) := by
  unfold response
  split
  · exact effect _ _ _ _ _ _
  · rfl

theorem replace {m : Memory} {y : Answer History} {post} (same : replay m y.data = post) :
    some (y.map (replay m)) = some (Answer.mk y.state y.stop post) :=
  congrArg (fun n => some (Answer.mk y.state y.stop n)) same

theorem delivery {i pc code} (proof : Checked i pc code) (r other : Regs) (m : Memory)
    (status value : Word) (h : Frame r) (c : Call) (ok : Reply i pc r other m status value c) :
    Delivered i pc code r other m status value c := by
  have first := proof r other m status value c ok
  obtain ⟨word,tag⟩ := fields h i pc status value m
  rw [word,narrow] at first
  have actual := result first
  obtain ⟨a,b,_⟩ := places h i
  obtain ⟨grant,separate⟩ := access h i pc other status value
  refine ⟨actual,grant,separate,?_,rfl,rfl,rfl,rfl,a,b,word,tag,?_⟩
  · exact actual.2.1.trans (replace (data i pc r other status value m))
  intro loc miss apart
  apply frame
  simp [pending,Event.cells,Write.cells,offset,miss,apart]

-- Range arithmetic is separate from access permissions and scanner
-- correctness. The slice length guard is the one used by bridge.rs.
def Slice (i : Site) (r : Regs) :=
  (r i.cursor).toNat ≤ (r 20).toNat ∧ (r 26).toNat + (r 20).toNat < 2^64 ∧
  (r 20).toNat - (r i.cursor).toNat < 2^31

def FitsCount (i : Site) (r : Regs) (value : Word) :=
  (count (low value)).toNat ≤ (r 20).toNat - (r i.cursor).toNat

theorem Delivered.extent {i pc code r other m status value c}
    (h : Delivered i pc code r other m status value c) (valid : Slice i r) :
    ((entry i r).r 0).toNat = (r 26).toNat + (r i.cursor).toNat ∧
    ((entry i r).r 1).toNat = (r 20).toNat - (r i.cursor).toNat ∧
    ((entry i r).r 1).toNat < 2^31 := by
  obtain ⟨_,_,_,_,ptr,len,_⟩ := h
  obtain ⟨a,b,c⟩ := valid
  rw [ptr,len,BitVec.toNat_sub_of_le (by rw [BitVec.le_def];exact a),
    BitVec.toNat_add,Nat.mod_eq_of_lt (by omega)]
  exact ⟨rfl,rfl,c⟩

theorem Delivered.advance {pc code r other m status value c}
    (h : Delivered .first pc code r other m status value c)
    (valid : Slice .first r) (ok : low status = 0) (fits : FitsCount .first r value) :
    ∃ y, run (job .first code) c {r := r} m = some y ∧
      (y.state.r 24).toNat = (r 23).toNat + (count (low value)).toNat ∧
      (y.state.r 24).toNat ≤ (r 20).toNat ∧
      y.stop = .exit (if (y.state.r 24).toNat < (r 20).toNat then Site.first.taken else Site.first.pass) := by
  obtain ⟨_,_,_,execution,_⟩ := h
  refine ⟨_,execution,?_⟩
  rw [response,ite_eq_left ok]
  let k := count (low value)
  change (k+r 23).toNat = (r 23).toNat + k.toNat ∧
    (k+r 23).toNat ≤ (r 20).toNat ∧
    Stop.exit (if k+r 23 < r 20 then Site.first.taken else Site.first.pass) =
      .exit (if (k+r 23).toNat < (r 20).toNat then Site.first.taken else Site.first.pass)
  have a : (r 23).toNat ≤ (r 20).toNat := valid.1
  have b : k.toNat ≤ (r 20).toNat - (r 23).toNat := fits
  have c := (r 20).isLt
  simp only [BitVec.lt_def,BitVec.toNat_add,Nat.mod_eq_of_lt (show k.toNat + (r 23).toNat < 2^64 by omega)]
  exact ⟨Nat.add_comm ..,by omega,trivial⟩

-- The second site has no cursor add before its cut. The flag selects
-- whether x2 is the returned scratch register or the masked count.
theorem Delivered.flag {pc code r other m status value c}
    (h : Delivered .second pc code r other m status value c) (ok : low status = 0) :
    ∃ y, run (job .second code) c {r := r} m = some y ∧
      (y.stop,y.state.r 2) = if (low value).toNat.testBit 31 then
        (.exit Site.second.pass,count (low value)) else (.exit Site.second.taken,other 2) := by
  refine ⟨_,h.2.2.2.1,?_⟩
  rw [response,ite_eq_left ok,arrived]
  split <;> rfl

end VMStamp
