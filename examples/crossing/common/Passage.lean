-- @ref LLP 0049.017.014#chunk-contracts
import RunWide
import Pause

namespace Passage
open Return Route ByteLeaf Wide Stream ScanLaw

-- Entry at the four setup instructions before BL. Only the observe
-- operation can terminate the client. A call must return to its link.
structure Site where
  start : Nat
  cursor : Nat
  len : Nat
  ptr : Nat
  full : Nat
  index : Nat
  byte : Nat
  ascii : Nat
  high : Nat
  bounds : Nat
  code : Code

def setup (c : Site) (s : State) :=
  let n := s.r 21 - s.r c.cursor
  let a := s.r 27 + s.r c.cursor
  (((s.set c.len n).set c.ptr a).set 0 a).set 1 n

abbrev Answer := Option (Word × Nat × Log)
abbrev Hook := Int → Word → State → Option Log → Option (State × Option Log)

abbrev Client := Journal.Memory → Hook → Nat → Nat → State → Option Log → Answer

variable {runner : Client}

-- The old observation decoder stops at the first requested byte.
-- This policy executes LDRSB Wd,[Xn,Xm] and follows the sign test.
def fetch (pc w : Nat) : Option Op := do
  match ← extended pc w with
  | .byte .. => guard (dst w != 31); return .plugin w
  | .branchBit r bit nz target => return .branchBit r bit nz target
  | _ => Route.decode pc w

def load (m : Journal.Memory) (s : State) (l : Option Log) (d : Nat) (ptr n a : Word) :=
  if within ptr n.toNat a 1 then
    l.map fun es =>
      let v := ByteView.read m a
      (s.set d (signedByte (idx v.toNat)),some (Event.read a v::es))
  else none

def policy (c : Site) (m : Journal.Memory) (call : Hook) : Policy (Option Log) (Word × Nat × Log) where
  fetch := fetch
  call := call
  step w s l := load m s l (dst w) (s.r c.ptr) (s.r c.len) (s.r (base w) + s.r (src w))
  exits := [c.full,c.bounds,c.ascii,c.high]
  obs s l action := match action with
    | .exit pc => l.map (fun es => (s.r (if pc == c.full then 0 else c.index),pc,es))
    | _ => none

def run (c : Site) (m : Journal.Memory) (call : Hook) (i n : Nat) (s : State) (l : Option Log) : Answer :=
  execute c.code (policy c m call) n i s l

def deliver (p : Text) (m : Journal.Memory) (q : Nat → Q) : Hook :=
  fun dest link s before =>
    if dest == (p.pc : Int) && before.isNone then
      (RunWide.invoke p m (s.set 30 link) q).bind fun y =>
        if y.pc == link.toNat then some (y.s,some y.b.log) else none
    else none

def sign (v : UInt8) := (signedByte (idx v.toNat)).toNat.testBit 31 == true

theorem signBit : ∀ v, sign v = !(decide (v < 128)) := by decide +kernel

def checked (c : Site) (s : State) :=
  {s.set c.index (s.r 0) with flags := some (s.r 0,s.r c.len), wordFlags := false, zero := none}

def prediction (runner : Client) (c : Site) (m : Journal.Memory) (call : Hook)
    (s : State) (x n a : Word) (l : Log) : Answer :=
  if x = n then some (x,c.full,l) else
    if x < n then
      (load m (checked c s) (some l) c.byte a n (a+x)).bind
        (fun out => runner m call (c.ascii-12) 4 out.1 out.2)
    else some (x,c.bounds,l)

-- The temporary boundary is after CMP and before the first consumer of
-- its flags. A successful handoff must retain both the frame and the log.
def compared (c : Site) (s : State) : State :=
  {s with flags := some (s.r 0,s.r c.len), wordFlags := false, zero := none}

def point (c : Site) (s : State) (l : Option Log) : Pause.Point (Option Log) :=
  ⟨c.start+24,compared c s,l⟩

structure Cut (c : Site) (p : Text) : Prop where
  arrive : ∀ m call s, execute c.code (Pause.before (policy c m call) [c.start+24]) 7 c.start s none =
    (call p.pc (idx (c.start+20)) (setup c s) none).bind (fun out => some (point c out.1 out.2))
  resume : ∀ m call s l n, run c m call (c.start+24) (n+8) (compared c s) (some l) =
    prediction (run c) c m call s (s.r 0) (s.r c.len) (s.r c.ptr) l

def Through (c : Site) (p : Text) (runClient : Client) :=
  ∀ m (call : Hook) s t l, call (p.pc : Int) (idx (c.start+20)) (setup c s) none = some (t,some l) →
    ∀ spare, runClient m call c.start (spare+14) s none =
      prediction runClient c m call t (t.r 0) (t.r c.len) (t.r c.ptr) l

theorem across {c p} (check : Cut c p) : Through c p (run c) := by
  intro m call s t l received
  let x : Pause.Point (Option Log) := ⟨c.start,s,none⟩
  have hit : x.run c.code (Pause.before (policy c m call) [c.start+24]) 7 =
      some (point c t (some l)) := by
    unfold Pause.Point.run
    dsimp only [x]
    rw [check.arrive,received];rfl
  exact Pause.link (fuel:=6) (rest:=8)
    (post:=fun out => out = prediction (run c) c m call t (t.r 0) (t.r c.len) (t.r c.ptr) l)
    hit (check.resume m call t l)

structure Linked (c : Site) (p : Text) (runner : Client) : Prop where
  through : Through c p runner
  -- Retain the caller equation even for hooks which decline or return
  -- no trace. No inference from failure to reach a pause is valid.
  start : ∀ m call s n, runner m call c.start (n+14) s none =
    (call p.pc (idx (c.start+20)) (setup c s) none).bind
      (fun out => runner m call (c.start+20) (n+9) out.1 out.2)
  finish : ∀ m call s l, runner m call (c.ascii-12) 4 s (some l) =
    if (s.r c.byte).toNat.testBit 31 == true then some (s.r c.index,c.high,l)
    else some (s.r c.index,c.ascii,l)
  scratch : c.index ≠ c.byte
  distinct : c.ascii ≠ c.high
  -- Keep the platform and frame-pointer registers out of these locals.
  layout : 19 ≤ c.len ∧ c.len ≤ 28 ∧ 19 ≤ c.ptr ∧ c.ptr ≤ 28 ∧ c.len ≠ c.ptr

-- The generic call rule does not need to know which saved register
-- holds which local. Only the fetched caller equations fix the choice.
theorem preserved {s b t l i} (same : saved s b = saved t l) (lo : 19 ≤ i) (hi : i ≤ 28) :
    s.r i = t.r i := by
  have g : (List.range' 18 14).map s.r = (List.range' 18 14).map t.r :=
    congrArg Prod.fst same
  apply List.map_inj_left.mp g i
  rw [List.mem_range']
  exact ⟨i-18,by omega,by omega⟩

theorem savedArgs {s b t l c p} (linked : Linked c p runner) (same : saved s b = saved t l) :
    s.r c.len = t.r c.len ∧ s.r c.ptr = t.r c.ptr := by
  obtain ⟨u,v,w,x,_⟩ := linked.layout
  exact ⟨preserved same u v,preserved same w x⟩

def entry (c : Site) (s : State) := (setup c s).set 30 (idx (c.start+20))

theorem args {c p} (h : Linked c p runner) (s : State) :
    let t := entry c s
    t.r c.len = s.r 21-s.r c.cursor ∧ t.r c.ptr = s.r 27+s.r c.cursor := by
  obtain ⟨u,v,w,x,distinct⟩ := h.layout
  simp [entry,setup,State.set,distinct,show c.len ≠ 30 by omega,show c.ptr ≠ 30 by omega,
    show c.len ≠ 0 by omega,show c.len ≠ 1 by omega,show c.ptr ≠ 0 by omega,show c.ptr ≠ 1 by omega]

theorem action {p m q s c y}
    (body : RunWide.invoke p m (entry c s) q = some y)
    (link : y.pc = ((entry c s).r 30).toNat) :
    deliver p m q p.pc (idx (c.start+20)) (setup c s) none = some (y.s,some y.b.log) := by
  change y.pc = (idx (c.start+20)).toNat at link
  unfold entry at body
  rw [deliver,ite_eq_left (by simp),body]
  simp [link]

def observation (c : Site) (a : Word) (xs : List UInt8) (l : Log) : Answer :=
  let i := Locate.seek xs
  match xs[i]? with
  | none => some (idx i,c.full,l)
  | some b => some (idx i,if b < 128 then c.ascii else c.high,.read (a+idx i) b::l)

def Meets (c : Site) (p : Text) (runner : Client) : Prop :=
  ∀ (m : Journal.Memory) (q : Nat → Q) (s : State) (xs : List UInt8),
    s.r c.cursor ≤ s.r 21 → (s.r 27).toNat + (s.r 21).toNat < 2^64 →
    (s.r 21).toNat - (s.r c.cursor).toNat = xs.length →
    View (ByteView.read m) (s.r 27+s.r c.cursor) xs →
    c.ascii ≠ c.high ∧
    ∃ (l : Log) (range : (s.r 27+s.r c.cursor).toNat + xs.length < 2^64),
      (∀ spare, runner m (deliver p m q) c.start (spare+14) s none = observation c (s.r 27+s.r c.cursor) xs l) ∧
      Sweep.Footprint ⟨s.r 27+s.r c.cursor,xs,Locate.bad,range⟩ 64 15 l ∧
      min xs.length (Locate.seek xs+1) ≤ l.length ∧ l.length ≤ xs.length+15 ∧ l.length ≤ Locate.seek xs+64

theorem connect {c p} (h : Linked c p runner) (v : RunWide.Verified p) : Meets c p runner := by
  intro m q s xs valid fit len view
  let t := entry c s
  have eq : (s.r 21-s.r c.cursor).toNat = xs.length :=
    (BitVec.toNat_sub_of_le valid).trans len
  have lo := valid
  rw [BitVec.le_def] at lo
  have room : (t.r 0).toNat + xs.length < 2^64 := by
    change (s.r 27+s.r c.cursor).toNat + xs.length < _
    rw [BitVec.toNat_add,Nat.mod_eq_of_lt (by omega)];omega
  obtain ⟨y,body,link,regs,ret,log,cost⟩ :=
    RunWide.result v (s:=t) (m:=m) (xs:=xs) q view eq room
  have sent := h.through m (deliver p m q) s _ _ (action (c:=c) (s:=s) body link)
  obtain ⟨n,a⟩ := savedArgs h regs
  obtain ⟨n',a'⟩ := args h s
  refine ⟨h.distinct,_,room,?_,log,cost⟩
  intro spare
  apply (sent spare).trans
  rw [ret,n,a,n',a',prediction]
  have size : xs.length < 2^64 := by omega
  have count : Locate.seek xs ≤ xs.length := List.findIdx_le_length
  by_cases full : Locate.seek xs = xs.length
  · have same : idx (Locate.seek xs) = s.r 21 - s.r c.cursor := by
      apply BitVec.eq_of_toNat_eq
      rw [small (by omega),eq,full]
    rw [ite_eq_left same]
    simp [observation,full]
  · have less : idx (Locate.seek xs) < s.r 21 - s.r c.cursor := by
      rw [BitVec.lt_def,small (by omega),eq];omega
    rw [ite_eq_right (BitVec.ne_of_lt less),ite_eq_left less]
    have lt : Locate.seek xs < xs.length := by omega
    have read := Window.atIndex view _ lt
    have grant : within (s.r 27+s.r c.cursor) (s.r 21-s.r c.cursor).toNat
        (s.r 27+s.r c.cursor+idx (Locate.seek xs)) 1 = true := by
      change (s.r 27+s.r c.cursor).toNat + xs.length < 2^64 at room
      simp only [within,eq,BitVec.toNat_add (x:=s.r 27+s.r c.cursor),
        small (show Locate.seek xs < 2^64 by omega),
        Bool.and_eq_true,decide_eq_true_eq]
      omega
    rw [load,ite_eq_left grant]
    simp only [Option.map_some,Option.bind_some,h.finish]
    have bit := signBit xs[Locate.seek xs]
    unfold sign at bit
    by_cases low : xs[Locate.seek xs] < 128 <;>
      simp [observation,lt,read,bit,low,checked,State.set,h.scratch,ret]

end Passage
